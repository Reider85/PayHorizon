//! PH-S1-D06 — статический линт детерминизма core WASM DNA (ADR-PH-0011 §2–§4).

pub mod imports;
pub mod opcodes;

use std::collections::{BTreeMap, BTreeSet};

use wasmparser::{
    BinaryReaderError, ElementItems, Encoding, ExternalKind, Operator, Parser, Payload, TypeRef,
    ValType,
};

use crate::error::{DnaLintError, LintWarning};
use crate::policy::DnaLintPolicy;
use imports::{ImportSpec, SignatureType};
use opcodes::{is_float_operator, variant_name};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintReport {
    pub validation_exports: Vec<String>,
    pub auxiliary_exports: Vec<String>,
    pub warnings: Vec<LintWarning>,
}

#[derive(Debug, Clone)]
struct FunctionInfo {
    float_op: Option<(String, u64)>,
    calls: Vec<u32>,
    indirect: bool,
    ref_funcs: Vec<u32>,
}

#[derive(Debug, Clone)]
struct ImportInfo {
    spec: ImportSpec,
    type_index: Option<u32>,
}

#[derive(Debug)]
struct ModuleInfo {
    types: Vec<(Vec<SignatureType>, Vec<SignatureType>)>,
    imports: Vec<ImportInfo>,
    defined_func_types: Vec<u32>,
    func_exports: BTreeMap<String, u32>,
    non_func_exports: Vec<String>,
    element_funcs: BTreeSet<u32>,
    indirect_unresolved: bool,
    start: Option<u32>,
    functions: Vec<FunctionInfo>,
}

impl ModuleInfo {
    fn import_func_count(&self) -> u32 {
        self.imports
            .iter()
            .filter(|import| import.spec.is_function)
            .count() as u32
    }

    fn defined_func_count(&self) -> usize {
        self.defined_func_types.len()
    }

    fn function(&self, index: u32) -> Option<&FunctionInfo> {
        let offset = self.import_func_count();
        self.functions.get((index.checked_sub(offset)?) as usize)
    }

    fn signature(&self, index: u32) -> Option<&(Vec<SignatureType>, Vec<SignatureType>)> {
        let type_index = if index < self.import_func_count() {
            self.imports.get(index as usize)?.type_index?
        } else {
            *self
                .defined_func_types
                .get((index - self.import_func_count()) as usize)?
        };
        self.types.get(type_index as usize)
    }
}

fn malformed(error: &BinaryReaderError) -> DnaLintError {
    DnaLintError::MalformedWasm {
        reason: error.message().to_owned(),
        offset: error.offset(),
    }
}

fn signature_type(ty: &ValType) -> SignatureType {
    match ty {
        ValType::I32 => SignatureType::I32,
        ValType::I64 => SignatureType::I64,
        ValType::F32 | ValType::F64 => SignatureType::Float,
        _ => SignatureType::Other,
    }
}

fn parse_module(bytes: &[u8]) -> Result<ModuleInfo, DnaLintError> {
    let mut info = ModuleInfo {
        types: Vec::new(),
        imports: Vec::new(),
        defined_func_types: Vec::new(),
        func_exports: BTreeMap::new(),
        non_func_exports: Vec::new(),
        element_funcs: BTreeSet::new(),
        indirect_unresolved: false,
        start: None,
        functions: Vec::new(),
    };
    let mut seen_version = false;
    let mut code_count = 0usize;

    for payload in Parser::new(0).parse_all(bytes) {
        let payload = payload.map_err(|error| malformed(&error))?;
        match payload {
            Payload::Version { num, encoding, .. } => {
                if num != 1 || encoding != Encoding::Module {
                    return Err(DnaLintError::MalformedWasm {
                        reason: format!("expected core wasm version 1, got {encoding:?} v{num}"),
                        offset: 0,
                    });
                }
                seen_version = true;
            }
            Payload::TypeSection(reader) => {
                for group in reader.into_iter_err_on_gc_types() {
                    let func_type = group.map_err(|error| malformed(&error))?;
                    info.types.push((
                        func_type.params().iter().map(signature_type).collect(),
                        func_type.results().iter().map(signature_type).collect(),
                    ));
                }
            }
            Payload::ImportSection(reader) => {
                for group in reader {
                    let group = group.map_err(|error| malformed(&error))?;
                    for entry in group {
                        let (_, import) = entry.map_err(|error| malformed(&error))?;
                        let (is_function, type_index) = match import.ty {
                            TypeRef::Func(index) | TypeRef::FuncExact(index) => (true, Some(index)),
                            _ => (false, None),
                        };
                        let (params, results) = type_index
                            .and_then(|index| info.types.get(index as usize))
                            .map(|(params, results)| (params.clone(), results.clone()))
                            .unwrap_or_default();
                        info.imports.push(ImportInfo {
                            spec: ImportSpec {
                                module: import.module.to_owned(),
                                name: import.name.to_owned(),
                                params,
                                results,
                                is_function,
                            },
                            type_index,
                        });
                    }
                }
            }
            Payload::FunctionSection(reader) => {
                for entry in reader {
                    info.defined_func_types
                        .push(entry.map_err(|error| malformed(&error))?);
                }
            }
            Payload::ExportSection(reader) => {
                for entry in reader {
                    let export = entry.map_err(|error| malformed(&error))?;
                    if export.kind == ExternalKind::Func {
                        info.func_exports
                            .insert(export.name.to_owned(), export.index);
                    } else {
                        info.non_func_exports.push(export.name.to_owned());
                    }
                }
            }
            Payload::ElementSection(reader) => {
                for entry in reader {
                    let element = entry.map_err(|error| malformed(&error))?;
                    match element.items {
                        ElementItems::Functions(funcs) => {
                            for func in funcs {
                                info.element_funcs
                                    .insert(func.map_err(|error| malformed(&error))?);
                            }
                        }
                        ElementItems::Expressions(..) => {
                            info.indirect_unresolved = true;
                        }
                    }
                }
            }
            Payload::StartSection { func, .. } => info.start = Some(func),
            Payload::CodeSectionEntry(body) => {
                code_count += 1;
                let mut reader = body
                    .get_operators_reader()
                    .map_err(|error| malformed(&error))?;
                let mut func = FunctionInfo {
                    float_op: None,
                    calls: Vec::new(),
                    indirect: false,
                    ref_funcs: Vec::new(),
                };
                while !reader.eof() {
                    let (op, offset) = reader
                        .read_with_offset()
                        .map_err(|error| malformed(&error))?;
                    match op {
                        Operator::Call { function_index }
                        | Operator::ReturnCall { function_index } => {
                            func.calls.push(function_index);
                        }
                        Operator::CallIndirect { .. } | Operator::ReturnCallIndirect { .. } => {
                            func.indirect = true;
                        }
                        Operator::RefFunc { function_index } => {
                            func.ref_funcs.push(function_index);
                        }
                        other => {
                            if func.float_op.is_none() && is_float_operator(&other) {
                                func.float_op = Some((variant_name(&other), offset));
                            }
                        }
                    }
                }
                reader.finish().map_err(|error| malformed(&error))?;
                info.functions.push(func);
            }
            Payload::ModuleSection { .. }
            | Payload::ComponentSection { .. }
            | Payload::UnknownSection { .. } => {
                return Err(DnaLintError::MalformedWasm {
                    reason: "component or unknown section in core DNA module".to_owned(),
                    offset: 0,
                });
            }
            Payload::End(_) | Payload::CustomSection(_) | _ => {}
        }
    }

    if !seen_version {
        return Err(DnaLintError::MalformedWasm {
            reason: "missing wasm header".to_owned(),
            offset: 0,
        });
    }
    if code_count != info.defined_func_count() {
        return Err(DnaLintError::MalformedWasm {
            reason: format!(
                "code section has {code_count} bodies, function section has {}",
                info.defined_func_count()
            ),
            offset: 0,
        });
    }
    Ok(info)
}

fn reachable(roots: &[u32], info: &ModuleInfo, fail_closed_indirect: bool) -> BTreeSet<u32> {
    let mut visited = BTreeSet::new();
    let mut stack = roots.to_vec();
    let mut has_indirect = false;

    while let Some(index) = stack.pop() {
        if !visited.insert(index) {
            continue;
        }
        if let Some(func) = info.function(index) {
            stack.extend(func.calls.iter().copied());
            stack.extend(func.ref_funcs.iter().copied());
            if func.indirect {
                has_indirect = true;
                stack.extend(info.element_funcs.iter().copied());
            }
        }
    }

    if fail_closed_indirect
        && (info.indirect_unresolved || (has_indirect && info.element_funcs.is_empty()))
    {
        let offset = info.import_func_count();
        for local in 0..info.defined_func_count() {
            visited.insert(offset + local as u32);
        }
        visited.extend(info.element_funcs.iter().copied());
    }
    visited
}

fn float_type_opcode(signature: &(Vec<SignatureType>, Vec<SignatureType>)) -> Option<&'static str> {
    signature
        .0
        .iter()
        .chain(signature.1.iter())
        .find(|ty| matches!(ty, SignatureType::Float))
        .map(|_| "f32_or_f64_type")
}

fn export_label(index: u32, labels: &BTreeMap<u32, String>) -> String {
    labels
        .get(&index)
        .cloned()
        .unwrap_or_else(|| "<module>".to_owned())
}

/// Проверяет core WASM DNA по политике `policy`. Fail-closed: все экспорты строгие,
/// кроме явно объявленных в `auxiliary_exports` (ADR-PH-0011 §2).
pub fn lint_module(bytes: &[u8], policy: &DnaLintPolicy) -> Result<LintReport, DnaLintError> {
    policy.validate()?;
    let info = parse_module(bytes)?;

    let mut strict_labels: BTreeMap<u32, String> = BTreeMap::new();
    let mut strict_exports = Vec::new();
    let mut aux_exports = Vec::new();
    let mut strict_roots = Vec::new();
    let mut aux_roots = Vec::new();

    for (name, index) in &info.func_exports {
        if policy.is_auxiliary(name) {
            aux_exports.push(name.clone());
            aux_roots.push(*index);
        } else {
            strict_exports.push(name.clone());
            strict_labels.entry(*index).or_insert_with(|| name.clone());
            strict_roots.push(*index);
        }
    }
    for name in &info.non_func_exports {
        if policy.is_auxiliary(name) {
            aux_exports.push(name.clone());
        } else {
            strict_exports.push(name.clone());
        }
    }
    if let Some(start) = info.start {
        strict_roots.push(start);
    }

    let strict_funcs = reachable(&strict_roots, &info, true);
    let aux_funcs: BTreeSet<u32> = reachable(&aux_roots, &info, false)
        .difference(&strict_funcs)
        .copied()
        .collect();

    let mut warnings = Vec::new();

    for index in &strict_funcs {
        let export = export_label(*index, &strict_labels);
        if let Some(signature) = info.signature(*index) {
            if let Some(opcode) = float_type_opcode(signature) {
                return Err(DnaLintError::FloatInstruction {
                    export,
                    opcode: opcode.to_owned(),
                    offset: 0,
                });
            }
        }
        if *index < info.import_func_count() {
            let import_spec = &info.imports[*index as usize].spec;
            if let Some(reason) = import_spec.violation(policy) {
                return Err(DnaLintError::DisallowedImport {
                    module: import_spec.module.clone(),
                    name: import_spec.name.clone(),
                    export,
                    reason,
                });
            }
        } else if let Some((opcode, offset)) =
            info.function(*index).and_then(|func| func.float_op.clone())
        {
            return Err(DnaLintError::FloatInstruction {
                export,
                opcode,
                offset,
            });
        }
    }

    // Импорты проверяются на уровне модуля: wasmi Linker отклоняет любой чужой импорт
    // при инстанцировании независимо от достижимости.
    let has_strict = !strict_exports.is_empty() || info.start.is_some();
    for import in &info.imports {
        if let Some(reason) = import.spec.violation(policy) {
            if has_strict {
                return Err(DnaLintError::DisallowedImport {
                    module: import.spec.module.clone(),
                    name: import.spec.name.clone(),
                    export: "<module>".to_owned(),
                    reason,
                });
            }
            warnings.push(LintWarning::DisallowedImport {
                module: import.spec.module.clone(),
                name: import.spec.name.clone(),
                reason,
            });
        }
    }

    for index in &aux_funcs {
        let label = aux_export_label(*index, &info, policy);
        if let Some(signature) = info.signature(*index) {
            if let Some(opcode) = float_type_opcode(signature) {
                warnings.push(LintWarning::FloatInstruction {
                    export: label.clone(),
                    opcode: opcode.to_owned(),
                    offset: 0,
                });
            }
        }
        if *index < info.import_func_count() {
            let import_spec = &info.imports[*index as usize].spec;
            if let Some(reason) = import_spec.violation(policy) {
                warnings.push(LintWarning::DisallowedImport {
                    module: import_spec.module.clone(),
                    name: import_spec.name.clone(),
                    reason,
                });
            }
        } else if let Some((opcode, offset)) =
            info.function(*index).and_then(|func| func.float_op.clone())
        {
            warnings.push(LintWarning::FloatInstruction {
                export: label,
                opcode,
                offset,
            });
        }
    }

    warnings.sort();
    warnings.dedup();
    strict_exports.sort();
    aux_exports.sort();

    Ok(LintReport {
        validation_exports: strict_exports,
        auxiliary_exports: aux_exports,
        warnings,
    })
}

fn aux_export_label(index: u32, info: &ModuleInfo, policy: &DnaLintPolicy) -> String {
    info.func_exports
        .iter()
        .find(|(name, target)| **target == index && policy.is_auxiliary(name))
        .map(|(name, _)| name.clone())
        .unwrap_or_else(|| "<auxiliary>".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_bytes_produce_typed_error() {
        let err = lint_module(&[0x00, 0x61, 0x73, 0x6d], &DnaLintPolicy::default()).unwrap_err();
        assert_eq!(err.variant_name(), "MalformedWasm");
    }
}

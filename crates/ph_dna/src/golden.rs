//! PH-S1-D06 — детерминированный прогон golden-векторов (CLI и тесты).

use serde::Deserialize;

use crate::{lint_module, DnaLintPolicy, RuntimePolicy};

#[derive(Debug, Deserialize)]
pub struct GoldenVectors {
    pub format: String,
    pub format_version: u8,
    pub vectors: Vec<GoldenVector>,
}

#[derive(Debug, Deserialize)]
pub struct GoldenVector {
    pub name: String,
    pub wasm_hex: String,
    #[serde(default)]
    pub auxiliary_exports: Vec<String>,
    pub expect: String,
    #[serde(default)]
    pub error_variant: Option<String>,
    #[serde(default)]
    pub runtime_check: Option<String>,
}

pub fn unhex(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(2) {
        return None;
    }
    let (pairs, rem) = text.as_bytes().as_chunks::<2>();
    if !rem.is_empty() {
        return None;
    }
    let mut out = Vec::with_capacity(pairs.len());
    for pair in pairs {
        let hi = (pair[0] as char).to_digit(16)?;
        let lo = (pair[1] as char).to_digit(16)?;
        out.push(((hi << 4) | lo) as u8);
    }
    Some(out)
}

/// Проверяет все векторы; возвращает отчёт по каждому при успехе или первую ошибку.
pub fn check_vectors(json: &[u8]) -> Result<Vec<String>, String> {
    let parsed: GoldenVectors =
        serde_json::from_slice(json).map_err(|error| format!("invalid golden JSON: {error}"))?;
    if parsed.format != "PH dna-determinism-lint-v1" || parsed.format_version != 1 {
        return Err("unexpected golden vector format/version".to_owned());
    }

    let mut report = Vec::with_capacity(parsed.vectors.len());
    for vector in &parsed.vectors {
        let bytes =
            unhex(&vector.wasm_hex).ok_or_else(|| format!("{}: invalid wasm_hex", vector.name))?;
        let policy = DnaLintPolicy {
            auxiliary_exports: vector.auxiliary_exports.iter().cloned().collect(),
            ..DnaLintPolicy::default()
        };
        let result = lint_module(&bytes, &policy);

        match vector.expect.as_str() {
            "pass" => {
                let lint_report = result
                    .map_err(|error| format!("{}: expected pass, got {error}", vector.name))?;
                if !lint_report.warnings.is_empty() {
                    return Err(format!("{}: unexpected warnings", vector.name));
                }
                if vector.runtime_check.as_deref() == Some("instantiate") {
                    RuntimePolicy::instantiate(&bytes, &policy)
                        .map_err(|error| format!("{}: instantiate failed: {error}", vector.name))?;
                }
            }
            "warn" => {
                let lint_report = result
                    .map_err(|error| format!("{}: expected warn, got {error}", vector.name))?;
                if lint_report.warnings.is_empty() {
                    return Err(format!("{}: expected at least one warning", vector.name));
                }
            }
            "reject" => {
                let Err(error) = result else {
                    return Err(format!("{}: expected reject, got pass", vector.name));
                };
                if vector.error_variant.as_deref() != Some(error.variant_name()) {
                    return Err(format!(
                        "{}: expected {}, got {} ({error})",
                        vector.name,
                        vector.error_variant.as_deref().unwrap_or("none"),
                        error.variant_name()
                    ));
                }
                if vector.runtime_check.as_deref() == Some("reject_imports") {
                    let runtime_error = RuntimePolicy::instantiate(&bytes, &policy)
                        .err()
                        .ok_or_else(|| {
                            format!("{}: wasmi unexpectedly accepted module", vector.name)
                        })?;
                    if runtime_error.variant_name() != "RuntimePolicyViolation" {
                        return Err(format!(
                            "{}: unexpected runtime error {}",
                            vector.name,
                            runtime_error.variant_name()
                        ));
                    }
                }
            }
            other => return Err(format!("{}: unknown expect '{other}'", vector.name)),
        }
        report.push(format!("ok {} {}", vector.name, vector.expect));
    }
    Ok(report)
}

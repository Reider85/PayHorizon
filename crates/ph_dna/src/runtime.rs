//! PH-S1-D06 — политика интерпретатора wasmi, второй слой защиты (ADR-PH-0011 §5).

use wasmi::{
    Config, Engine, Error as WasmiError, FuncType, Instance, Linker, Module, Store, ValType,
};

use crate::error::DnaLintError;
use crate::policy::{DnaLintPolicy, FUEL_BUDGET, MAX_RECURSION_DEPTH, MAX_STACK_HEIGHT};

pub struct RuntimePolicy;

impl RuntimePolicy {
    /// Конфигурация `wasmi`: float и опциональные WASM-предложения отключены;
    /// остановка только по детерминированному счётчику инструкций (нет wall-clock).
    pub fn engine() -> Engine {
        let mut config = Config::default();
        config
            .floats(false)
            .allow_start_fn(false)
            .consume_fuel(true)
            .wasm_mutable_global(false)
            .wasm_sign_extension(false)
            .wasm_saturating_float_to_int(false)
            .wasm_multi_value(false)
            .wasm_multi_memory(false)
            .wasm_bulk_memory(false)
            .wasm_reference_types(false)
            .wasm_tail_call(false)
            .wasm_extended_const(false)
            .wasm_custom_page_sizes(false)
            .set_max_stack_height(MAX_STACK_HEIGHT)
            .set_max_recursion_depth(MAX_RECURSION_DEPTH);
        Engine::new(&config)
    }

    /// Замкнутый `Linker`: регистрируются только записи allowlist с точными сигнатурами.
    /// Хостовые функции в D06 — детерминированные guard-заглушки (реализации в Stage 2),
    /// чтобы не подставлять фиктивные криптографические значения.
    pub fn linker(engine: &Engine, policy: &DnaLintPolicy) -> Result<Linker<()>, DnaLintError> {
        let mut linker = Linker::new(engine);
        linker.allow_shadowing(false);
        for import in &policy.allowed_imports {
            let params: Vec<ValType> = import.params.iter().map(|ty| ty.as_wasmi()).collect();
            let results: Vec<ValType> = import.results.iter().map(|ty| ty.as_wasmi()).collect();
            let ty = FuncType::new(params, results);
            linker
                .func_new(
                    &import.module,
                    &import.name,
                    ty,
                    |_caller, _args, _results| {
                        Err(WasmiError::new(
                            "ph_dna: host function implementation pending Stage 2",
                        ))
                    },
                )
                .map_err(|error| DnaLintError::RuntimePolicyViolation {
                    reason: error.to_string(),
                })?;
        }
        Ok(linker)
    }

    pub fn validate(bytes: &[u8]) -> Result<(), DnaLintError> {
        Module::validate(&Self::engine(), bytes).map_err(|error| {
            DnaLintError::RuntimePolicyViolation {
                reason: error.to_string(),
            }
        })
    }

    /// Инстанцирует модуль под политикой `policy` с детерминированным бюджетом топлива.
    /// Любой импорт вне allowlist отклоняется `instantiate_and_start`.
    pub fn instantiate(
        bytes: &[u8],
        policy: &DnaLintPolicy,
    ) -> Result<(Store<()>, Instance), DnaLintError> {
        policy.validate()?;
        let engine = Self::engine();
        let module =
            Module::new(&engine, bytes).map_err(|error| DnaLintError::RuntimePolicyViolation {
                reason: error.to_string(),
            })?;
        let linker = Self::linker(&engine, policy)?;
        let mut store = Store::new(&engine, ());
        store
            .set_fuel(FUEL_BUDGET)
            .map_err(|error| DnaLintError::RuntimePolicyViolation {
                reason: error.to_string(),
            })?;
        let instance = linker
            .instantiate_and_start(&mut store, &module)
            .map_err(|error| DnaLintError::RuntimePolicyViolation {
                reason: error.to_string(),
            })?;
        Ok((store, instance))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linker_accepts_default_allowlist() {
        let engine = RuntimePolicy::engine();
        assert!(RuntimePolicy::linker(&engine, &DnaLintPolicy::default()).is_ok());
    }
}

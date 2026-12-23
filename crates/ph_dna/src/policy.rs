//! PH-S1-D06 — fail-closed политика линта и allowlist хостовых функций (ADR-PH-0011 §2, §4).

use std::collections::BTreeSet;

use serde::Deserialize;

use crate::error::DnaLintError;

pub const POLICY_SCHEMA_VERSION: u8 = 1;
pub const FUEL_BUDGET: u64 = 1_000_000;
pub const MAX_STACK_HEIGHT: usize = 65_536;
pub const MAX_RECURSION_DEPTH: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostType {
    I32,
    I64,
}

impl HostType {
    pub fn as_wasmi(self) -> wasmi::ValType {
        match self {
            Self::I32 => wasmi::ValType::I32,
            Self::I64 => wasmi::ValType::I64,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
pub struct HostImport {
    pub module: String,
    pub name: String,
    pub params: Vec<HostType>,
    pub results: Vec<HostType>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct DnaLintPolicy {
    pub schema_version: u8,
    #[serde(default)]
    pub auxiliary_exports: BTreeSet<String>,
    pub allowed_imports: BTreeSet<HostImport>,
}

impl Default for DnaLintPolicy {
    fn default() -> Self {
        Self {
            schema_version: POLICY_SCHEMA_VERSION,
            auxiliary_exports: BTreeSet::new(),
            allowed_imports: default_allowlist(),
        }
    }
}

/// Allowlist v1: только чистые детерминированные хостовые функции (ADR-PH-0011 §4).
/// Реализации появятся с рантаймом `ph_dna` в Stage 2; в D06 зарегистрированы
/// детерминированные guard-заглушки с теми же сигнатурами.
pub fn default_allowlist() -> BTreeSet<HostImport> {
    let i32_ = HostType::I32;
    [
        HostImport {
            module: "ph_host".to_owned(),
            name: "blake3_256".to_owned(),
            params: vec![i32_, i32_],
            results: vec![i32_],
        },
        HostImport {
            module: "ph_host".to_owned(),
            name: "verify_ed25519".to_owned(),
            params: vec![i32_; 6],
            results: vec![i32_],
        },
        HostImport {
            module: "ph_host".to_owned(),
            name: "read_chain_state".to_owned(),
            params: vec![i32_, i32_, i32_],
            results: vec![i32_],
        },
    ]
    .into_iter()
    .collect()
}

impl DnaLintPolicy {
    pub fn validate(&self) -> Result<(), DnaLintError> {
        if self.schema_version != POLICY_SCHEMA_VERSION {
            return Err(DnaLintError::InvalidPolicy {
                reason: format!("unsupported schema_version {}", self.schema_version),
            });
        }
        if self.allowed_imports.is_empty() {
            return Err(DnaLintError::InvalidPolicy {
                reason: "allowed_imports must not be empty".to_owned(),
            });
        }
        for import in &self.allowed_imports {
            if import.module.is_empty() || import.name.is_empty() {
                return Err(DnaLintError::InvalidPolicy {
                    reason: "import module and name must be non-empty".to_owned(),
                });
            }
            if import.module != "ph_host" || is_non_deterministic_name(&import.name) {
                return Err(DnaLintError::InvalidPolicy {
                    reason: format!("non-deterministic host import {}", import.name),
                });
            }
        }
        Ok(())
    }

    /// Имя `validate` / `validate_*` всегда строгое, даже если указано в auxiliary_exports.
    pub fn is_auxiliary(&self, export: &str) -> bool {
        !is_strict_name(export) && self.auxiliary_exports.contains(export)
    }
}

pub fn is_strict_name(export: &str) -> bool {
    export == "validate" || export.starts_with("validate_")
}

pub fn is_non_deterministic_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [
        "now",
        "clock",
        "time",
        "random",
        "rand",
        "entropy",
        "getrandom",
        "wall",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_policy_valid() {
        assert!(DnaLintPolicy::default().validate().is_ok());
    }

    #[test]
    fn unknown_schema_rejected() {
        let policy = DnaLintPolicy {
            schema_version: 99,
            ..DnaLintPolicy::default()
        };
        assert_eq!(
            policy.validate().unwrap_err().variant_name(),
            "InvalidPolicy"
        );
    }

    #[test]
    fn non_deterministic_allowlist_rejected() {
        let mut policy = DnaLintPolicy::default();
        policy.allowed_imports.insert(HostImport {
            module: "env".to_owned(),
            name: "now".to_owned(),
            params: vec![],
            results: vec![HostType::I64],
        });
        assert_eq!(
            policy.validate().unwrap_err().variant_name(),
            "InvalidPolicy"
        );
    }

    #[test]
    fn validate_prefix_is_always_strict() {
        let mut policy = DnaLintPolicy::default();
        policy.auxiliary_exports.insert("validate_tx".to_owned());
        policy.auxiliary_exports.insert("aux_helper".to_owned());
        assert!(!policy.is_auxiliary("validate_tx"));
        assert!(policy.is_auxiliary("aux_helper"));
    }
}

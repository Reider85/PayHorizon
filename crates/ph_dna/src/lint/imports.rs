//! PH-S1-D06 — проверка импортов по замкнутому allowlist (ADR-PH-0011 §4).

use crate::policy::{is_non_deterministic_name, DnaLintPolicy, HostType};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SignatureType {
    I32,
    I64,
    Float,
    Other,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportSpec {
    pub module: String,
    pub name: String,
    pub params: Vec<SignatureType>,
    pub results: Vec<SignatureType>,
    pub is_function: bool,
}

impl ImportSpec {
    pub fn violation(&self, policy: &DnaLintPolicy) -> Option<String> {
        if !self.is_function {
            return Some("only function imports are allowed".to_owned());
        }
        if self.module != "ph_host" {
            return Some(format!("module '{}' is outside allowlist", self.module));
        }
        if is_non_deterministic_name(&self.name) {
            return Some("non-deterministic host function name".to_owned());
        }
        if self
            .params
            .iter()
            .chain(self.results.iter())
            .any(|ty| matches!(ty, SignatureType::Float | SignatureType::Other))
        {
            return Some("non-integer type in host function signature".to_owned());
        }
        let params: Vec<HostType> = self
            .params
            .iter()
            .map(|ty| match ty {
                SignatureType::I32 => HostType::I32,
                SignatureType::I64 => HostType::I64,
                _ => unreachable!("checked above"),
            })
            .collect();
        let results: Vec<HostType> = self
            .results
            .iter()
            .map(|ty| match ty {
                SignatureType::I32 => HostType::I32,
                SignatureType::I64 => HostType::I64,
                _ => unreachable!("checked above"),
            })
            .collect();
        let allowed = policy.allowed_imports.iter().any(|entry| {
            entry.module == self.module
                && entry.name == self.name
                && entry.params == params
                && entry.results == results
        });
        if allowed {
            None
        } else {
            Some("import or signature not in allowlist".to_owned())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(module: &str, name: &str) -> ImportSpec {
        ImportSpec {
            module: module.to_owned(),
            name: name.to_owned(),
            params: vec![SignatureType::I32, SignatureType::I32],
            results: vec![SignatureType::I32],
            is_function: true,
        }
    }

    #[test]
    fn allowlist_accepts_blake3_and_rejects_clock_random() {
        let policy = DnaLintPolicy::default();
        assert!(spec("ph_host", "blake3_256").violation(&policy).is_none());
        assert!(spec("env", "now").violation(&policy).is_some());
        assert!(spec("env", "random_get").violation(&policy).is_some());
    }
}

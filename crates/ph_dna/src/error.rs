//! PH-S1-D06 — типизированные отказы линта и политики wasmi (ADR-PH-0011 §6).

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum DnaLintError {
    MalformedWasm {
        reason: String,
        offset: u64,
    },
    FloatInstruction {
        export: String,
        opcode: String,
        offset: u64,
    },
    DisallowedImport {
        module: String,
        name: String,
        export: String,
        reason: String,
    },
    InvalidPolicy {
        reason: String,
    },
    RuntimePolicyViolation {
        reason: String,
    },
}

impl fmt::Display for DnaLintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MalformedWasm { reason, offset } => {
                write!(f, "malformed WASM at {offset}: {reason}")
            }
            Self::FloatInstruction {
                export,
                opcode,
                offset,
            } => {
                write!(
                    f,
                    "float instruction {opcode} in export {export} at {offset}"
                )
            }
            Self::DisallowedImport {
                module,
                name,
                export,
                reason,
            } => {
                write!(
                    f,
                    "disallowed import {module}.{name} for {export}: {reason}"
                )
            }
            Self::InvalidPolicy { reason } => write!(f, "invalid lint policy: {reason}"),
            Self::RuntimePolicyViolation { reason } => {
                write!(f, "wasmi runtime policy violation: {reason}")
            }
        }
    }
}

impl std::error::Error for DnaLintError {}

impl DnaLintError {
    pub fn variant_name(&self) -> &'static str {
        match self {
            Self::MalformedWasm { .. } => "MalformedWasm",
            Self::FloatInstruction { .. } => "FloatInstruction",
            Self::DisallowedImport { .. } => "DisallowedImport",
            Self::InvalidPolicy { .. } => "InvalidPolicy",
            Self::RuntimePolicyViolation { .. } => "RuntimePolicyViolation",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum LintWarning {
    FloatInstruction {
        export: String,
        opcode: String,
        offset: u64,
    },
    DisallowedImport {
        module: String,
        name: String,
        reason: String,
    },
}

impl fmt::Display for LintWarning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FloatInstruction {
                export,
                opcode,
                offset,
            } => {
                write!(
                    f,
                    "warning: float {opcode} in auxiliary export {export} at {offset}"
                )
            }
            Self::DisallowedImport {
                module,
                name,
                reason,
            } => {
                write!(f, "warning: import {module}.{name}: {reason}")
            }
        }
    }
}

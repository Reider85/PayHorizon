#![forbid(unsafe_code)]

//! PH-S1-D06 — линт детерминизма WASM DNA и политика `wasmi` (ADR-PH-0011).
//!
//! Никаких float, wall-clock, случайности и map-order зависимости в путях проверки.

pub mod error;
pub mod golden;
pub mod lint;
pub mod policy;
pub mod runtime;

pub use error::{DnaLintError, LintWarning};
pub use lint::{lint_module, LintReport};
pub use policy::{DnaLintPolicy, HostImport, HostType};
pub use runtime::RuntimePolicy;

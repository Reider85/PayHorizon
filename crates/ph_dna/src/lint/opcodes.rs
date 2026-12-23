//! PH-S1-D06 — классификация float-опкодов и типов (ADR-PH-0011 §3).

use wasmparser::{Operator, ValType};

/// Полный набор float-инструкций core WASM и SIMD/relax-SIMD.
/// Диапазон `0x92..0xA6` из промпта дополнен `0x43/0x44`, `0x45..0x78`,
/// `0xB2..0xBD`, trunc_sat и SIMD-операциями.
pub fn is_float_operator(op: &Operator<'_>) -> bool {
    let name = variant_name(op);
    name.starts_with("F32")
        || name.starts_with("F64")
        || name.starts_with("I32TruncF")
        || name.starts_with("I64TruncF")
        || name.starts_with("I32TruncSatF")
        || name.starts_with("I64TruncSatF")
        || name.starts_with("I32ReinterpretF32")
        || name.starts_with("I64ReinterpretF64")
        || name.starts_with("I32x4TruncSatF")
        || name.starts_with("I32x4RelaxedTruncF")
}

pub fn is_float_type(ty: &ValType) -> bool {
    matches!(ty, ValType::F32 | ValType::F64)
}

pub fn variant_name(op: &Operator<'_>) -> String {
    let debug = format!("{op:?}");
    debug.split(" {").next().unwrap_or(&debug).trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn detects_const_arithmetic_and_sat() {
        assert!(is_float_operator(&Operator::F64Add));
        assert!(is_float_operator(&Operator::I32TruncSatF32S));
        assert!(is_float_operator(&Operator::F32x4Abs));
        assert!(!is_float_operator(&Operator::I32Add));
        assert!(!is_float_operator(&Operator::Call { function_index: 0 }));
    }

    #[test]
    fn detects_float_types() {
        assert!(is_float_type(&ValType::F32));
        assert!(is_float_type(&ValType::F64));
        assert!(!is_float_type(&ValType::I32));
        assert!(!is_float_type(&ValType::I64));
    }
}

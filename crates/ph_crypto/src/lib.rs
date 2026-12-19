#![forbid(unsafe_code)]

//! `ph_crypto` — каркас криптослоя L1 PayHorizon по ADR-PH-0010 (PH-S0-S05).
//!
//! Три проверки: пороговая BLS (blst, 96 байт), ECVRF RFC 9381 (80 байт) и
//! локальная верификация раунда drand с переходом на fallback G1. Детерминизм:
//! без float, wall-clock и случайности в самой верификации.

pub mod beacon;
pub mod bls;
pub mod threshold;
pub mod vrf;

pub use beacon::{
    BeaconError, BeaconHealth, BeaconSlo, BeaconSource, DrandVerifier, BEACON_ROUND_SECONDS,
};
pub use bls::{AggregateSignature, BlsError, BlsKeyPair, BLS_AGGREGATE_BYTES};
pub use threshold::{
    compare_aggregate, recompute_aggregate, verify_threshold_aggregate, AggregateDiscrepancy,
    CommitteeConfig, ThresholdError,
};
pub use vrf::{vrf_input, EcvrfError, EcvrfKeyPair, ECVRF_PROOF_BYTES, PHV1_DOMAIN_TAG};

/// Бюджет проверки валидации на мобильном классе (ARCHITECT §7).
pub const VALIDATION_BUDGET_MS: f64 = 5.0;
/// Верхняя граница проверки пороговой BLS из ARCHITECT §1 (1–2 мс).
pub const BLS_VERIFY_TARGET_MS: f64 = 2.0;
/// Цель проверки ECVRF из ARCHITECT §1 (< 1 мс).
pub const ECVRF_VERIFY_TARGET_MS: f64 = 1.0;
/// Оверхед подписи/proof в транзакции (ARCHITECT §7).
pub const TX_SIGNATURE_OVERHEAD_BYTES: usize = 300;
/// Размер сжатой BLS-подписи (ARCHITECT §1).
pub const BLS_SIGNATURE_BYTES: usize = 96;
/// Размер ECVRF-proof (ARCHITECT §1).
pub const ECVRF_PROOF_SIZE: usize = 80;

#[cfg(test)]
mod slo_tests {
    use super::*;

    #[test]
    fn documented_slo_numbers_are_self_consistent() {
        assert_eq!(BLS_SIGNATURE_BYTES + ECVRF_PROOF_SIZE, 176);
        const { assert!(176 <= TX_SIGNATURE_OVERHEAD_BYTES) };
        const { assert!(BLS_VERIFY_TARGET_MS + ECVRF_VERIFY_TARGET_MS <= VALIDATION_BUDGET_MS) };
        assert_eq!(BLS_SIGNATURE_BYTES, BLS_AGGREGATE_BYTES);
        assert_eq!(ECVRF_PROOF_SIZE, ECVRF_PROOF_BYTES);
    }
}

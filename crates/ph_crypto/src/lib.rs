#![forbid(unsafe_code)]

//! `ph_crypto` — каркас криптослоя L1 PayHorizon по ADR-PH-0010 (PH-S0-S05).
//!
//! Четыре проверки: пороговая BLS (blst, 96 байт), ECVRF RFC 9381 (80 байт),
//! ed25519-подпись агента с зарезервированным слотом `algId` и локальная
//! верификация раунда drand с переходом на fallback G1. Детерминизм:
//! без float, wall-clock и случайности в самой верификации.

pub mod accumulator;
pub mod beacon;
pub mod bls;
pub mod sign;
pub mod threshold;
pub mod vrf;

pub use accumulator::{
    compute_root, merkle_slice_roots, prove_checkpoint, prove_non_membership, slice_root,
    verify_checkpoint, verify_non_membership, AccumulatorCheckpoint, AccumulatorCommittee,
    AccumulatorError, AccumulatorState, NonMembershipProof, NonceRecord, SliceRoot,
    ACCUMULATOR_ROOT_BYTES, MERKLE_ROOT_BYTES, NON_MEMBERSHIP_PROOF_BYTES, PHAC_DOMAIN_TAG,
};
pub use beacon::{
    BeaconError, BeaconHealth, BeaconSlo, BeaconSource, DrandVerifier, BEACON_ROUND_SECONDS,
};
pub use bls::{AggregateSignature, BlsError, BlsKeyPair, BLS_AGGREGATE_BYTES};
pub use sign::{
    alg_id_from_wire_bytes, sign_transaction, verify_ed25519, verify_transaction,
    verify_transaction_bytes, AlgId, Composite, Ed25519KeyPair, Ed25519Scheme, SignError,
    SignatureScheme, ED25519_PUBLIC_KEY_BYTES, ED25519_SIGNATURE_BYTES,
};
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
        assert_eq!(ED25519_PUBLIC_KEY_BYTES, 32);
        assert_eq!(ED25519_SIGNATURE_BYTES, 64);
        const { assert!(ED25519_SIGNATURE_BYTES + 2 <= TX_SIGNATURE_OVERHEAD_BYTES) };
    }
}

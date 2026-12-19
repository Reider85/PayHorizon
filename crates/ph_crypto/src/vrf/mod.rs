//! ECVRF по RFC 9381, ciphersuite `ECVRF-EDWARDS25519-SHA512-TAI` (ADR-PH-0010).
//!
//! Примитив PH-S1-C02: генерация proof, верификация и `VRF_proof_to_hash`.
//! Входная строка фиксирована доменом `PHV1` (ADR-PH-0010-amendment-vrf):
//! `PHV1 || tx_id || beacon_round_be`. Выбор свидетелей по выходу VRF — Stage 2
//! (`PH-S2-N03`), здесь только криптография. Все проверяющие пути чистые:
//! без float, wall-clock, случайности и паник.

use vrf_rfc9381::ec::edwards25519::tai::EdVrfEdwards25519Tai;

mod error;
mod input;
mod key;
mod verify;

/// Единственный ciphersuite (ADR-PH-0010 п.2); 80-байтовый proof.
pub(crate) const SUITE: EdVrfEdwards25519Tai = EdVrfEdwards25519Tai;

pub use error::EcvrfError;
pub use input::{vrf_input, PHV1_DOMAIN_TAG, VRF_INPUT_BYTES};
pub use key::EcvrfKeyPair;
pub use verify::{hash_to_output, verifier_from_bytes, verify, verify_round};

/// gamma(32) + c(16) + s(32) — ARCHITECT §1.
pub const ECVRF_PROOF_BYTES: usize = 80;
/// Сжатый edwards25519 публичный ключ.
pub const ECVRF_PUBLIC_KEY_BYTES: usize = 32;
/// Выход VRF — SHA-512 (64 байта).
pub const ECVRF_OUTPUT_BYTES: usize = 64;

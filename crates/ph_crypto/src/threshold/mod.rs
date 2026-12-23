//! Пороговая BLS над BLS12-381: Gennaro-style DKG, подпись доли, интерполяция
//! Лагранжа и верификация против мастер-ключа комитета (PH-S1-C01).
//!
//! # Схема (зафиксирована в ADR-PH-0010-amendment)
//!
//! Коммитменты Фельдмана, т.е. JF-DKG в стиле Gennaro без доверенного дилера:
//! каждый участник `p` вносит полином `f_p` степени `t-1` над `Fr`, публикует
//! коммитменты `C_{p,k} = g^{a_{p,k}}`, рассылает доли `f_p(i)` и проверяет
//! полученные доли по коммитментам. Итоговая доля `x_i = Σ_p f_p(i)`, мастер-ключ
//! `Y = Π_p C_{p,0} = g^{Σ_p a_{p,0}}`. Ни одна сторона не знает `x` целиком.
//!
//! # Границы детерминизма
//!
//! `dkg` и `share` — пути с энтропией: коэффициенты выводятся из внедряемых
//! 32-байтовых сидов через SHA-256 (двухблочное расширение, без wall-clock/random).
//! `aggregate`, `lagrange` и `verify` — чистые функции: только(bytes, скаляры, точки).
//! Ни в одном пути нет float, wall-clock или генератора случайности.
//! Изоляция энтропии — соглашение модулей, не crate/feature-граница; enforcement
//! линтом PH-S1-D06 реализован в `crates/ph_dna` (ADR-PH-0011).
//!
//! # Представление
//!
//! Канонические wire-байты производит `blst` (96 байт G2, 48 байт G1, 32 байта
//! скаляра big-endian). `bls12_381` используется только для полевой арифметики и
//! арифметики точек внутри интерполяции; побайтовое соответствие проверено
//! тестами `tests/codec_compatibility.rs`.

use bls12_381::Scalar;
use sha2::{Digest, Sha256};

use crate::bls::{threshold, BlsError};

pub mod aggregate;
pub mod dkg;
pub mod lagrange;
pub mod share;
pub mod verify;

pub use aggregate::{
    compare_aggregate, recompute_aggregate, AggregateDiscrepancy, BLS_AGGREGATE_BYTES,
};
pub use dkg::{
    combine_all_shares, combine_shares, generate_contribution, master_public_key,
    verify_all_shares, verify_share, Contribution, COMMITMENT_BYTES, SHARE_BYTES,
};
pub use lagrange::lagrange_coefficients;
pub use share::SecretShare;
pub use verify::verify_threshold_aggregate;

/// Порог комитета: n участников, t = ⌊2n/3⌋+1 (ARCHITECT §1, ADR-PH-0001).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommitteeConfig {
    pub n: usize,
    pub t: usize,
}

impl CommitteeConfig {
    /// Конфигурация из n; t выводится по формуле консенсуса.
    #[must_use]
    pub const fn new(n: usize) -> Self {
        Self { n, t: threshold(n) }
    }

    /// Обычные переводы: n=16, t=11 (ARCHITECT §3 L3).
    #[must_use]
    pub const fn normal() -> Self {
        Self { n: 16, t: 11 }
    }

    /// Финансовые/escrow/DNA: n=64, t=43 (ARCHITECT §3 L3).
    #[must_use]
    pub const fn financial() -> Self {
        Self { n: 64, t: 43 }
    }

    /// Явная проверка пары (n, t) — конфигурация порога без изменения кода.
    pub fn checked(n: usize, t: usize) -> Result<Self, ThresholdError> {
        if n == 0 || t == 0 || t != threshold(n) {
            return Err(ThresholdError::InvalidCommittee { n, t });
        }
        Ok(Self { n, t })
    }
}

/// Все ошибки порогового контура — типизированные, без паник.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThresholdError {
    InvalidCommittee { n: usize, t: usize },
    InvalidIndex { index: u32, n: usize },
    InvalidScalar { index: u32 },
    InvalidCommitment { sender: u32 },
    InvalidShare { sender: u32, recipient: u32 },
    DuplicateShare { index: u32 },
    InsufficientShares { got: usize, needed: usize },
    InvalidSignature { index: u32 },
    AggregateMismatch(Box<AggregateDiscrepancy>),
    Bls(BlsError),
}

impl core::fmt::Display for ThresholdError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidCommittee { n, t } => write!(f, "invalid committee: n={n}, t={t}"),
            Self::InvalidIndex { index, n } => write!(f, "index {index} outside 1..={n}"),
            Self::InvalidScalar { index } => write!(f, "non-canonical scalar at index {index}"),
            Self::InvalidCommitment { sender } => {
                write!(f, "invalid commitment from sender {sender}")
            }
            Self::InvalidShare { sender, recipient } => {
                write!(f, "share {sender}->{recipient} failed commitment check")
            }
            Self::DuplicateShare { index } => write!(f, "duplicate share at index {index}"),
            Self::InsufficientShares { got, needed } => {
                write!(f, "not enough shares: {got} < {needed}")
            }
            Self::InvalidSignature { index } => write!(f, "invalid BLS signature share at {index}"),
            Self::AggregateMismatch(proof) => write!(f, "aggregate mismatch: {proof}"),
            Self::Bls(error) => write!(f, "blst: {error}"),
        }
    }
}

impl std::error::Error for ThresholdError {}

impl From<BlsError> for ThresholdError {
    fn from(error: BlsError) -> Self {
        Self::Bls(error)
    }
}

/// `blst` хранит скаляр big-endian, `bls12_381::Scalar` — little-endian.
pub(crate) fn scalar_from_be(bytes: &[u8; 32]) -> Option<Scalar> {
    let mut le = [0u8; 32];
    for (dst, src) in le.iter_mut().zip(bytes.iter().rev()) {
        *dst = *src;
    }
    Option::<Scalar>::from(Scalar::from_bytes(&le))
}

/// Little-endian → big-endian (канонический формат `blst`).
pub(crate) fn scalar_to_be(scalar: &Scalar) -> [u8; 32] {
    let le = scalar.to_bytes();
    let mut be = [0u8; 32];
    for (dst, src) in be.iter_mut().zip(le.iter().rev()) {
        *dst = *src;
    }
    be
}

/// Детерминированное расширение сида в скаляр: SHA-256(x2) → 64 байт → mod r.
/// `counter` даёт домен-разделение между коэффициентами и раундами.
pub(crate) fn expand_scalar(seed: &[u8; 32], domain: &[u8], counter: u32) -> Scalar {
    let mut first = Sha256::new();
    first.update(seed);
    first.update(domain);
    first.update(counter.to_be_bytes());
    let block = first.finalize();

    let mut second = Sha256::new();
    second.update(block);
    let tail = second.finalize();

    let mut wide = [0u8; 64];
    wide[..32].copy_from_slice(&block);
    wide[32..].copy_from_slice(&tail);
    Scalar::from_bytes_wide(&wide)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn committee_classes_match_wire_format() {
        assert_eq!(CommitteeConfig::normal().n, 16);
        assert_eq!(CommitteeConfig::normal().t, 11);
        assert_eq!(CommitteeConfig::financial().n, 64);
        assert_eq!(CommitteeConfig::financial().t, 43);
        assert!(CommitteeConfig::checked(16, 11).is_ok());
        assert!(CommitteeConfig::checked(16, 10).is_err());
    }

    #[test]
    fn scalar_endianness_roundtrip() {
        let scalar = expand_scalar(&[7u8; 32], b"PH-TEST", 0);
        let be = scalar_to_be(&scalar);
        assert_eq!(scalar_from_be(&be), Some(scalar));
    }

    #[test]
    fn expansion_is_deterministic_and_domain_separated() {
        let seed = [3u8; 32];
        assert_eq!(
            expand_scalar(&seed, b"PH-A", 0),
            expand_scalar(&seed, b"PH-A", 0)
        );
        assert_ne!(
            expand_scalar(&seed, b"PH-A", 0),
            expand_scalar(&seed, b"PH-B", 0)
        );
        assert_ne!(
            expand_scalar(&seed, b"PH-A", 0),
            expand_scalar(&seed, b"PH-A", 1)
        );
    }
}

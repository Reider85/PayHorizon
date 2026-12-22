//! Интерполяция Лагранжа ровно `t` долей в 96-байтную пороговую подпись (PH-S1-C01, п.2)
//! и публичный пересчёт агрегата для G8 (ARCHITECT §8).
//!
//! Лидер протокола собирает ≥t долей; `recompute_aggregate` принимает ровно `t`.
//!
//! Обе функции чистые: на входе только байты, номера участников и конфигурация
//! комитета; на выходе — канонические байты `blst` или типизированная ошибка.

use bls12_381::{G2Affine, G2Projective};
use sha2::{Digest, Sha256};

pub use crate::bls::BLS_AGGREGATE_BYTES;

use super::{lagrange_coefficients, CommitteeConfig, ThresholdError};

/// Типизированное значение расхождения агрегатов лидера и узла (G8).
/// Это структура с дайджестом набора долей, а не криптоподпись и не доказательство
/// equivocation; результат — вход будущего slashing (Stage 5), сам slashing здесь
/// не выполняется.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregateDiscrepancy {
    pub config: CommitteeConfig,
    pub indices: Vec<u32>,
    pub claimed: [u8; BLS_AGGREGATE_BYTES],
    pub recomputed: [u8; BLS_AGGREGATE_BYTES],
    /// SHA-256 от (индекс ‖ доля)* — фиксирует набор долей без раскрытия секретов.
    pub shares_digest: [u8; 32],
}

impl core::fmt::Display for AggregateDiscrepancy {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "leader aggregate differs from recomputed for committee n={}/t={}: claimed={:02x?}, recomputed={:02x?}",
            self.config.n, self.config.t, &self.claimed[..4], &self.recomputed[..4]
        )
    }
}

impl std::error::Error for AggregateDiscrepancy {}

/// Детерминированный дайджест набора долей (без секретов).
#[must_use]
pub fn shares_digest(indices: &[u32], shares: &[[u8; BLS_AGGREGATE_BYTES]]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    for (index, share) in indices.iter().zip(shares.iter()) {
        hasher.update(index.to_be_bytes());
        hasher.update(share);
    }
    let digest = hasher.finalize();
    let mut result = [0u8; 32];
    result.copy_from_slice(&digest);
    result
}

/// Пересобрать 96-байтный агрегат из ровно `t` долей (G8: любой узел).
/// При любом несовпадении числа долей или индексов с `t` (меньше или больше)
/// возвращается `ThresholdError::InsufficientShares`.
pub fn recompute_aggregate(
    config: CommitteeConfig,
    indices: &[u32],
    shares: &[[u8; BLS_AGGREGATE_BYTES]],
) -> Result<[u8; BLS_AGGREGATE_BYTES], ThresholdError> {
    if shares.len() != config.t || indices.len() != config.t || shares.len() != indices.len() {
        return Err(ThresholdError::InsufficientShares {
            got: shares.len(),
            needed: config.t,
        });
    }

    let coefficients = lagrange_coefficients(config, indices)?;
    let mut aggregate = G2Projective::identity();

    for ((index, share), coefficient) in indices.iter().zip(shares.iter()).zip(coefficients.iter())
    {
        let point = G2Affine::from_compressed(share);
        if !bool::from(point.is_some()) {
            return Err(ThresholdError::InvalidSignature { index: *index });
        }
        aggregate += G2Projective::from(point.unwrap()) * coefficient;
    }

    let encoded: [u8; BLS_AGGREGATE_BYTES] = G2Affine::from(aggregate).to_compressed();
    blst::min_pk::Signature::from_bytes(&encoded)
        .map_err(|_| ThresholdError::InvalidSignature { index: 0 })?;
    Ok(encoded)
}

/// Псевдоним для стороны агрегации протокола (лидер комитета).
pub fn aggregate_shares(
    config: CommitteeConfig,
    indices: &[u32],
    shares: &[[u8; BLS_AGGREGATE_BYTES]],
) -> Result<[u8; BLS_AGGREGATE_BYTES], ThresholdError> {
    recompute_aggregate(config, indices, shares)
}

/// Сверить агрегат лидера с пересчитанным; расхождение — типизированное
/// доказательство (G8), а не паника и не «тихий» отказ.
pub fn compare_aggregate(
    config: CommitteeConfig,
    indices: &[u32],
    shares: &[[u8; BLS_AGGREGATE_BYTES]],
    claimed: &[u8; BLS_AGGREGATE_BYTES],
) -> Result<(), ThresholdError> {
    let recomputed = recompute_aggregate(config, indices, shares)?;
    if recomputed == *claimed {
        return Ok(());
    }
    Err(ThresholdError::AggregateMismatch(Box::new(
        AggregateDiscrepancy {
            config,
            indices: indices.to_vec(),
            claimed: *claimed,
            recomputed,
            shares_digest: shares_digest(indices, shares),
        },
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digest_is_order_sensitive() {
        let a = [[1u8; BLS_AGGREGATE_BYTES], [2u8; BLS_AGGREGATE_BYTES]];
        let b = [[2u8; BLS_AGGREGATE_BYTES], [1u8; BLS_AGGREGATE_BYTES]];
        assert_ne!(shares_digest(&[1, 2], &a), shares_digest(&[2, 1], &b));
    }
}

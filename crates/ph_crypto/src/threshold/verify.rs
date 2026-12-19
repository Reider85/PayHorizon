//! Верификация порогового агрегата против единственного мастер-ключа комитета
//! (PH-S1-C01, п.3; ARCHITECT §5 ТП-2 «локальное качество»).
//!
//! Одна проверка pairing, без перебора публичных ключей и без обращения к
//! энтропии. Валидатор не знает ни долей, ни числа участников — только `Y`.

use blst::min_pk::{PublicKey, Signature};
use blst::BLST_ERROR;

use crate::bls::{BlsError, BLS_AGGREGATE_BYTES, BLS_DST, BLS_PUBLIC_KEY_BYTES};

use super::ThresholdError;

/// Проверка 96-байтного агрегата против 48-байтного мастер-ключа.
pub fn verify_threshold_aggregate(
    message: &[u8],
    aggregate: &[u8; BLS_AGGREGATE_BYTES],
    master_public_key: &[u8; BLS_PUBLIC_KEY_BYTES],
) -> Result<bool, ThresholdError> {
    let signature = Signature::from_bytes(aggregate)
        .map_err(|_| ThresholdError::Bls(BlsError::InvalidSignature))?;
    let public_key = PublicKey::from_bytes(master_public_key)
        .map_err(|_| ThresholdError::Bls(BlsError::InvalidKey))?;

    Ok(
        signature.verify(true, message, BLS_DST, &[], &public_key, true)
            == BLST_ERROR::BLST_SUCCESS,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_malformed_inputs_as_typed_errors() {
        assert!(verify_threshold_aggregate(b"m", &[0u8; 96], &[0u8; 48]).is_err());
    }
}

//! Доля мастера-ключа и подпись доли witness'ом (PH-S1-C01, п.2).
//!
//! Секретная доля хранится в каноническом big-endian виде `blst`; подпись
//! даёт 96 байт G2 через существующий `BlsKeyPair::sign`-путь.
//! Публичный ключ доли детерминированно выводится из секрета (`sk_to_pk`).

use blst::min_pk::SecretKey;

use crate::bls::{BlsError, BLS_AGGREGATE_BYTES, BLS_DST, BLS_PUBLIC_KEY_BYTES};

use super::ThresholdError;

/// Секретная доля участника с номером `index` (1-based).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SecretShare {
    pub index: u32,
    scalar_be: [u8; 32],
    pub public_key: [u8; BLS_PUBLIC_KEY_BYTES],
}

impl SecretShare {
    /// Проверяет каноничность скаляра и выводит публичный ключ доли.
    pub fn new(index: u32, scalar_be: [u8; 32]) -> Result<Self, ThresholdError> {
        let secret = SecretKey::from_bytes(&scalar_be)
            .map_err(|_| ThresholdError::Bls(BlsError::InvalidKey))?;
        Ok(Self {
            index,
            scalar_be,
            public_key: secret.sk_to_pk().to_bytes(),
        })
    }

    #[must_use]
    pub const fn scalar_be(&self) -> &[u8; 32] {
        &self.scalar_be
    }

    /// Подпись сообщения секретной долей: 96 байт G2.
    /// `BlsKeyPair::from_seed` здесь не подходит: он выводит ключ из IKM,
    /// а доля уже является готовым скаляром секретного ключа.
    pub fn sign(&self, message: &[u8]) -> Result<[u8; BLS_AGGREGATE_BYTES], ThresholdError> {
        let secret = SecretKey::from_bytes(&self.scalar_be)
            .map_err(|_| ThresholdError::Bls(BlsError::InvalidKey))?;
        Ok(secret.sign(message, BLS_DST, &[]).to_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_public_key_matches_secret() {
        let mut seed = [0u8; 32];
        seed[31] = 9;
        let share = SecretShare::new(1, seed).expect("share");
        let secret = SecretKey::from_bytes(&seed).expect("secret");
        assert_eq!(share.public_key, secret.sk_to_pk().to_bytes());
    }

    #[test]
    fn signature_roundtrips_through_blst() {
        let mut seed = [0u8; 32];
        seed[31] = 4;
        let share = SecretShare::new(2, seed).expect("share");
        let signature = share.sign(b"PH-S1-C01").expect("sign");
        assert_eq!(signature.len(), BLS_AGGREGATE_BYTES);
        let point = blst::min_pk::Signature::from_bytes(&signature);
        assert!(point.is_ok());
    }
}

//! Пороговая BLS-агрегация на BLS12-381 через `blst` (96-байтовый агрегат).
//!
//! Единая BLS-поверхность PayHorizon: подписи свидетелей, аккумулятор и
//! верификация beacon-раунда drand. Никаких float, wall-clock и случайности.

use blst::min_pk::{AggregateSignature as BlstAggregate, PublicKey, SecretKey, Signature};
use blst::BLST_ERROR;

/// Сжатая BLS-подпись/агрегат в G2 (ARCHITECT §1, ADR-PH-0002).
pub const BLS_AGGREGATE_BYTES: usize = 96;
/// Сжатый публичный ключ в G1.
pub const BLS_PUBLIC_KEY_BYTES: usize = 48;
/// DST хеширования в G2 (RFC 9380, тот же тег что у drand pedersen-схем).
pub const BLS_DST: &[u8] = b"BLS_SIG_BLS12381G2_XMD:SHA-256_SSWU_RO_NUL_";

/// Порог `t = floor(2n/3) + 1` (ARCHITECT §1, ADR-PH-0001).
#[must_use]
pub const fn threshold(n: usize) -> usize {
    (2 * n) / 3 + 1
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlsError {
    InvalidKey,
    InvalidSignature,
    EmptyCommittee,
    NotEnoughShares { got: usize, needed: usize },
}

impl core::fmt::Display for BlsError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidKey => f.write_str("invalid BLS public key"),
            Self::InvalidSignature => f.write_str("invalid BLS signature"),
            Self::EmptyCommittee => f.write_str("empty committee"),
            Self::NotEnoughShares { got, needed } => {
                write!(f, "not enough shares: {got} < {needed}")
            }
        }
    }
}

impl std::error::Error for BlsError {}

/// Детерминированная пара ключей: сид задаётся вызывающим, живые ключи не используются.
#[derive(Clone, Debug)]
pub struct BlsKeyPair {
    secret: [u8; 32],
    public: [u8; BLS_PUBLIC_KEY_BYTES],
}

impl BlsKeyPair {
    /// Производит ключ из фиксированного 32-байтового IKM.
    pub fn from_seed(seed: &[u8; 32]) -> Result<Self, BlsError> {
        let sk = SecretKey::key_gen(seed, &[]).map_err(|_| BlsError::InvalidKey)?;
        Ok(Self {
            secret: sk.to_bytes(),
            public: sk.sk_to_pk().to_bytes(),
        })
    }

    #[must_use]
    pub const fn public_bytes(&self) -> &[u8; BLS_PUBLIC_KEY_BYTES] {
        &self.public
    }

    /// Подписывает сообщение; возвращает 96 байт подписи в G2.
    pub fn sign(&self, message: &[u8]) -> Result<[u8; BLS_AGGREGATE_BYTES], BlsError> {
        let sk = SecretKey::from_bytes(&self.secret).map_err(|_| BlsError::InvalidKey)?;
        Ok(sk.sign(message, BLS_DST, &[]).to_bytes())
    }
}

/// Агрегат пороговых долей witness-подтверждения.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AggregateSignature([u8; BLS_AGGREGATE_BYTES]);

impl AggregateSignature {
    /// Собирает агрегат из индивидуальных долей (G8: пересчёт любым узлом).
    pub fn from_shares(shares: &[[u8; BLS_AGGREGATE_BYTES]]) -> Result<Self, BlsError> {
        if shares.is_empty() {
            return Err(BlsError::EmptyCommittee);
        }
        let mut decoded = Vec::with_capacity(shares.len());
        for share in shares {
            decoded.push(Signature::from_bytes(share).map_err(|_| BlsError::InvalidSignature)?);
        }
        let refs: Vec<&Signature> = decoded.iter().collect();
        let aggregate =
            BlstAggregate::aggregate(&refs, true).map_err(|_| BlsError::InvalidSignature)?;
        Ok(Self(aggregate.to_signature().to_bytes()))
    }

    /// Разбор канонических 96 байт с проверкой точки (без паники на мусоре).
    pub fn from_bytes(bytes: &[u8; BLS_AGGREGATE_BYTES]) -> Result<Self, BlsError> {
        let signature = Signature::from_bytes(bytes).map_err(|_| BlsError::InvalidSignature)?;
        Ok(Self(signature.to_bytes()))
    }

    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; BLS_AGGREGATE_BYTES] {
        &self.0
    }

    /// Проверяет агрегат против набора публичных ключей комитета.
    pub fn verify(
        &self,
        message: &[u8],
        public_keys: &[[u8; BLS_PUBLIC_KEY_BYTES]],
    ) -> Result<bool, BlsError> {
        if public_keys.is_empty() {
            return Err(BlsError::EmptyCommittee);
        }
        let signature = Signature::from_bytes(&self.0).map_err(|_| BlsError::InvalidSignature)?;
        let mut decoded = Vec::with_capacity(public_keys.len());
        for key in public_keys {
            decoded.push(PublicKey::from_bytes(key).map_err(|_| BlsError::InvalidKey)?);
        }
        let refs: Vec<&PublicKey> = decoded.iter().collect();
        Ok(
            signature.fast_aggregate_verify(true, message, BLS_DST, &refs)
                == BLST_ERROR::BLST_SUCCESS,
        )
    }
}

/// Проверка порога до агрегации: `got >= t`.
pub fn check_threshold(n: usize, shares: usize) -> Result<(), BlsError> {
    let needed = threshold(n);
    if shares >= needed {
        Ok(())
    } else {
        Err(BlsError::NotEnoughShares {
            got: shares,
            needed,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(n: usize) -> Vec<BlsKeyPair> {
        (0..n)
            .map(|i| {
                let mut seed = [0u8; 32];
                seed[0] = (i + 1) as u8;
                BlsKeyPair::from_seed(&seed).expect("keygen")
            })
            .collect()
    }

    #[test]
    fn thresholds_match_horizon_consensus() {
        assert_eq!(threshold(16), 11);
        assert_eq!(threshold(64), 43);
        assert!(check_threshold(16, 11).is_ok());
        assert!(check_threshold(16, 10).is_err());
    }

    #[test]
    fn aggregate_verify_for_both_committee_classes() {
        let message = b"PH-S0-S05: witness round";
        for n in [16, 64] {
            let all = keys(n);
            let needed = threshold(n);
            let shares: Vec<[u8; 96]> = all[..needed]
                .iter()
                .map(|key| key.sign(message).expect("sign"))
                .collect();
            let aggregate = AggregateSignature::from_shares(&shares).expect("aggregate");
            assert_eq!(aggregate.as_bytes().len(), BLS_AGGREGATE_BYTES);
            let pks: Vec<[u8; 48]> = all.iter().map(|key| *key.public_bytes()).collect();
            let signers = &pks[..needed];
            assert!(aggregate.verify(message, signers).expect("verify"));
            assert!(!aggregate.verify(b"tampered", &pks).expect("verify"));
        }
    }
}

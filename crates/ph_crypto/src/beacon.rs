//! Beacon drand: локальная верификация раунда через `blst` и авто-переход на fallback G1.
//!
//! Клиент `drand` используется только для типов/парсинга и chain-info. Arkworks
//! из его верификатора не подключается: остаётся одна BLS-поверхность `blst`.
//! ARCHITECT §3 фиксирует раунд 30 с; числовое значение SLO beacon в ARCHITECT
//! не задано — порог передаётся вызывающим через `BeaconSlo`.

use blst::min_pk::{PublicKey, Signature};
use blst::BLST_ERROR;
use drand::{Beacon, ChainInfo, Scheme};
use sha2::{Digest, Sha256};

use crate::bls::{BlsError, BLS_AGGREGATE_BYTES, BLS_DST, BLS_PUBLIC_KEY_BYTES};

/// Период раунда основного beacon-а drand (ARCHITECT §3).
pub const BEACON_ROUND_SECONDS: u64 = 30;
/// `sha256(signature)` — публичная случайность раунда.
pub const BEACON_RANDOMNESS_BYTES: usize = 32;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BeaconError {
    UnsupportedScheme,
    InvalidPublicKey,
    InvalidSignature,
    RoundZero,
    RoundMismatch,
    MissingPreviousSignature,
    InvalidPreviousSignature,
    Parse,
}

impl core::fmt::Display for BeaconError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let text = match self {
            Self::UnsupportedScheme => "unsupported drand scheme for blst verifier",
            Self::InvalidPublicKey => "invalid drand public key",
            Self::InvalidSignature => "invalid drand beacon signature",
            Self::RoundZero => "round zero is not a beacon",
            Self::RoundMismatch => "beacon round mismatch",
            Self::MissingPreviousSignature => "missing previous signature",
            Self::InvalidPreviousSignature => "invalid previous signature",
            Self::Parse => "malformed beacon",
        };
        f.write_str(text)
    }
}

impl std::error::Error for BeaconError {}

impl From<BlsError> for BeaconError {
    fn from(error: BlsError) -> Self {
        match error {
            BlsError::InvalidKey => Self::InvalidPublicKey,
            BlsError::InvalidSignature => Self::InvalidSignature,
            BlsError::EmptyCommittee | BlsError::NotEnoughShares { .. } => Self::Parse,
        }
    }
}

/// Источник энтропии: внешний drand или пороговый commit-reveal (G1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BeaconSource {
    Drand,
    FallbackG1,
}

/// Верификатор для pedersen-схем drand (ключ G1, подпись G2, 96 байт).
#[derive(Clone, Debug)]
pub struct DrandVerifier {
    public_key: [u8; BLS_PUBLIC_KEY_BYTES],
    genesis_seed: Vec<u8>,
    chained: bool,
    period_secs: u32,
}

impl DrandVerifier {
    pub fn from_chain_info(chain: &ChainInfo) -> Result<Self, BeaconError> {
        let chained = match chain.scheme() {
            Scheme::PedersenBlsChained => true,
            Scheme::PedersenBlsUnchained => false,
            _ => return Err(BeaconError::UnsupportedScheme),
        };
        let raw_key = chain.public_key();
        if raw_key.len() != BLS_PUBLIC_KEY_BYTES {
            return Err(BeaconError::InvalidPublicKey);
        }
        if chained && chain.genesis_seed().len() != BEACON_RANDOMNESS_BYTES {
            return Err(BeaconError::InvalidPreviousSignature);
        }
        let mut public_key = [0u8; BLS_PUBLIC_KEY_BYTES];
        public_key.copy_from_slice(raw_key);
        Ok(Self {
            public_key,
            genesis_seed: chain.genesis_seed().to_vec(),
            chained,
            period_secs: chain.period().as_secs() as u32,
        })
    }

    #[must_use]
    pub const fn period_secs(&self) -> u32 {
        self.period_secs
    }

    fn message(&self, round: u64, beacon: &Beacon) -> Result<Vec<u8>, BeaconError> {
        let mut hasher = Sha256::new();
        if self.chained {
            let previous = beacon
                .previous_signature
                .as_ref()
                .ok_or(BeaconError::MissingPreviousSignature)?;
            let expected_len = if round == 1 {
                BEACON_RANDOMNESS_BYTES
            } else {
                BLS_AGGREGATE_BYTES
            };
            if previous.len() != expected_len {
                return Err(BeaconError::InvalidPreviousSignature);
            }
            if round == 1 && *previous != self.genesis_seed {
                return Err(BeaconError::InvalidPreviousSignature);
            }
            hasher.update(previous);
        }
        hasher.update(round.to_be_bytes());
        Ok(hasher.finalize().to_vec())
    }

    /// Локальная верификация; возвращает `sha256(signature)` при успехе.
    pub fn verify_round(
        &self,
        round: u64,
        beacon: &Beacon,
    ) -> Result<[u8; BEACON_RANDOMNESS_BYTES], BeaconError> {
        if round == 0 {
            return Err(BeaconError::RoundZero);
        }
        if beacon.round != round {
            return Err(BeaconError::RoundMismatch);
        }
        if beacon.signature.len() != BLS_AGGREGATE_BYTES {
            return Err(BeaconError::Parse);
        }
        let message = self.message(round, beacon)?;
        let key =
            PublicKey::from_bytes(&self.public_key).map_err(|_| BeaconError::InvalidPublicKey)?;
        let signature =
            Signature::from_bytes(&beacon.signature).map_err(|_| BeaconError::InvalidSignature)?;
        if signature.verify(true, &message, BLS_DST, &[], &key, true) != BLST_ERROR::BLST_SUCCESS {
            return Err(BeaconError::InvalidSignature);
        }
        let randomness = Sha256::digest(&beacon.signature);
        let mut result = [0u8; BEACON_RANDOMNESS_BYTES];
        result.copy_from_slice(&randomness);
        Ok(result)
    }
}

/// Состояние внешнего beacon, измеренное вызывающим (без чтения wall-clock здесь).
#[derive(Clone, Copy, Debug)]
pub struct BeaconHealth {
    pub available: bool,
    pub verified: bool,
    pub latency_ms: u64,
}

/// Порог SLO beacon задаётся конфигурацией узла, не architectural-константой.
#[derive(Clone, Copy, Debug)]
pub struct BeaconSlo {
    pub max_latency_ms: u64,
}

/// Авто-переход на fallback G1 при недоступности, ошибке верификации или SLO-промахе.
#[must_use]
pub const fn select_beacon(health: &BeaconHealth, slo: &BeaconSlo) -> BeaconSource {
    if health.available && health.verified && health.latency_ms <= slo.max_latency_ms {
        BeaconSource::Drand
    } else {
        BeaconSource::FallbackG1
    }
}

#[cfg(test)]
mod tests {
    use core::num::NonZeroU32;

    use super::*;
    use crate::bls::BlsKeyPair;

    fn fixture() -> (DrandVerifier, BlsKeyPair, [u8; 32]) {
        let mut seed = [0u8; 32];
        seed[0] = 0x42;
        let key = BlsKeyPair::from_seed(&seed).expect("keygen");
        let genesis_seed = [0xA5; 32];
        let chain = ChainInfo::new(
            key.public_bytes().to_vec(),
            NonZeroU32::new(BEACON_ROUND_SECONDS as u32).expect("period"),
            1_595_431_050,
            genesis_seed.to_vec(),
            Scheme::PedersenBlsChained,
            "test-chain",
        );
        (
            DrandVerifier::from_chain_info(&chain).expect("verifier"),
            key,
            genesis_seed,
        )
    }

    fn signed_beacon(round: u64, previous: &[u8], key: &BlsKeyPair) -> Beacon {
        let mut hasher = Sha256::new();
        hasher.update(previous);
        hasher.update(round.to_be_bytes());
        let signature = key.sign(&hasher.finalize()).expect("sign");
        Beacon {
            round,
            signature: signature.to_vec(),
            previous_signature: Some(previous.to_vec()),
        }
    }

    #[test]
    fn verifies_local_round_and_detects_tampering() {
        let (verifier, key, genesis_seed) = fixture();
        assert_eq!(verifier.period_secs(), 30);
        let first = signed_beacon(1, &genesis_seed, &key);
        let first_sig = first.signature.clone();
        let second = signed_beacon(2, &first_sig, &key);
        assert!(
            verifier.verify_round(2, &second).is_ok(),
            "{:?}",
            verifier.verify_round(2, &second)
        );
        let mut tampered = second.clone();
        tampered.round = 3;
        assert!(verifier.verify_round(3, &tampered).is_err());
    }

    #[test]
    fn switches_to_fallback_on_unavailability_and_slo_miss() {
        let slo = BeaconSlo {
            max_latency_ms: 500,
        };
        assert_eq!(
            select_beacon(
                &BeaconHealth {
                    available: true,
                    verified: true,
                    latency_ms: 100,
                },
                &slo
            ),
            BeaconSource::Drand
        );
        for health in [
            BeaconHealth {
                available: false,
                verified: false,
                latency_ms: 0,
            },
            BeaconHealth {
                available: true,
                verified: false,
                latency_ms: 10,
            },
            BeaconHealth {
                available: true,
                verified: true,
                latency_ms: 501,
            },
        ] {
            assert_eq!(select_beacon(&health, &slo), BeaconSource::FallbackG1);
        }
    }
}

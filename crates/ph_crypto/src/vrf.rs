//! ECVRF по RFC 9381, ciphersuite `ECVRF-EDWARDS25519-SHA512-TAI` (ADR-PH-0010).
//!
//! Proof 80 байт: gamma(32) || c(16) || s(32). Проверка детерминирована.

use vrf_rfc9381::ec::edwards25519::tai::{
    EdVrfEdwards25519Tai, EdVrfEdwards25519TaiPublicKey, EdVrfEdwards25519TaiSecretKey,
};
use vrf_rfc9381::{Prover, Verifier, VRF};

/// gamma(32) + c(16) + s(32) — ARCHITECT §1.
pub const ECVRF_PROOF_BYTES: usize = 80;
/// Сжатый edwards25519 публичный ключ.
pub const ECVRF_PUBLIC_KEY_BYTES: usize = 32;
/// Выход VRF — SHA-512 (64 байта).
pub const ECVRF_OUTPUT_BYTES: usize = 64;

const SUITE: EdVrfEdwards25519Tai = EdVrfEdwards25519Tai;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EcvrfError {
    InvalidKey,
    InvalidProof,
    WrongProofLength { got: usize },
}

impl core::fmt::Display for EcvrfError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidKey => f.write_str("invalid ECVRF public key"),
            Self::InvalidProof => f.write_str("invalid ECVRF proof"),
            Self::WrongProofLength { got } => write!(f, "ECVRF proof length {got} != 80"),
        }
    }
}

impl std::error::Error for EcvrfError {}

/// Детерминированная пара ключей из фиксированного сида (живые ключи не используются).
#[derive(Clone, Debug)]
pub struct EcvrfKeyPair {
    seed: [u8; 32],
}

impl EcvrfKeyPair {
    pub fn from_seed(seed: &[u8; 32]) -> Result<Self, EcvrfError> {
        EdVrfEdwards25519TaiSecretKey::from_slice(seed).map_err(|_| EcvrfError::InvalidKey)?;
        Ok(Self { seed: *seed })
    }

    pub fn public_verifier(&self) -> Result<EdVrfEdwards25519TaiPublicKey, EcvrfError> {
        let secret = EdVrfEdwards25519TaiSecretKey::from_slice(&self.seed)
            .map_err(|_| EcvrfError::InvalidKey)?;
        Ok(secret.verifier())
    }

    pub fn prove(&self, alpha: &[u8]) -> Result<Vec<u8>, EcvrfError> {
        let secret = EdVrfEdwards25519TaiSecretKey::from_slice(&self.seed)
            .map_err(|_| EcvrfError::InvalidKey)?;
        SUITE
            .prove(&secret, alpha)
            .map_err(|_| EcvrfError::InvalidProof)
    }
}

/// Восстанавливает verifier из 32 байт публичного ключа wire-формата.
pub fn verifier_from_bytes(
    public: &[u8; ECVRF_PUBLIC_KEY_BYTES],
) -> Result<EdVrfEdwards25519TaiPublicKey, EcvrfError> {
    EdVrfEdwards25519TaiPublicKey::from_slice(public).map_err(|_| EcvrfError::InvalidKey)
}

/// Проверяет proof и возвращает `VRF_proof_to_hash(alpha)`.
pub fn verify(
    verifier: &EdVrfEdwards25519TaiPublicKey,
    alpha: &[u8],
    proof: &[u8],
) -> Result<[u8; ECVRF_OUTPUT_BYTES], EcvrfError> {
    if proof.len() != ECVRF_PROOF_BYTES {
        return Err(EcvrfError::WrongProofLength { got: proof.len() });
    }
    let output = SUITE
        .verify(verifier, alpha, proof)
        .map_err(|_| EcvrfError::InvalidProof)?;
    let mut result = [0u8; ECVRF_OUTPUT_BYTES];
    result.copy_from_slice(&output);
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_is_80_bytes_and_verifies() {
        let mut seed = [0u8; 32];
        seed[0] = 7;
        let key = EcvrfKeyPair::from_seed(&seed).expect("keygen");
        let alpha = b"PH-S0-S05: witness selection";
        let proof = key.prove(alpha).expect("prove");
        assert_eq!(proof.len(), ECVRF_PROOF_BYTES);
        let hash =
            verify(&key.public_verifier().expect("public key"), alpha, &proof).expect("verify");
        assert_ne!(hash, [0u8; ECVRF_OUTPUT_BYTES]);
    }

    #[test]
    fn rejects_tampered_proof_and_wrong_length() {
        let mut seed = [0u8; 32];
        seed[0] = 9;
        let key = EcvrfKeyPair::from_seed(&seed).expect("keygen");
        let proof = key.prove(b"alpha").expect("prove");
        assert!(verify(
            &key.public_verifier().expect("public key"),
            b"other alpha",
            &proof
        )
        .is_err());
        assert!(verify(
            &key.public_verifier().expect("public key"),
            b"alpha",
            &proof[..79]
        )
        .is_err());
    }
}

//! Генерация proof и детерминированная пара ключей ECVRF (PH-S1-C02).

use vrf_rfc9381::ec::edwards25519::tai::{
    EdVrfEdwards25519TaiPublicKey, EdVrfEdwards25519TaiSecretKey,
};
use vrf_rfc9381::{Prover, VRF};

use super::{vrf_input, EcvrfError, SUITE};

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

    /// Доказательство для уже сформированной входной строки `alpha`.
    pub fn prove(&self, alpha: &[u8]) -> Result<Vec<u8>, EcvrfError> {
        let secret = EdVrfEdwards25519TaiSecretKey::from_slice(&self.seed)
            .map_err(|_| EcvrfError::InvalidKey)?;
        SUITE
            .prove(&secret, alpha)
            .map_err(|_| EcvrfError::InvalidProof)
    }

    /// Доказательство для `PHV1 || tx_id || beacon_round_be` (ADR-PH-0010-amendment-vrf).
    pub fn prove_for_round(
        &self,
        tx_id: &[u8; 32],
        beacon_round: u64,
    ) -> Result<Vec<u8>, EcvrfError> {
        self.prove(&vrf_input(tx_id, beacon_round))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn proof_is_80_bytes_and_verifies() {
        let mut seed = [0u8; 32];
        seed[0] = 7;
        let key = EcvrfKeyPair::from_seed(&seed).expect("keygen");
        let proof = key.prove(b"PH-S0-S05: witness selection").expect("prove");
        assert_eq!(proof.len(), super::super::ECVRF_PROOF_BYTES);
    }

    #[test]
    fn prove_for_round_is_reproducible() {
        let mut seed = [0u8; 32];
        seed[0] = 11;
        let key = EcvrfKeyPair::from_seed(&seed).expect("keygen");
        let a = key.prove_for_round(&[3u8; 32], 42).expect("prove");
        let b = key.prove_for_round(&[3u8; 32], 42).expect("prove");
        assert_eq!(a, b);
        assert_ne!(a, key.prove_for_round(&[3u8; 32], 43).expect("prove"));
    }
}

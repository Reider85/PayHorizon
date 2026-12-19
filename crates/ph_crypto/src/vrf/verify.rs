//! Верификация proof, `VRF_proof_to_hash` и интеграция с beacon-раундом (PH-S1-C02).

use vrf_rfc9381::ec::edwards25519::tai::EdVrfEdwards25519TaiPublicKey;
use vrf_rfc9381::{Verifier, VRF};

use super::{
    vrf_input, EcvrfError, ECVRF_OUTPUT_BYTES, ECVRF_PROOF_BYTES, ECVRF_PUBLIC_KEY_BYTES, SUITE,
};

/// Восстанавливает verifier из 32 байт публичного ключа wire-формата.
pub fn verifier_from_bytes(
    public: &[u8; ECVRF_PUBLIC_KEY_BYTES],
) -> Result<EdVrfEdwards25519TaiPublicKey, EcvrfError> {
    EdVrfEdwards25519TaiPublicKey::from_slice(public).map_err(|_| EcvrfError::InvalidKey)
}

/// Проверяет proof и возвращает `VRF_proof_to_hash(alpha)`.
///
/// Чистая функция: ARCHITECT §1/< 1 мс (§7), без float/wall-clock/random;
/// любая некорректная длина — типизированная ошибка, не паника.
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
    let output: &[u8] = output.as_ref();
    output.try_into().map_err(|_| EcvrfError::InvalidProof)
}

/// Явный `VRF_proof_to_hash` (RFC 9381) — тот же результат, что у `verify`.
pub fn hash_to_output(
    verifier: &EdVrfEdwards25519TaiPublicKey,
    alpha: &[u8],
    proof: &[u8],
) -> Result<[u8; ECVRF_OUTPUT_BYTES], EcvrfError> {
    verify(verifier, alpha, proof)
}

/// Проверка proof для доменного входа `PHV1 || tx_id || beacon_round_be`.
pub fn verify_round(
    verifier: &EdVrfEdwards25519TaiPublicKey,
    tx_id: &[u8; 32],
    beacon_round: u64,
    proof: &[u8],
) -> Result<[u8; ECVRF_OUTPUT_BYTES], EcvrfError> {
    verify(verifier, &vrf_input(tx_id, beacon_round), proof)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vrf::EcvrfKeyPair;

    fn key() -> EcvrfKeyPair {
        let mut seed = [0u8; 32];
        seed[0] = 9;
        EcvrfKeyPair::from_seed(&seed).expect("keygen")
    }

    #[test]
    fn rejects_tampered_proof_wrong_length_and_wrong_alpha() {
        let key = key();
        let verifier = key.public_verifier().expect("public key");
        let proof = key.prove(b"alpha").expect("prove");
        assert!(verify(&verifier, b"other alpha", &proof).is_err());
        assert_eq!(
            verify(&verifier, b"alpha", &proof[..79]),
            Err(EcvrfError::WrongProofLength { got: 79 })
        );
        let mut tampered = proof.clone();
        tampered[0] ^= 0x01;
        assert_eq!(
            verify(&verifier, b"alpha", &tampered),
            Err(EcvrfError::InvalidProof)
        );
    }

    #[test]
    fn round_verification_uses_domain_tagged_input() {
        let key = key();
        let verifier = key.public_verifier().expect("public key");
        let tx_id = [5u8; 32];
        let proof = key.prove_for_round(&tx_id, 123).expect("prove");
        let output = verify_round(&verifier, &tx_id, 123, &proof).expect("verify");
        assert_ne!(output, [0u8; ECVRF_OUTPUT_BYTES]);
        assert_eq!(
            hash_to_output(&verifier, &vrf_input(&tx_id, 123), &proof),
            Ok(output)
        );
        assert!(verify_round(&verifier, &tx_id, 124, &proof).is_err());
        assert!(verify_round(&verifier, &[6u8; 32], 123, &proof).is_err());
    }
}

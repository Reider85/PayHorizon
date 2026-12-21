//! Property-тесты публичного API `ph_crypto::vrf` (PH-S1-C02, наследие PH-S0-O08).
//!
//! Каждое свойство содержит ссылку на источник требования в docstring.
//! Харнесс будет систематизирован в PH-S1-S05.

use ph_crypto::vrf::{
    verifier_from_bytes, verify, verify_round, vrf_input, EcvrfError, EcvrfKeyPair,
    ECVRF_PROOF_BYTES, PHV1_DOMAIN_TAG,
};
use proptest::prelude::*;

fn key_from(seed: u8) -> EcvrfKeyPair {
    let mut seed_bytes = [0u8; 32];
    seed_bytes[0] = seed;
    EcvrfKeyPair::from_seed(&seed_bytes).expect("keygen")
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: Some(Box::new(
            proptest::test_runner::FileFailurePersistence::Direct("regressions/vrf_properties.txt"),
        )),
        ..ProptestConfig::default()
    })]

    /// PH-S1-C02 п.4/ARCHITECT §1: proof детерминирован для одинаковых входов.
    #[test]
    fn proof_is_deterministic(seed in 1u8..=255, round in any::<u64>(), tx_byte in any::<u8>()) {
        let key = key_from(seed);
        let tx_id = [tx_byte; 32];
        let first = key.prove_for_round(&tx_id, round).expect("prove");
        let second = key.prove_for_round(&tx_id, round).expect("prove");
        prop_assert_eq!(first.len(), ECVRF_PROOF_BYTES);
        prop_assert_eq!(first, second);
    }

    /// PH-S1-C02 п.4: чужой pk, чужой round и чужой tx reject.
    #[test]
    fn foreign_key_round_and_tx_are_rejected(
        seed in 1u8..=255,
        other_seed in 1u8..=255,
        round in any::<u64>(),
        tx_byte in any::<u8>(),
    ) {
        prop_assume!(seed != other_seed);
        let key = key_from(seed);
        let other = key_from(other_seed);
        let tx_id = [tx_byte; 32];
        let proof = key.prove_for_round(&tx_id, round).expect("prove");

        let verifier = key.public_verifier().expect("verifier");
        let other_verifier = other.public_verifier().expect("other verifier");
        prop_assert!(verify_round(&verifier, &tx_id, round, &proof).is_ok());
        prop_assert!(verify_round(&other_verifier, &tx_id, round, &proof).is_err());
        prop_assert!(verify_round(&verifier, &tx_id, round.wrapping_add(1), &proof).is_err());
        prop_assert!(verify_round(&verifier, &[tx_byte.wrapping_add(1); 32], round, &proof).is_err());
    }

    /// PH-S1-C02 п.4/инвариант PH-S1-S05: malformed proof — типизированная ошибка, не паника.
    #[test]
    fn malformed_proof_is_typed_error(bytes in prop::collection::vec(any::<u8>(), 0..160)) {
        let key = key_from(7);
        let verifier = key.public_verifier().expect("verifier");
        let alpha = vrf_input(&[1u8; 32], 1);

        match verify(&verifier, &alpha, &bytes) {
            Ok(_) | Err(EcvrfError::InvalidProof) | Err(EcvrfError::WrongProofLength { .. }) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
        if bytes.len() != ECVRF_PROOF_BYTES {
            prop_assert_eq!(
                verify(&verifier, &alpha, &bytes),
                Err(EcvrfError::WrongProofLength { got: bytes.len() })
            );
        }
    }

    /// PH-S1-C02 п.5/wire-format-v1 §2.2: домен PHV1 разделяет VRF-вход от PHX1-подписи.
    #[test]
    fn domain_tag_prevents_cross_protocol_reuse(round in any::<u64>(), tx_byte in any::<u8>()) {
        let key = key_from(3);
        let verifier = key.public_verifier().expect("verifier");
        let tx_id = [tx_byte; 32];
        let alpha = vrf_input(&tx_id, round);
        prop_assert_eq!(&alpha[..4], PHV1_DOMAIN_TAG);

        let untagged: Vec<u8> = tx_id
            .iter()
            .copied()
            .chain(round.to_be_bytes().iter().copied())
            .collect();
        prop_assert_ne!(alpha.as_slice(), untagged.as_slice());

        let proof = key.prove(&alpha).expect("prove");
        prop_assert!(verify(&verifier, &alpha, &proof).is_ok());
        prop_assert!(verify(&verifier, &untagged, &proof).is_err());
    }

    /// PH-S1-C02 п.4/инвариант PH-S1-S05: произвольные 32 байта публичного ключа — ошибка или успех, без паники.
    #[test]
    fn arbitrary_public_key_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), 32)) {
        let mut public = [0u8; 32];
        public.copy_from_slice(&bytes);
        let _ = verifier_from_bytes(&public);
    }
}

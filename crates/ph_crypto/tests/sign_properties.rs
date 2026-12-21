//! Property-тесты публичного API `ph_crypto::sign` (PH-S1-C03, наследие PH-S0-O08).
//!
//! Каждое свойство содержит ссылку на источник требования в docstring.
//! Харнесс будет систематизирован в PH-S1-S05.

use ph_crypto::sign::{
    alg_id_from_wire_bytes, verify_ed25519, verify_transaction_bytes, AlgId, Ed25519KeyPair,
    SignError, ED25519_PUBLIC_KEY_BYTES,
};
use proptest::prelude::*;

fn key_from(seed: u8) -> Ed25519KeyPair {
    let mut seed_bytes = [0u8; ED25519_PUBLIC_KEY_BYTES];
    seed_bytes[0] = seed;
    Ed25519KeyPair::from_seed(&seed_bytes)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: Some(Box::new(
            proptest::test_runner::FileFailurePersistence::Direct("regressions/sign_properties.txt"),
        )),
        ..ProptestConfig::default()
    })]

    /// PH-S1-C03 п.1: круговая подпись/верификация ed25519 для любого сообщения.
    #[test]
    fn ed25519_round_trip(seed in 1u8..=255, message in prop::collection::vec(any::<u8>(), 0..64)) {
        let key = key_from(seed);
        let signature = key.sign(&message);
        prop_assert_eq!(signature.len(), 64);
        prop_assert!(verify_ed25519(&key.public_bytes(), &message, &signature).is_ok());
    }

    /// PH-S1-C03 п.1/wire-format-v1 §1 I-4: публичный ключ кодируется детерминированно.
    #[test]
    fn public_key_encoding_is_deterministic(seed in any::<u8>()) {
        let first = key_from(seed);
        let second = key_from(seed);
        prop_assert_eq!(first.public_bytes(), second.public_bytes());
        prop_assert_eq!(first.public_bytes().len(), ED25519_PUBLIC_KEY_BYTES);
    }

    /// PH-S1-C03 п.1: чужой ключ и чужое сообщение не проходят верификацию.
    #[test]
    fn foreign_key_and_message_are_rejected(
        seed in 1u8..=255,
        other_seed in 1u8..=255,
        byte in any::<u8>(),
    ) {
        prop_assume!(seed != other_seed);
        let message = [byte; 32];
        let signature = key_from(seed).sign(&message);
        prop_assert!(verify_ed25519(&key_from(seed).public_bytes(), &message, &signature).is_ok());
        prop_assert!(verify_ed25519(&key_from(other_seed).public_bytes(), &message, &signature).is_err());
        prop_assert!(verify_ed25519(&key_from(seed).public_bytes(), &[byte.wrapping_add(1); 32], &signature).is_err());
    }

    /// PH-S1-C03 «тесты»/PH-S1-S05: мусор в подписи — только типизированная ошибка, без паники.
    #[test]
    fn garbage_signature_bytes_are_typed_errors(
        seed in any::<u8>(),
        bytes in prop::collection::vec(any::<u8>(), 0..130),
    ) {
        let public = key_from(seed).public_bytes();
        match verify_ed25519(&public, b"msg", &bytes) {
            Ok(_) | Err(SignError::InvalidSignature) | Err(SignError::WrongSignatureLen { .. }) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
        if bytes.len() != 64 {
            let is_wrong_len = matches!(verify_ed25519(&public, b"msg", &bytes), Err(SignError::WrongSignatureLen { got: _, expected: _ }));
            prop_assert!(is_wrong_len);
        }
    }

    /// PH-S1-C03 п.3: все слоты кроме 0x00 зарезервированы или прикладные — reject.
    #[test]
    fn only_ed25519_alg_id_is_implemented(byte in 1u8..=255) {
        let alg = AlgId::try_from(byte).expect("all bytes are mapped");
        prop_assert!(!alg.is_implemented());
        prop_assert_eq!(alg.code(), byte);
        prop_assert!(matches!(
            verify_transaction_bytes(&tx_bytes_with_alg(byte)),
            Err(SignError::UnimplementedAlgId(_))
        ));
    }

    /// PH-S1-C03 п.3/PH-S1-S05: произвольные байты wire — типизированный исход, без паники.
    #[test]
    fn arbitrary_wire_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), 0..64)) {
        let _ = alg_id_from_wire_bytes(&bytes);
        let _ = verify_transaction_bytes(&bytes);
    }
}

/// Минимальная каноническая TX с подменённым байтом `alg_id` (смещение 7).
fn tx_bytes_with_alg(alg: u8) -> Vec<u8> {
    use ph_chain::{AlgId as WireAlgId, CommitteeClass, Extension, Transaction};

    let tx = Transaction {
        committee_class: CommitteeClass::Normal,
        alg_id: WireAlgId::Ed25519,
        nonce: 1,
        fee: 0,
        sender: [0xAA; 32],
        recipient: [0xBB; 32],
        payload: Vec::new(),
        signature: vec![0u8; 64],
        extensions: Vec::<Extension>::new(),
    };
    let mut bytes = tx.encode().expect("encode");
    bytes[7] = alg;
    bytes
}

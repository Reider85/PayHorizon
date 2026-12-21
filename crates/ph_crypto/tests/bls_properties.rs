//! Property-тесты публичного API `ph_crypto::bls` (PH-S1-S05: все публичные API).
//!
//! Каждое свойство содержит ссылку на источник требования в docstring.

use ph_crypto::bls::{
    check_threshold, threshold, AggregateSignature, BlsError, BlsKeyPair, BLS_AGGREGATE_BYTES,
    BLS_PUBLIC_KEY_BYTES,
};
use proptest::prelude::*;

fn keys(seed: u8, count: usize) -> Vec<BlsKeyPair> {
    (0..count)
        .map(|index| {
            let mut bytes = [0u8; 32];
            bytes[0] = seed;
            bytes[1] = index as u8;
            BlsKeyPair::from_seed(&bytes).expect("keygen")
        })
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: Some(Box::new(
            proptest::test_runner::FileFailurePersistence::Direct("regressions/bls_properties.txt"),
        )),
        ..ProptestConfig::default()
    })]

    /// ARCHITECT §1 / ADR-PH-0001: t = floor(2n/3)+1 для обоих классов комитета.
    #[test]
    fn horizon_threshold_formula_for_every_committee_class(n in 1usize..=64) {
        let needed = threshold(n);
        prop_assert_eq!(needed, (2 * n) / 3 + 1);
        prop_assert!(check_threshold(n, needed).is_ok());
        if needed > 0 {
            prop_assert_eq!(
                check_threshold(n, needed - 1),
                Err(BlsError::NotEnoughShares { got: needed - 1, needed })
            );
        }
        prop_assert_eq!(threshold(16), 11);
        prop_assert_eq!(threshold(64), 43);
    }

    /// ARCHITECT §1, §8 G8 / PH-S1-C01 п.2: агрегат детерминирован и привязан к сообщению.
    #[test]
    fn aggregate_verify_is_deterministic_and_message_bound(
        seed in 1u8..=255,
        message in prop::collection::vec(any::<u8>(), 0..64),
    ) {
        let all = keys(seed, 4);
        let needed = threshold(4);
        let shares: Vec<[u8; BLS_AGGREGATE_BYTES]> = all[..needed]
            .iter()
            .map(|key| key.sign(&message).expect("sign"))
            .collect();
        let first = AggregateSignature::from_shares(&shares).expect("aggregate");
        let second = AggregateSignature::from_shares(&shares).expect("aggregate");
        prop_assert_eq!(first.as_bytes(), second.as_bytes());
        let parsed = AggregateSignature::from_bytes(first.as_bytes()).expect("parse");
        prop_assert_eq!(first.as_bytes(), parsed.as_bytes());

        let pks: Vec<[u8; BLS_PUBLIC_KEY_BYTES]> = all[..needed]
            .iter()
            .map(|key| *key.public_bytes())
            .collect();
        prop_assert!(first.verify(&message, &pks).expect("verify"));
        let mut tampered = message.clone();
        tampered.push(0xA5);
        prop_assert!(!first.verify(&tampered, &pks).expect("verify"));
    }

    /// Инвариант PH-S1-S05: пустой комитет — типизированная ошибка, не паника.
    #[test]
    fn empty_committee_is_typed_error(message_byte in any::<u8>()) {
        prop_assert_eq!(AggregateSignature::from_shares(&[]), Err(BlsError::EmptyCommittee));
        let aggregate = AggregateSignature::from_shares(&[[0u8; BLS_AGGREGATE_BYTES]; 1]);
        match aggregate {
            Ok(aggregate) => prop_assert_eq!(aggregate.verify(&[message_byte], &[]), Err(BlsError::EmptyCommittee)),
            Err(BlsError::InvalidSignature) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }

    /// Инвариант PH-S1-S05: произвольные 96 байт агрегата — ошибка или успех, без паники.
    #[test]
    fn arbitrary_aggregate_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), BLS_AGGREGATE_BYTES)) {
        let mut aggregate = [0u8; BLS_AGGREGATE_BYTES];
        aggregate.copy_from_slice(&bytes);
        match AggregateSignature::from_bytes(&aggregate) {
            Ok(_) | Err(BlsError::InvalidSignature) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }

    /// Инвариант PH-S1-S05: произвольные публичные ключи — ошибка или результат, без паники.
    #[test]
    fn arbitrary_public_key_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), BLS_PUBLIC_KEY_BYTES)) {
        let mut public = [0u8; BLS_PUBLIC_KEY_BYTES];
        public.copy_from_slice(&bytes);
        let key = keys(1, 1).remove(0);
        let aggregate = AggregateSignature::from_shares(&[key.sign(b"PH-S1-S05 bls").expect("sign")])
            .expect("aggregate");
        match aggregate.verify(b"PH-S1-S05 bls", &[public]) {
            Ok(_) | Err(BlsError::InvalidKey) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }

    /// Инвариант PH-S1-S05: произвольное сообщение подписывается и верифицируется без паники.
    #[test]
    fn arbitrary_message_bytes_never_panic(message in prop::collection::vec(any::<u8>(), 0..128)) {
        let key = keys(2, 1).remove(0);
        let signature = key.sign(&message).expect("sign");
        let aggregate = AggregateSignature::from_shares(&[signature]).expect("aggregate");
        prop_assert!(aggregate.verify(&message, &[*key.public_bytes()]).expect("verify"));
    }
}

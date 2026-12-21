//! Property-тесты публичного API `ph_crypto::beacon` (PH-S1-S05: все публичные API).
//!
//! Каждое свойство содержит ссылку на источник требования в docstring.

use core::num::NonZeroU32;

use drand::{Beacon, ChainInfo, Scheme};
use ph_crypto::beacon::{
    select_beacon, BeaconError, BeaconHealth, BeaconSlo, BeaconSource, DrandVerifier,
    BEACON_ROUND_SECONDS,
};
use ph_crypto::bls::BlsKeyPair;
use proptest::prelude::*;
use sha2::{Digest, Sha256};

fn verifier_and_key(seed: u8, genesis_seed: [u8; 32]) -> (DrandVerifier, BlsKeyPair) {
    let mut bytes = [0u8; 32];
    bytes[0] = seed;
    let key = BlsKeyPair::from_seed(&bytes).expect("keygen");
    let chain = ChainInfo::new(
        key.public_bytes().to_vec(),
        NonZeroU32::new(BEACON_ROUND_SECONDS as u32).expect("period"),
        1_595_431_050,
        genesis_seed.to_vec(),
        Scheme::PedersenBlsChained,
        "ph-s1-s05",
    );
    (
        DrandVerifier::from_chain_info(&chain).expect("verifier"),
        key,
    )
}

fn signed_beacon(round: u64, previous: &[u8], key: &BlsKeyPair) -> Beacon {
    let mut hasher = Sha256::new();
    hasher.update(previous);
    hasher.update(round.to_be_bytes());
    Beacon {
        round,
        signature: key.sign(&hasher.finalize()).expect("sign").to_vec(),
        previous_signature: Some(previous.to_vec()),
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: Some(Box::new(
            proptest::test_runner::FileFailurePersistence::Direct("regressions/beacon_properties.txt"),
        )),
        ..ProptestConfig::default()
    })]

    /// ARCHITECT §3, §7 / G1: выбор источника — drand только при доступности, верификации и SLO.
    #[test]
    fn beacon_selection_is_exact_for_health_and_slo(
        available in any::<bool>(),
        verified in any::<bool>(),
        latency in any::<u64>(),
        max_latency in any::<u64>(),
    ) {
        let health = BeaconHealth { available, verified, latency_ms: latency };
        let slo = BeaconSlo { max_latency_ms: max_latency };
        let expected = if available && verified && latency <= max_latency {
            BeaconSource::Drand
        } else {
            BeaconSource::FallbackG1
        };
        prop_assert_eq!(select_beacon(&health, &slo), expected);
    }

    /// ARCHITECT §1 / ADR-PH-0001: подписанный раунд верифицируется, подмена — типизированный reject.
    #[test]
    fn signed_round_verifies_and_tampering_is_typed(
        seed in 1u8..=255,
        genesis_byte in any::<u8>(),
    ) {
        let genesis = [genesis_byte; 32];
        let (verifier, key) = verifier_and_key(seed, genesis);
        let first = signed_beacon(1, &genesis, &key);
        let first_signature = first.signature.clone();
        let second = signed_beacon(2, &first_signature, &key);
        prop_assert_eq!(verifier.period_secs(), BEACON_ROUND_SECONDS as u32);
        prop_assert!(verifier.verify_round(2, &second).is_ok());

        prop_assert_eq!(verifier.verify_round(3, &second), Err(BeaconError::RoundMismatch));

        let mut tampered = second.clone();
        tampered.signature[0] ^= 0x01;
        match verifier.verify_round(2, &tampered) {
            Err(BeaconError::InvalidSignature) => {}
            other => prop_assert!(false, "unexpected result: {other:?}"),
        }
    }

    /// ARCHITECT §3: раунд 0 не является beacon — типизированная ошибка.
    #[test]
    fn round_zero_is_typed_error(genesis_byte in any::<u8>()) {
        let genesis = [genesis_byte; 32];
        let (verifier, key) = verifier_and_key(1, genesis);
        let beacon = signed_beacon(0, &genesis, &key);
        prop_assert_eq!(verifier.verify_round(0, &beacon), Err(BeaconError::RoundZero));
    }

    /// Инвариант PH-S1-S05: произвольные поля beacon — ошибка или успех, без паники.
    #[test]
    fn arbitrary_beacon_fields_never_panic(
        round in 1u64..=u64::MAX,
        signature in prop::collection::vec(any::<u8>(), 0..100),
        previous in prop::collection::vec(any::<u8>(), 0..100),
    ) {
        let (verifier, _) = verifier_and_key(2, [0x5A; 32]);
        let beacon = Beacon {
            round,
            signature,
            previous_signature: Some(previous),
        };
        match verifier.verify_round(round, &beacon) {
            Ok(_)
            | Err(BeaconError::RoundMismatch)
            | Err(BeaconError::Parse)
            | Err(BeaconError::InvalidPublicKey)
            | Err(BeaconError::InvalidSignature)
            | Err(BeaconError::MissingPreviousSignature)
            | Err(BeaconError::InvalidPreviousSignature) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }
}

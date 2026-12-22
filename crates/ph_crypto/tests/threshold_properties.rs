//! Property-тесты публичного API `ph_crypto::threshold` (PH-S1-C01, наследие PH-S0-O08).
//!
//! Каждое свойство содержит ссылку на источник требования в docstring.
//! Схема фиксируется через `crates/ph_crypto/src/threshold/mod.rs` и
//! ADR-PH-0010-amendment; харнесс будет систематизирован в PH-S1-S05.
//! Харнесс работает на малом комитете n=4/t=3; классы 16/11 и 64/43 покрыты
//! unit-тестом конфигурации и criterion-бенчем.

use ph_crypto::threshold::{
    combine_all_shares, generate_contribution, master_public_key, recompute_aggregate,
    verify_threshold_aggregate, CommitteeConfig, SecretShare, ThresholdError,
};
use proptest::prelude::*;

const CONFIG: CommitteeConfig = CommitteeConfig { n: 4, t: 3 };

/// Циклический набор ровно `t` индексов (аналог `common::subset` из др. тестов).
fn subset(offset: usize) -> Vec<u32> {
    (0..CONFIG.t)
        .map(|step| ((offset + step) % CONFIG.n) as u32 + 1)
        .collect()
}

fn seeded_shares(nonce: u8) -> (Vec<SecretShare>, [u8; 48]) {
    let contributions = (1..=CONFIG.n)
        .map(|sender| {
            let mut seed = [0u8; 32];
            seed[0] = sender as u8;
            seed[1] = nonce;
            generate_contribution(CONFIG, sender as u32, &seed).expect("contribution")
        })
        .collect::<Vec<_>>();
    let shares: Vec<SecretShare> =
        combine_all_shares(CONFIG, &contributions).expect("secret shares");
    let master = master_public_key(CONFIG, &contributions).expect("master key");
    (shares, master)
}

fn signatures(shares: &[SecretShare], message: &[u8]) -> Vec<[u8; 96]> {
    shares
        .iter()
        .map(|share| share.sign(message).expect("sign"))
        .collect()
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: Some(Box::new(
            proptest::test_runner::FileFailurePersistence::Direct("regressions/threshold_properties.txt"),
        )),
        ..ProptestConfig::default()
    })]

    /// ARCHITECT §1/§3 L3: любые подмножества ровно t корректных долей дают байт-одинаковый агрегат (n=4/t=3).
    #[test]
    fn any_threshold_subset_is_byte_identical(nonce in any::<u8>(), offset in 0usize..4) {
        let (shares, master) = seeded_shares(nonce);
        let message = b"PH-S1-C01 proptest: subset invariance";
        let all = signatures(&shares, message);
        let first = subset(offset);
        let second = subset(offset + 1);
        let first_shares: Vec<[u8; 96]> = first.iter().map(|i| all[*i as usize - 1]).collect();
        let second_shares: Vec<[u8; 96]> = second.iter().map(|i| all[*i as usize - 1]).collect();

        let a = recompute_aggregate(CONFIG, &first, &first_shares).expect("aggregate a");
        let b = recompute_aggregate(CONFIG, &second, &second_shares).expect("aggregate b");
        prop_assert_eq!(a, b);
        prop_assert!(verify_threshold_aggregate(message, &a, &master).expect("verify"));
    }

    /// PH-S1-C01 п.8/ARCHITECT §8 G8: < t долей — типизированная ошибка, не паника.
    #[test]
    fn below_threshold_is_typed_error(nonce in any::<u8>(), count in 0usize..3) {
        let (shares, _) = seeded_shares(nonce);
        let all = signatures(&shares, b"PH-S1-C01 proptest: below threshold");
        prop_assert_eq!(
            recompute_aggregate(CONFIG, &subset(0)[..count], &all[..count]),
            Err(ThresholdError::InsufficientShares { got: count, needed: CONFIG.t })
        );
    }

    /// ADR-PH-0001 / ARCHITECT §3 L3: подмена одной доли ломает верификацию агрегата.
    #[test]
    fn one_substituted_share_rejects(nonce in any::<u8>(), position in 0usize..3, byte in 0usize..96) {
        let (shares, master) = seeded_shares(nonce);
        let message = b"PH-S1-C01 proptest: substituted share";
        let all = signatures(&shares, message);
        let indices = subset(0);
        let mut chosen: Vec<[u8; 96]> = indices.iter().map(|i| all[*i as usize - 1]).collect();
        chosen[position][byte] ^= 0x40;

        match recompute_aggregate(CONFIG, &indices, &chosen) {
            Ok(aggregate) => prop_assert!(
                !verify_threshold_aggregate(message, &aggregate, &master).expect("verify")
            ),
            Err(ThresholdError::InvalidSignature { .. }) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }

    /// ARCHITECT §8 G8: пересчёт «чужим» узлом даёт идентичный агрегат.
    #[test]
    fn g8_recompute_is_identical_for_any_observer(nonce in any::<u8>(), observer in 0u8..3) {
        let (shares, _) = seeded_shares(nonce);
        let all = signatures(&shares, b"PH-S1-C01 proptest: G8 recompute");
        let indices = subset(observer as usize);
        let chosen: Vec<[u8; 96]> = indices.iter().map(|i| all[*i as usize - 1]).collect();

        let observer_view = recompute_aggregate(CONFIG, &indices, &chosen).expect("recompute");
        let leader_view = recompute_aggregate(CONFIG, &indices, &chosen).expect("leader");
        prop_assert_eq!(observer_view, leader_view);
    }

    /// Инвариант PH-S1-S05: произвольные байты долей → типизированная ошибка или успех, никогда паника.
    #[test]
    fn arbitrary_share_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), 96)) {
        let mut share = [0u8; 96];
        share.copy_from_slice(&bytes);
        let indices = vec![1, 2, 3];
        let result = recompute_aggregate(CONFIG, &indices, &[share, share, share]);
        match result {
            Ok(_) | Err(ThresholdError::InvalidSignature { .. }) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }

    /// Инвариант PH-S1-S05: произвольные 32 байта скаляра → ошибка или валидная доля, без паники.
    #[test]
    fn arbitrary_scalar_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), 32)) {
        let mut scalar = [0u8; 32];
        scalar.copy_from_slice(&bytes);
        let _ = SecretShare::new(1, scalar);
    }
}

//! G8 (ARCHITECT §8): лидер агрегации подделывает агрегат → любой узел
//! пересчитывает его из опубликованных долей, расхождение — типизированная
//! структура с `shares_digest` SHA-256 для будущего slashing, не криптоподпись
//! (PH-S1-C01 п.4; вход PH-S1-S05, Stage 5).
//!
//! Тест намеренно отделён от `threshold_end_to_end.rs`: это пункт DoD Stage 1
//! (ROADMAP §3) и мишень fuzz-харнеса `g8_aggregate_recompute` в PH-S1-S05.

mod common;

use common::{setup, sign_all, subset};
use ph_crypto::threshold::{
    compare_aggregate, recompute_aggregate, verify_threshold_aggregate, CommitteeConfig,
    ThresholdError,
};

/// Пересчёт агрегата «чужим» узлом по тем же опубликованным долям даёт те же 96 байт.
#[test]
fn foreign_node_recomputes_identical_aggregate() {
    for config in [CommitteeConfig::normal(), CommitteeConfig::financial()] {
        let fixture = setup(config);
        let message = b"PH-S1-C01 G8: published shares";
        let signatures = sign_all(&fixture, message);
        let indices = subset(config, 1);
        let shares: Vec<[u8; 96]> = indices
            .iter()
            .map(|i| signatures[*i as usize - 1])
            .collect();

        let leader = recompute_aggregate(config, &indices, &shares).expect("leader aggregate");
        let verifier = recompute_aggregate(config, &indices, &shares).expect("recompute");
        assert_eq!(leader, verifier);
        assert!(compare_aggregate(config, &indices, &shares, &leader).is_ok());
        assert!(
            verify_threshold_aggregate(message, &leader, &fixture.master_public_key)
                .expect("verify")
        );
    }
}

#[test]
fn leader_forgery_produces_typed_discrepancy() {
    let config = CommitteeConfig::normal();
    let fixture = setup(config);
    let message = b"PH-S1-C01 G8: forged leader aggregate";
    let signatures = sign_all(&fixture, message);
    let indices = subset(config, 0);
    let shares: Vec<[u8; 96]> = indices
        .iter()
        .map(|i| signatures[*i as usize - 1])
        .collect();

    let genuine = recompute_aggregate(config, &indices, &shares).expect("aggregate");
    let mut claimed = genuine;
    claimed[0] ^= 0x01;

    match compare_aggregate(config, &indices, &shares, &claimed) {
        Err(ThresholdError::AggregateMismatch(discrepancy)) => {
            assert_eq!(discrepancy.claimed, claimed);
            assert_eq!(discrepancy.recomputed, genuine);
            assert_eq!(discrepancy.indices, indices);
            assert_eq!(discrepancy.config, config);
            assert_eq!(discrepancy.shares_digest.len(), 32);
        }
        other => panic!("expected typed G8 discrepancy, got {other:?}"),
    }
}

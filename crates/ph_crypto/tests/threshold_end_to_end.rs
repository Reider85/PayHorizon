//! Сквозной тест пороговой BLS PH-S1-C01: DKG → доли → агрегат → верификация.
//!
//! Сообщение берётся из эталонного wire-кодировщика `ph_chain`
//! (`WitnessConfirmation::bls_message`, docs/SPEC/wire-format-v1.md §4.3),
//! чтобы не дублировать раскладку `PHB1 ‖ tx_id ‖ source ‖ round`.

mod common;

use common::{setup, sign_all, subset};
use ph_chain::{BeaconSource, CommitteeClass, WitnessConfirmation};
use ph_crypto::threshold::{
    recompute_aggregate, verify_threshold_aggregate, CommitteeConfig, ThresholdError,
};

fn witness_message(class: CommitteeClass) -> Vec<u8> {
    WitnessConfirmation {
        committee_class: class,
        beacon_source: BeaconSource::Drand,
        beacon_round: 42,
        tx_id: [0x11; 32],
        vrf_proof: [0x22; 80],
        bls_aggregate: [0; 96],
        extensions: Vec::new(),
    }
    .bls_message()
}

#[test]
fn threshold_signature_verifies_for_both_committee_classes() {
    for (config, class) in [
        (CommitteeConfig::normal(), CommitteeClass::Normal),
        (CommitteeConfig::financial(), CommitteeClass::Financial),
    ] {
        assert_eq!(witness_message(class).len(), 45);
        let fixture = setup(config);
        let message = witness_message(class);
        let signatures = sign_all(&fixture, &message);
        let indices = subset(config, 0);

        let aggregate = recompute_aggregate(
            config,
            &indices,
            &indices
                .iter()
                .map(|i| signatures[*i as usize - 1])
                .collect::<Vec<_>>(),
        )
        .expect("aggregate");

        assert_eq!(aggregate.len(), 96);
        assert!(
            verify_threshold_aggregate(&message, &aggregate, &fixture.master_public_key)
                .expect("verify")
        );
    }
}

#[test]
fn any_threshold_subset_yields_byte_identical_aggregate() {
    let config = CommitteeConfig::normal();
    let fixture = setup(config);
    let message = b"PH-S1-C01: subset invariance (ARCHITECT G8)";
    let signatures = sign_all(&fixture, message);

    let mut reference = None;
    for offset in 0..config.n {
        let indices = subset(config, offset);
        let shares: Vec<[u8; 96]> = indices
            .iter()
            .map(|i| signatures[*i as usize - 1])
            .collect();
        let aggregate = recompute_aggregate(config, &indices, &shares).expect("aggregate");
        assert!(
            verify_threshold_aggregate(message, &aggregate, &fixture.master_public_key)
                .expect("verify")
        );
        match &reference {
            None => reference = Some(aggregate),
            Some(first) => assert_eq!(*first, aggregate),
        }
    }
}

#[test]
fn below_threshold_is_typed_error_without_panic() {
    let config = CommitteeConfig::normal();
    let fixture = setup(config);
    let signatures = sign_all(&fixture, b"PH-S1-C01: below threshold");
    let indices = subset(config, 0);
    let too_few_indices = &indices[..config.t - 1];
    let too_few_shares = &signatures[..config.t - 1];

    assert_eq!(
        recompute_aggregate(config, too_few_indices, too_few_shares),
        Err(ThresholdError::InsufficientShares {
            got: config.t - 1,
            needed: config.t,
        })
    );
}

#[test]
fn substituted_share_breaks_verification() {
    let config = CommitteeConfig::normal();
    let fixture = setup(config);
    let message = b"PH-S1-C01: tampered share";
    let signatures = sign_all(&fixture, message);
    let indices = subset(config, 0);

    let mut shares: Vec<[u8; 96]> = indices
        .iter()
        .map(|i| signatures[*i as usize - 1])
        .collect();
    shares[2][95] ^= 0x01;

    match recompute_aggregate(config, &indices, &shares) {
        Ok(aggregate) => assert!(
            !verify_threshold_aggregate(message, &aggregate, &fixture.master_public_key)
                .expect("verify"),
            "подменённая доля не должна давать валидный агрегат"
        ),
        // Подмена может испортить сжатую точку G2 — тогда reject уже на разборе.
        Err(ThresholdError::InvalidSignature { .. }) => {}
        Err(other) => panic!("unexpected typed error: {other}"),
    }
}

#[test]
fn aggregate_for_another_message_is_rejected() {
    let config = CommitteeConfig::normal();
    let fixture = setup(config);
    let signatures = sign_all(&fixture, b"PH-S1-C01: original");
    let indices = subset(config, 0);
    let shares: Vec<[u8; 96]> = indices
        .iter()
        .map(|i| signatures[*i as usize - 1])
        .collect();
    let aggregate = recompute_aggregate(config, &indices, &shares).expect("aggregate");

    assert!(!verify_threshold_aggregate(
        b"PH-S1-C01: other",
        &aggregate,
        &fixture.master_public_key
    )
    .expect("verify"));
}

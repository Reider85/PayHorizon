use core::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use ph_crypto::accumulator::{
    attestation_share, compute_root, prove_non_membership, root_share, AccumulatorCommittee,
    AccumulatorState, NonceRecord,
};
use ph_crypto::threshold::CommitteeConfig;
use ph_crypto::BlsKeyPair;

fn committee(n: usize) -> (AccumulatorCommittee, Vec<BlsKeyPair>) {
    let keys: Vec<BlsKeyPair> = (0..n)
        .map(|index| {
            let mut seed = [0u8; 32];
            seed[0] = 0xC4;
            seed[1] = index as u8;
            BlsKeyPair::from_seed(&seed).expect("keygen")
        })
        .collect();
    let pks = keys.iter().map(|key| *key.public_bytes()).collect();
    (
        AccumulatorCommittee::new(CommitteeConfig::new(n), pks).expect("committee"),
        keys,
    )
}

fn fixture(
    n: usize,
    record_count: usize,
) -> (
    AccumulatorCommittee,
    [u8; 96],
    ph_crypto::NonMembershipProof,
) {
    let (verifier, keys) = committee(n);
    let config = *verifier.config();
    let signers: Vec<u16> = (0..config.t as u16).collect();

    let mut state = AccumulatorState::new();
    for index in 0..record_count as u64 {
        state.add(NonceRecord::new([0x5A; 32], index)).expect("add");
    }

    let root_shares: Vec<[u8; 96]> = signers
        .iter()
        .map(|&index| root_share(&keys[usize::from(index)], &state).expect("root share"))
        .collect();
    let root = compute_root(&config, &signers, &root_shares).expect("root");

    let target = NonceRecord::new([0xA7; 32], 999);
    let attestation_shares: Vec<[u8; 96]> = signers
        .iter()
        .map(|&index| {
            attestation_share(&keys[usize::from(index)], &root, &target).expect("attestation")
        })
        .collect();
    let proof = prove_non_membership(
        &state,
        target,
        &config,
        &signers,
        &root_shares,
        &attestation_shares,
    )
    .expect("proof");
    (verifier, root, proof)
}

fn verification(c: &mut Criterion) {
    let mut group = c.benchmark_group("ph_crypto C04 verification");
    for n in [16, 64] {
        let (verifier, root, proof) = fixture(n, 256);
        group.bench_function(format!("verify_non_membership_n{n}"), |b| {
            b.iter(|| {
                verifier
                    .verify_non_membership(black_box(&root), black_box(&proof))
                    .expect("verify")
            });
        });
    }
    group.finish();

    let mut records = c.benchmark_group("ph_crypto C04 O(1) in record count");
    for record_count in [16, 256, 4096] {
        let (verifier, root, proof) = fixture(16, record_count);
        records.bench_function(
            format!("verify_non_membership_records_{record_count}"),
            |b| {
                b.iter(|| {
                    verifier
                        .verify_non_membership(black_box(&root), black_box(&proof))
                        .expect("verify")
                });
            },
        );
    }
    records.finish();
}

criterion_group!(benches, verification);
criterion_main!(benches);

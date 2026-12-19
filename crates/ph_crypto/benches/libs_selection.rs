use core::hint::black_box;
use core::num::NonZeroU32;

use criterion::{criterion_group, criterion_main, Criterion};
use drand::{Beacon, ChainInfo, Scheme};
use ph_crypto::bls::threshold;
use ph_crypto::threshold::{
    combine_all_shares, generate_contribution, master_public_key, recompute_aggregate,
    verify_threshold_aggregate, CommitteeConfig,
};
use ph_crypto::vrf::verify as verify_ecvrf;
use ph_crypto::{
    AggregateSignature, BlsKeyPair, DrandVerifier, EcvrfKeyPair, BEACON_ROUND_SECONDS,
};
use sha2::Digest;

const COMMITTEE: usize = 64;
const MESSAGE: &[u8] = b"PH-S0-S05: benchmark message";

fn bls_fixture() -> (AggregateSignature, Vec<[u8; 48]>) {
    let keys: Vec<BlsKeyPair> = (0..COMMITTEE)
        .map(|i| {
            let mut seed = [0u8; 32];
            seed[0] = (i + 1) as u8;
            BlsKeyPair::from_seed(&seed).expect("keygen")
        })
        .collect();
    let needed = threshold(COMMITTEE);
    let shares: Vec<[u8; 96]> = keys[..needed]
        .iter()
        .map(|key| key.sign(MESSAGE).expect("sign"))
        .collect();
    let aggregate = AggregateSignature::from_shares(&shares).expect("aggregate");
    let signers = keys[..needed]
        .iter()
        .map(|key| *key.public_bytes())
        .collect();
    (aggregate, signers)
}

/// Пороговая BLS n=64/t=43: агрегат из 43 долей и мастер-ключ комитета.
fn threshold_fixture() -> ([u8; 96], [u8; 48]) {
    let config = CommitteeConfig::financial();
    let contributions: Vec<_> = (1..=config.n)
        .map(|sender| {
            let mut seed = [0u8; 32];
            seed[0] = sender as u8;
            seed[1] = (sender >> 8) as u8;
            generate_contribution(config, sender as u32, &seed).expect("contribution")
        })
        .collect();
    let shares = combine_all_shares(config, &contributions).expect("shares");
    let master = master_public_key(config, &contributions).expect("master key");
    let indices: Vec<u32> = (1..=config.t as u32).collect();
    let share_bytes: Vec<[u8; 96]> = shares[..config.t]
        .iter()
        .map(|share| share.sign(MESSAGE).expect("sign"))
        .collect();
    let aggregate = recompute_aggregate(config, &indices, &share_bytes).expect("aggregate");
    (aggregate, master)
}

fn beacon_fixture() -> (DrandVerifier, Beacon) {
    let mut seed = [0u8; 32];
    seed[0] = 0x42;
    let key = BlsKeyPair::from_seed(&seed).expect("keygen");
    let genesis_seed = [0xA5; 32];
    let chain = ChainInfo::new(
        key.public_bytes().to_vec(),
        NonZeroU32::new(BEACON_ROUND_SECONDS as u32).expect("period"),
        1_595_431_050,
        genesis_seed.to_vec(),
        Scheme::PedersenBlsChained,
        "benchmark-chain",
    );
    let verifier = DrandVerifier::from_chain_info(&chain).expect("verifier");

    let mut hasher = sha2::Sha256::new();
    hasher.update(genesis_seed);
    hasher.update(1u64.to_be_bytes());
    let first_signature = key.sign(&hasher.finalize()).expect("sign");

    let mut hasher = sha2::Sha256::new();
    hasher.update(first_signature);
    hasher.update(2u64.to_be_bytes());
    let second_signature = key.sign(&hasher.finalize()).expect("sign");
    let beacon = Beacon {
        round: 2,
        signature: second_signature.to_vec(),
        previous_signature: Some(first_signature.to_vec()),
    };
    (verifier, beacon)
}

fn benchmarks(c: &mut Criterion) {
    let (aggregate, signers) = bls_fixture();
    let mut group = c.benchmark_group("ph_crypto S0-S05");
    group.bench_function("bls_aggregate_verify_n64_t43", |b| {
        b.iter(|| {
            aggregate
                .verify(black_box(MESSAGE), black_box(&signers))
                .expect("verify");
        });
    });

    let mut seed = [0u8; 32];
    seed[0] = 7;
    let ecvrf_key = EcvrfKeyPair::from_seed(&seed).expect("keygen");
    let verifier = ecvrf_key.public_verifier().expect("public key");
    let alpha = b"PH-S0-S05: ECVRF witness selection";
    let proof = ecvrf_key.prove(alpha).expect("prove");
    group.bench_function("ecvrf_proof_verify_80_bytes", |b| {
        b.iter(|| {
            verify_ecvrf(black_box(&verifier), black_box(alpha), black_box(&proof))
                .expect("verify");
        });
    });

    let (threshold_aggregate, master_key) = threshold_fixture();
    group.bench_function("threshold_aggregate_verify_n64_t43", |b| {
        b.iter(|| {
            verify_threshold_aggregate(
                black_box(MESSAGE),
                black_box(&threshold_aggregate),
                black_box(&master_key),
            )
            .expect("verify");
        });
    });

    let (beacon_verifier, beacon) = beacon_fixture();
    group.bench_function("drand_round_verify_local", |b| {
        b.iter(|| {
            beacon_verifier
                .verify_round(black_box(2), black_box(&beacon))
                .expect("verify");
        });
    });

    group.finish();
}

criterion_group!(benches, benchmarks);
criterion_main!(benches);

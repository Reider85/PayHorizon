use core::hint::black_box;

use criterion::{criterion_group, criterion_main, Criterion};
use ph_crypto::vrf::{verify, vrf_input, EcvrfKeyPair};

const ROUND: u64 = 1_234_567;

fn key() -> EcvrfKeyPair {
    let mut seed = [0u8; 32];
    seed[0] = 0xC2;
    EcvrfKeyPair::from_seed(&seed).expect("keygen")
}

fn generation(c: &mut Criterion) {
    let key = key();
    let alpha = vrf_input(&[0xA7; 32], ROUND);
    let mut group = c.benchmark_group("ph_crypto C02 generation");
    group.bench_function("ecvrf_proof_generation_edwards25519_sha512_tai", |b| {
        b.iter(|| key.prove(black_box(&alpha)).expect("prove"));
    });
    group.finish();
}

fn verification(c: &mut Criterion) {
    let key = key();
    let verifier = key.public_verifier().expect("verifier");
    let alpha = vrf_input(&[0xA7; 32], ROUND);
    let proof = key.prove(&alpha).expect("prove");
    assert_eq!(proof.len(), 80);

    let mut group = c.benchmark_group("ph_crypto C02 verification");
    group.bench_function("ecvrf_verification_80_bytes", |b| {
        b.iter(|| {
            verify(black_box(&verifier), black_box(&alpha), black_box(&proof)).expect("verify")
        });
    });
    group.finish();
}

criterion_group!(benches, generation, verification);
criterion_main!(benches);

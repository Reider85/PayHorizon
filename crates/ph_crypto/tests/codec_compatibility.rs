//! Побайтовая совместимость двух BLS12-381-реализаций (`blst` ↔ `bls12_381`).
//!
//! ADR-PH-0010-amendment, п.5: `blst` — единственный источник канонических
//! wire-байт; `bls12_381` используется только во внутренней арифметике.
//! Если кодировки расходятся, тест падает и схема не может быть принята.

use bls12_381::{G1Affine, G2Affine, Scalar};
use blst::min_pk::{PublicKey, SecretKey, Signature};
use ph_crypto::bls::{BLS_DST, BLS_PUBLIC_KEY_BYTES};

#[test]
fn scalar_big_endian_is_shared_convention() {
    let scalar = Scalar::from(42u64);
    let little_endian = scalar.to_bytes();
    let mut big_endian = [0u8; 32];
    big_endian
        .iter_mut()
        .zip(little_endian.iter().rev())
        .for_each(|(dst, src)| *dst = *src);

    // blst читает скаляр в big-endian; тот же скаляр должен давать ту же точку G1.
    let secret = SecretKey::from_bytes(&big_endian).expect("blst secret");
    let from_blst = secret.sk_to_pk().to_bytes();
    let from_bls: [u8; BLS_PUBLIC_KEY_BYTES] =
        G1Affine::from(bls12_381::G1Projective::generator() * Scalar::from(42u64)).to_compressed();
    assert_eq!(from_blst, from_bls);
}

#[test]
fn g1_compressed_points_are_identical() {
    let secret = SecretKey::from_bytes(&{
        let mut be = [0u8; 32];
        be[31] = 7;
        be
    })
    .expect("blst secret");
    let from_blst = secret.sk_to_pk().to_bytes();

    // blst sk_to_pk(g^7) против bls12_381 g^7.
    let point: G1Affine = (bls12_381::G1Projective::generator() * Scalar::from(7u64)).into();
    assert_eq!(from_blst, point.to_compressed());
    assert!(PublicKey::from_bytes(&from_blst).is_ok());
}

#[test]
fn g2_compressed_signatures_are_identical() {
    let message = b"PH-S1-C01 codec compatibility";
    let mut be = [0u8; 32];
    be[31] = 11;
    let secret = SecretKey::from_bytes(&be).expect("blst secret");
    let from_blst = secret.sign(message, BLS_DST, &[]).to_bytes();

    // Та же подпись как точка G2, закодированная bls12_381.
    let point = G2Affine::from_compressed(&from_blst);
    assert!(
        bool::from(point.is_some()),
        "blst G2 must decode in bls12_381"
    );
    let roundtrip = point.unwrap().to_compressed();
    assert_eq!(from_blst, roundtrip);
    assert!(Signature::from_bytes(&roundtrip).is_ok());
}

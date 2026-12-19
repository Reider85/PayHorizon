//! Тестовые векторы ECVRF (PH-S1-C02) — структурные, без живых ключей.
//!
//! Источник: `tests/vectors/ecvrf-edwards25519-sha512-tai.json`. Официальные
//! векторы RFC 9381 для выбранного сюита library не поставляет, поэтому
//! зафиксированы собственные детерминированные векторы с явной пометкой.

use std::fs;
use std::path::PathBuf;

use ph_crypto::vrf::{
    verify_round, vrf_input, EcvrfKeyPair, ECVRF_OUTPUT_BYTES, ECVRF_PROOF_BYTES, PHV1_DOMAIN_TAG,
    VRF_INPUT_BYTES,
};
use serde_json::Value;

fn unhex(text: &str) -> Vec<u8> {
    assert_eq!(text.len() % 2, 0, "hex string must be even");
    text.as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).expect("ascii hex"), 16))
        .collect::<Result<Vec<_>, _>>()
        .expect("valid hex")
}

#[test]
fn structural_vectors_are_reproducible_and_verify() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/vectors/ecvrf-edwards25519-sha512-tai.json");
    let raw = fs::read_to_string(&path).expect("vectors file");
    let doc: Value = serde_json::from_str(&raw).expect("valid vectors JSON");

    assert_eq!(doc["suite"], "ECVRF-EDWARDS25519-SHA512-TAI");
    assert_eq!(doc["library"], "vrf-rfc9381 0.0.7");
    assert_eq!(doc["domain"], "PHV1");
    assert!(doc["provenance"]
        .as_str()
        .expect("provenance")
        .contains("без живых ключей"));

    let vectors = doc["vectors"].as_array().expect("vectors array");
    assert!(!vectors.is_empty());

    for vector in vectors {
        let name = vector["name"].as_str().expect("name");
        let seed_bytes = unhex(vector["seed"].as_str().expect("seed"));
        let tx_id_bytes = unhex(vector["tx_id"].as_str().expect("tx_id"));
        let round = vector["beacon_round"].as_u64().expect("round");
        let alpha = unhex(vector["alpha"].as_str().expect("alpha"));
        let proof = unhex(vector["proof"].as_str().expect("proof"));
        let output = unhex(vector["output"].as_str().expect("output"));

        let mut seed = [0u8; 32];
        seed.copy_from_slice(&seed_bytes);
        let mut tx_id = [0u8; 32];
        tx_id.copy_from_slice(&tx_id_bytes);

        assert_eq!(alpha, vrf_input(&tx_id, round).to_vec(), "{name}: alpha");
        assert_eq!(&alpha[..4], PHV1_DOMAIN_TAG, "{name}: domain");
        assert_eq!(alpha.len(), VRF_INPUT_BYTES, "{name}: input length");
        assert_eq!(proof.len(), ECVRF_PROOF_BYTES, "{name}: proof length");
        assert_eq!(output.len(), ECVRF_OUTPUT_BYTES, "{name}: output length");

        let key = EcvrfKeyPair::from_seed(&seed).expect("keygen");
        let verifier = key.public_verifier().expect("verifier");
        assert_eq!(
            key.prove_for_round(&tx_id, round).expect("prove"),
            proof,
            "{name}: deterministic proof"
        );
        let mut expected = [0u8; ECVRF_OUTPUT_BYTES];
        expected.copy_from_slice(&output);
        assert_eq!(
            verify_round(&verifier, &tx_id, round, &proof).expect("verify"),
            expected,
            "{name}: output hash"
        );
    }
}

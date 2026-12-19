//! Кросс-проверка подписного контура с замороженными векторами wire-формата v1.
//!
//! Источник: `docs/SPEC/vectors/wire-format-v1.json` (FROZEN 1.0). Все ключи —
//! dummy-байты, живых ключей нет: проверяется разбор `alg_id`, поле подписи и
//! типизированный reject, а не криптографическая подлинность вектора.

use std::fs;
use std::path::PathBuf;

use ph_chain::{AlgId as WireAlgId, Transaction, WitnessConfirmation};
use ph_crypto::sign::{alg_id_from_wire_bytes, verify_transaction_bytes, AlgId, SignError};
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
fn wire_vectors_cross_check_alg_id_and_signature_field() {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/SPEC/vectors/wire-format-v1.json");
    let raw = fs::read_to_string(&path).expect("vectors file");
    let doc: Value = serde_json::from_str(&raw).expect("valid vectors JSON");

    assert_eq!(doc["format"], "PH wire-format-v1");
    assert_eq!(doc["format_version"], 1);
    assert!(doc["note"].as_str().expect("note").contains("no live keys"));

    let vectors = doc["vectors"].as_array().expect("vectors array");
    let mut tx_checked = 0;
    let mut witness_checked = 0;

    for vector in vectors {
        match vector["kind"].as_str().expect("kind") {
            "tx" => {
                let bytes = unhex(vector["wire_hex"].as_str().expect("wire_hex"));
                assert_eq!(alg_id_from_wire_bytes(&bytes).unwrap(), AlgId::Ed25519);
                let tx = Transaction::decode(&bytes).expect("decode vector tx");
                assert_eq!(tx.alg_id, WireAlgId::Ed25519);
                assert_eq!(tx.sender.len(), 32);
                assert_eq!(tx.signature.len(), 64);
                assert_eq!(
                    unhex(vector["tx_id_hex"].as_str().expect("tx_id_hex")),
                    tx.tx_id().expect("tx_id").to_vec()
                );

                let verdict = verify_transaction_bytes(&bytes);
                assert!(
                    matches!(
                        verdict,
                        Err(SignError::InvalidSignature) | Err(SignError::InvalidPublicKey)
                    ),
                    "dummy signature must be a typed reject, got {verdict:?}"
                );
                tx_checked += 1;
            }
            "witness" => {
                let bytes = unhex(vector["wire_hex"].as_str().expect("wire_hex"));
                let witness = WitnessConfirmation::decode(&bytes).expect("decode vector witness");
                assert_eq!(witness.vrf_proof.len(), 80);
                assert_eq!(witness.bls_aggregate.len(), 96);
                assert_eq!(
                    unhex(vector["tx_id_hex"].as_str().expect("tx_id_hex")),
                    witness.tx_id.to_vec()
                );
                witness_checked += 1;
            }
            "replay" | "double_spend" => {
                let a = unhex(vector["tx_a_hex"].as_str().expect("tx_a_hex"));
                let b = unhex(vector["tx_b_hex"].as_str().expect("tx_b_hex"));
                assert_eq!(alg_id_from_wire_bytes(&a).unwrap(), AlgId::Ed25519);
                assert_eq!(alg_id_from_wire_bytes(&b).unwrap(), AlgId::Ed25519);
                let tx_a = Transaction::decode(&a).expect("decode tx_a");
                let tx_b = Transaction::decode(&b).expect("decode tx_b");
                assert_eq!(tx_a.sender, tx_b.sender);
                assert_eq!(tx_a.nonce, tx_b.nonce);

                let mut tampered = a.clone();
                tampered[7] = 0x01;
                assert!(matches!(
                    verify_transaction_bytes(&tampered),
                    Err(SignError::UnimplementedAlgId(_))
                ));
            }
            other => panic!("unknown vector kind: {other}"),
        }
    }

    assert_eq!(tx_checked, 1);
    assert_eq!(witness_checked, 1);
}

//! Интеграционные тесты на зафиксированные векторы PH-S0-S04.

use std::fs;
use std::path::Path;

use ph_chain::{NonceCheck, NonceLedger, Transaction, WitnessConfirmation};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct VectorFile {
    format: String,
    format_version: u16,
    note: String,
    vectors: Vec<Vector>,
}

#[derive(Debug, Deserialize)]
struct Vector {
    name: String,
    kind: String,
    #[serde(default)]
    wire_hex: Option<String>,
    #[serde(default)]
    tx_id_hex: Option<String>,
    #[serde(default)]
    tx_a_hex: Option<String>,
    #[serde(default)]
    tx_b_hex: Option<String>,
    #[serde(default)]
    expect: Option<String>,
}

fn load_vectors() -> VectorFile {
    let path =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/SPEC/vectors/wire-format-v1.json");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
    serde_json::from_str(&text).expect("векторы должны быть валидным JSON")
}

#[test]
fn golden_transaction_and_witness_bytes() {
    let file = load_vectors();
    assert_eq!(file.format, "PH wire-format-v1");
    assert_eq!(file.format_version, 1);
    assert!(file.note.contains("no live keys"));

    for vector in file.vectors.iter().filter(|v| v.kind == "tx") {
        let wire = hex::decode(vector.wire_hex.as_ref().unwrap()).unwrap();
        let tx = Transaction::decode(&wire).unwrap();
        assert_eq!(tx.encode().unwrap(), wire, "{}: encode/decode", vector.name);
        assert_eq!(
            hex::encode(tx.tx_id().unwrap()),
            vector.tx_id_hex.as_ref().unwrap().as_str(),
            "{}: tx_id",
            vector.name
        );
    }

    for vector in file.vectors.iter().filter(|v| v.kind == "witness") {
        let wire = hex::decode(vector.wire_hex.as_ref().unwrap()).unwrap();
        let witness = WitnessConfirmation::decode(&wire).unwrap();
        assert_eq!(witness.encode().unwrap(), wire, "{}", vector.name);
        assert_eq!(
            hex::encode(witness.tx_id),
            vector.tx_id_hex.as_ref().unwrap().as_str(),
            "{}: ссылка на tx_id",
            vector.name
        );
        assert_eq!(witness.vrf_proof.len(), 80);
        assert_eq!(witness.bls_aggregate.len(), 96);
        assert_eq!(witness.bls_message().len(), 4 + 32 + 1 + 8);
    }
}

#[test]
fn replay_and_double_spend_vectors() {
    let file = load_vectors();
    for vector in file
        .vectors
        .iter()
        .filter(|v| v.kind == "replay" || v.kind == "double_spend")
    {
        let a = hex::decode(vector.tx_a_hex.as_ref().unwrap()).unwrap();
        let b = hex::decode(vector.tx_b_hex.as_ref().unwrap()).unwrap();
        let tx_a = Transaction::decode(&a).unwrap();
        let tx_b = Transaction::decode(&b).unwrap();
        assert_eq!(tx_a.sender, tx_b.sender);
        assert_eq!(tx_a.nonce, tx_b.nonce);

        let mut ledger = NonceLedger::new();
        assert_eq!(
            ledger.check_and_insert(&tx_a).unwrap(),
            NonceCheck::Accepted
        );
        let expected = match vector.expect.as_deref() {
            Some("replay") => NonceCheck::Replay,
            Some("double_spend") => NonceCheck::DoubleSpend,
            other => panic!("неизвестное ожидание: {other:?}"),
        };
        assert_eq!(
            ledger.check_and_insert(&tx_b).unwrap(),
            expected,
            "{}",
            vector.name
        );
    }
}

#[test]
fn witness_overhead_within_slo() {
    let file = load_vectors();
    let tx_vector = file.vectors.iter().find(|v| v.kind == "tx").unwrap();
    let tx =
        Transaction::decode(&hex::decode(tx_vector.wire_hex.as_ref().unwrap()).unwrap()).unwrap();

    let overhead = tx.signature.len()
        + 2 // sig_len
        + 80 // VRF-proof
        + 96 // BLS-aggregate
        + 8 // beacon_round
        + 1 // beacon_source
        + 1 // committee_class
        + 32; // tx_id-ссылка в WIT
    assert_eq!(overhead, 284);
    assert!(overhead <= 300, "SLO ARCHITECT §7 нарушен: {overhead}");
}

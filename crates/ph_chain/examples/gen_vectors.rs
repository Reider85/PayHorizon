//! Генератор тестовых векторов PH-S0-S04 (данные детерминированы, живых ключей нет).

use ph_chain::{CommitteeClass, Extension, NonceLedger, Transaction, WitnessConfirmation};
use serde_json::json;

fn dummy_tx(payload: &[u8], signature_byte: u8) -> Transaction {
    Transaction {
        committee_class: CommitteeClass::Normal,
        alg_id: ph_chain::AlgId::Ed25519,
        nonce: 42,
        fee: 7,
        sender: [0xAA; 32],
        recipient: [0xBB; 32],
        payload: payload.to_vec(),
        signature: vec![signature_byte; 64],
        extensions: vec![Extension {
            tag: 0x0100,
            value: b"app-ext".to_vec(),
        }],
    }
}

fn main() {
    let tx = dummy_tx(b"PH-VECTOR-NORMAL", 0x11);
    let tx_wire = tx.encode().expect("tx encode");
    let tx_id = tx.tx_id().expect("tx id");

    let witness = WitnessConfirmation {
        committee_class: CommitteeClass::Normal,
        beacon_source: ph_chain::BeaconSource::Drand,
        beacon_round: 1_700_000_000,
        tx_id,
        vrf_proof: [0x22; 80],
        bls_aggregate: [0x33; 96],
        extensions: Vec::new(),
    };
    let witness_wire = witness.encode().expect("witness encode");

    let replay = dummy_tx(b"PH-VECTOR-NORMAL", 0x11);
    let double_spend = dummy_tx(b"PH-VECTOR-DOUBLE-SPEND", 0x44);

    let mut ledger = NonceLedger::new();
    assert_eq!(
        ledger.check_and_insert(&tx).unwrap(),
        ph_chain::NonceCheck::Accepted
    );
    assert_eq!(
        ledger.check_and_insert(&replay).unwrap(),
        ph_chain::NonceCheck::Replay
    );
    assert_eq!(
        ledger.check_and_insert(&double_spend).unwrap(),
        ph_chain::NonceCheck::DoubleSpend
    );

    let vectors = json!({
        "format": "PH wire-format-v1",
        "format_version": 1,
        "note": "Dummy keys only; no live keys. *_hex = канонические байты.",
        "vectors": [
            {
                "name": "valid_tx_normal",
                "kind": "tx",
                "wire_hex": hex::encode(&tx_wire),
                "tx_id_hex": hex::encode(tx_id),
            },
            {
                "name": "valid_witness",
                "kind": "witness",
                "wire_hex": hex::encode(&witness_wire),
                "tx_id_hex": hex::encode(tx_id),
            },
            {
                "name": "replay_same_nonce",
                "kind": "replay",
                "tx_a_hex": hex::encode(&tx_wire),
                "tx_b_hex": hex::encode(replay.encode().unwrap()),
                "expect": "replay",
            },
            {
                "name": "double_spend_same_nonce",
                "kind": "double_spend",
                "tx_a_hex": hex::encode(&tx_wire),
                "tx_b_hex": hex::encode(double_spend.encode().unwrap()),
                "expect": "double_spend",
            }
        ]
    });

    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../docs/SPEC/vectors/wire-format-v1.json");
    let json = format!("{}\n", serde_json::to_string_pretty(&vectors).unwrap());
    std::fs::write(&path, json).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    println!("written: {}", path.display());
}

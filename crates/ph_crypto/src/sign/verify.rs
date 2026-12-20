//! Верификация подписи транзакции surface Stage 1 (PH-S1-C03 п.3).
//!
//! Разбор и каноническая сериализация переиспользуются из `ph_chain`: здесь нет
//! собственного кодировщика. Неизвестный или нереализованный `alg_id` всегда
//! даёт типизированный reject — никогда «пропуск».

use ph_chain::wire::{FORMAT_VERSION, TX_DOMAIN};
use ph_chain::{Transaction, WireError};

use super::{
    AlgId, Ed25519KeyPair, Ed25519Scheme, SignError, SignatureScheme, ED25519_PUBLIC_KEY_BYTES,
};

/// Читает `alg_id` из байтов TX по смещению 7 (wire-format-v1 §3.5), проверяя
/// домен и версию через константы эталонного кодировщика.
pub fn alg_id_from_wire_bytes(bytes: &[u8]) -> Result<AlgId, SignError> {
    if bytes.len() < 8 {
        return Err(SignError::Wire(WireError::Truncated));
    }
    if bytes[..4] != TX_DOMAIN {
        return Err(SignError::Wire(WireError::UnexpectedDomain));
    }
    let version = u16::from_be_bytes([bytes[4], bytes[5]]);
    if version != FORMAT_VERSION {
        return Err(SignError::Wire(WireError::UnsupportedVersion(version)));
    }
    AlgId::try_from(bytes[7]).map_err(SignError::Wire)
}

/// Подписывает `tx_id` транзакции ключом отправителя (wire-format-v1 §3.6).
pub fn sign_transaction(
    tx: &mut Transaction,
    seed: &[u8; ED25519_PUBLIC_KEY_BYTES],
) -> Result<(), SignError> {
    let alg = AlgId::from(tx.alg_id);
    if alg != AlgId::Ed25519 {
        return Err(SignError::UnimplementedAlgId(alg));
    }
    let message = tx.signing_message()?;
    tx.signature = Ed25519KeyPair::from_seed(seed).sign(&message).to_vec();
    Ok(())
}

/// Верификация уже декодированной транзакции.
pub fn verify_transaction(tx: &Transaction) -> Result<(), SignError> {
    match AlgId::from(tx.alg_id) {
        AlgId::Ed25519 => {
            let message = tx.signing_message()?;
            Ed25519Scheme::verify(&tx.sender, &message, &tx.signature)
        }
        other => Err(SignError::UnimplementedAlgId(other)),
    }
}

/// Верификация канонических байт TX: сначала слот, затем полный разбор `ph_chain`.
pub fn verify_transaction_bytes(bytes: &[u8]) -> Result<(), SignError> {
    match alg_id_from_wire_bytes(bytes)? {
        AlgId::Ed25519 => verify_transaction(&Transaction::decode(bytes)?),
        other => Err(SignError::UnimplementedAlgId(other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ph_chain::{AlgId as WireAlgId, CommitteeClass, Extension};

    fn sample_tx(seed: u8) -> Transaction {
        let mut signature_seed = [0u8; ED25519_PUBLIC_KEY_BYTES];
        signature_seed[0] = seed;
        let key_pair = Ed25519KeyPair::from_seed(&signature_seed);
        let mut tx = Transaction {
            committee_class: CommitteeClass::Normal,
            alg_id: WireAlgId::Ed25519,
            nonce: 42,
            fee: 0,
            sender: key_pair.public_bytes(),
            recipient: [0xBB; 32],
            payload: b"PH-VECTOR".to_vec(),
            signature: vec![0u8; 64],
            extensions: Vec::<Extension>::new(),
        };
        sign_transaction(&mut tx, &signature_seed).expect("sign");
        tx
    }

    #[test]
    fn transaction_round_trip_verifies() {
        let tx = sample_tx(11);
        let bytes = tx.encode().expect("encode");
        assert_eq!(alg_id_from_wire_bytes(&bytes).unwrap(), AlgId::Ed25519);
        assert!(verify_transaction(&tx).is_ok());
        assert!(verify_transaction_bytes(&bytes).is_ok());
    }

    #[test]
    fn tampered_signature_is_rejected() {
        let mut tx = sample_tx(11);
        tx.signature[0] ^= 0x01;
        assert!(verify_transaction(&tx).is_err());
        assert!(verify_transaction_bytes(&tx.encode().expect("encode")).is_err());
    }

    #[test]
    fn reserved_and_unknown_alg_ids_are_typed_rejects() {
        let tx = sample_tx(11);
        let mut bytes = tx.encode().expect("encode");
        for alg in [0x01u8, 0x02, 0x7F, 0x80, 0xFF] {
            bytes[7] = alg;
            assert!(
                matches!(
                    verify_transaction_bytes(&bytes),
                    Err(SignError::UnimplementedAlgId(_))
                ),
                "alg 0x{alg:02X}"
            );
        }
        assert!(matches!(
            alg_id_from_wire_bytes(&[]),
            Err(SignError::Wire(_))
        ));
        bytes[0] = 0;
        assert_eq!(
            alg_id_from_wire_bytes(&bytes),
            Err(SignError::Wire(WireError::UnexpectedDomain))
        );
    }
}

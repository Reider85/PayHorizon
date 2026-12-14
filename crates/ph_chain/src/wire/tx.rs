//! Transaction v1 (`PHX1`) — каноническая сериализация по docs/SPEC/wire-format-v1.md §3.

use sha2::{Digest, Sha256};

use super::canonical::{validate_extensions, Reader, Writer};
use super::{Extension, WireError};

pub const TX_DOMAIN: [u8; 4] = *b"PHX1";
pub const FORMAT_VERSION: u16 = 1;
pub const MAX_PAYLOAD: u32 = 65535;

/// Класс комитета: задаёт n/t (ARCHITECT §3 L3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CommitteeClass {
    Normal = 0x00,
    Financial = 0x01,
    Escrow = 0x02,
    DnaUpdate = 0x03,
}

impl CommitteeClass {
    pub fn n(self) -> u16 {
        match self {
            Self::Normal => 16,
            Self::Financial | Self::Escrow | Self::DnaUpdate => 64,
        }
    }

    pub fn t(self) -> u16 {
        match self {
            Self::Normal => 11,
            Self::Financial | Self::Escrow | Self::DnaUpdate => 43,
        }
    }
}

impl TryFrom<u8> for CommitteeClass {
    type Error = WireError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Self::Normal),
            0x01 => Ok(Self::Financial),
            0x02 => Ok(Self::Escrow),
            0x03 => Ok(Self::DnaUpdate),
            other => Err(WireError::InvalidCommitteeClass(other)),
        }
    }
}

/// Слот алгоритма подписи (`alg_id`) — ADR-PH-0002, ТРИЗ 40.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum AlgId {
    Ed25519 = 0x00,
}

impl TryFrom<u8> for AlgId {
    type Error = WireError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Self::Ed25519),
            other => Err(WireError::InvalidAlgId(other)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Transaction {
    pub committee_class: CommitteeClass,
    pub alg_id: AlgId,
    pub nonce: u64,
    pub fee: u64,
    pub sender: [u8; 32],
    pub recipient: [u8; 32],
    pub payload: Vec<u8>,
    pub signature: Vec<u8>,
    pub extensions: Vec<Extension>,
}

impl Transaction {
    fn validate(&self) -> Result<(), WireError> {
        if self.payload.len() > MAX_PAYLOAD as usize {
            return Err(WireError::PayloadTooLarge(self.payload.len() as u32));
        }
        self.validate_signature_len()?;
        validate_extensions(&self.extensions)
    }

    fn validate_signature_len(&self) -> Result<(), WireError> {
        let expected = match self.alg_id {
            AlgId::Ed25519 => 64,
        };
        if self.signature.len() == expected {
            Ok(())
        } else {
            Err(WireError::InvalidSignatureLen(
                self.alg_id as u8,
                self.signature.len(),
            ))
        }
    }

    fn write_common(&self, w: &mut Writer, with_signature: bool) -> Result<(), WireError> {
        w.put_bytes(&TX_DOMAIN);
        w.put_u16(FORMAT_VERSION);
        w.put_u8(self.committee_class as u8);
        w.put_u8(self.alg_id as u8);
        w.put_u8(0); // flags: зарезервировано, MUST = 0 в v1
        w.put_u8(0); // reserved: MUST = 0 в v1
        w.put_u64(self.nonce);
        w.put_u64(self.fee);
        w.put_bytes(&self.sender);
        w.put_bytes(&self.recipient);
        w.put_u32(u32::try_from(self.payload.len()).map_err(|_| WireError::PayloadTooLarge(0))?);
        w.put_bytes(&self.payload);
        if with_signature {
            w.put_len_prefixed_u16(&self.signature)?;
        }
        w.put_extensions(&self.extensions)
    }

    /// Байты без подписи (`sig_len`/`signature` исключены) — преамбула `tx_id`.
    pub fn unsigned_bytes(&self) -> Result<Vec<u8>, WireError> {
        self.validate_signature_len()?;
        validate_extensions(&self.extensions)?;
        let mut w = Writer::new();
        self.write_common(&mut w, false)?;
        Ok(w.finish())
    }

    /// Полная каноническая кодировка для DHT/source chain.
    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        let mut w = Writer::new();
        self.write_common(&mut w, true)?;
        Ok(w.finish())
    }

    /// `SHA-256(unsigned_canonical_bytes)` (§3.6).
    pub fn tx_id(&self) -> Result<[u8; 32], WireError> {
        let bytes = self.unsigned_bytes()?;
        let digest = Sha256::digest(bytes);
        let mut out = [0u8; 32];
        out.copy_from_slice(&digest);
        Ok(out)
    }

    /// Сообщение, подписываемое отправителем (§3.6).
    pub fn signing_message(&self) -> Result<[u8; 32], WireError> {
        self.tx_id()
    }

    pub fn decode(buf: &[u8]) -> Result<Self, WireError> {
        let mut r = Reader::new(buf);
        if r.get_array::<4>()? != TX_DOMAIN {
            return Err(WireError::UnexpectedDomain);
        }
        let version = r.get_u16()?;
        if version != FORMAT_VERSION {
            return Err(WireError::UnsupportedVersion(version));
        }
        let committee_class = CommitteeClass::try_from(r.get_u8()?)?;
        let alg_id = AlgId::try_from(r.get_u8()?)?;
        if r.get_u8()? != 0 {
            return Err(WireError::ReservedFieldNonZero("flags"));
        }
        if r.get_u8()? != 0 {
            return Err(WireError::ReservedFieldNonZero("reserved"));
        }
        let nonce = r.get_u64()?;
        let fee = r.get_u64()?;
        let sender = r.get_array::<32>()?;
        let recipient = r.get_array::<32>()?;
        let payload_len = r.get_u32()?;
        if payload_len > MAX_PAYLOAD {
            return Err(WireError::PayloadTooLarge(payload_len));
        }
        let payload = r.take(payload_len as usize)?.to_vec();
        let signature = r.get_len_prefixed_u16()?.to_vec();
        let extensions = r.get_extensions()?;
        r.finish()?;

        let tx = Self {
            committee_class,
            alg_id,
            nonce,
            fee,
            sender,
            recipient,
            payload,
            signature,
            extensions,
        };
        tx.validate()?;
        if tx.encode()? != buf {
            return Err(WireError::NonCanonical);
        }
        Ok(tx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_tx() -> Transaction {
        Transaction {
            committee_class: CommitteeClass::Normal,
            alg_id: AlgId::Ed25519,
            nonce: 1,
            fee: 0,
            sender: [0xAA; 32],
            recipient: [0xBB; 32],
            payload: b"payload".to_vec(),
            signature: vec![0x11; 64],
            extensions: Vec::new(),
        }
    }

    #[test]
    fn round_trip_all_committee_classes() {
        for class in [
            CommitteeClass::Normal,
            CommitteeClass::Financial,
            CommitteeClass::Escrow,
            CommitteeClass::DnaUpdate,
        ] {
            let mut tx = sample_tx();
            tx.committee_class = class;
            let wire = tx.encode().unwrap();
            assert_eq!(Transaction::decode(&wire).unwrap(), tx);
            assert_eq!(wire[6], class as u8);
        }
        assert_eq!(CommitteeClass::Normal.n(), 16);
        assert_eq!(CommitteeClass::Normal.t(), 11);
        assert_eq!(CommitteeClass::Financial.n(), 64);
        assert_eq!(CommitteeClass::Financial.t(), 43);
    }

    #[test]
    fn extensions_must_be_sorted_and_unique() {
        let mut tx = sample_tx();
        tx.extensions = vec![
            Extension {
                tag: 0x0200,
                value: vec![1],
            },
            Extension {
                tag: 0x0100,
                value: vec![2],
            },
        ];
        assert_eq!(tx.encode(), Err(WireError::NonCanonicalExtension));

        tx.extensions = vec![
            Extension {
                tag: 0x0100,
                value: vec![1],
            },
            Extension {
                tag: 0x0100,
                value: vec![2],
            },
        ];
        assert_eq!(tx.encode(), Err(WireError::DuplicateExtensionTag(0x0100)));

        tx.extensions = vec![Extension {
            tag: 0x0100,
            value: vec![1],
        }];
        assert!(tx.encode().is_ok());
    }

    #[test]
    fn decoder_rejects_non_canonical_fields() {
        let wire = sample_tx().encode().unwrap();

        let mut bad = wire.clone();
        bad[0] = b'X';
        assert_eq!(Transaction::decode(&bad), Err(WireError::UnexpectedDomain));

        let mut bad = wire.clone();
        bad[4..6].copy_from_slice(&2u16.to_be_bytes());
        assert_eq!(
            Transaction::decode(&bad),
            Err(WireError::UnsupportedVersion(2))
        );

        let mut bad = wire.clone();
        bad[8] = 0x01;
        assert_eq!(
            Transaction::decode(&bad),
            Err(WireError::ReservedFieldNonZero("flags"))
        );

        let mut bad = wire.clone();
        bad[9] = 0x01;
        assert_eq!(
            Transaction::decode(&bad),
            Err(WireError::ReservedFieldNonZero("reserved"))
        );

        let mut bad = wire.clone();
        bad[6] = 0x04;
        assert_eq!(
            Transaction::decode(&bad),
            Err(WireError::InvalidCommitteeClass(0x04))
        );

        let mut bad = wire.clone();
        bad.push(0);
        assert_eq!(Transaction::decode(&bad), Err(WireError::TrailingBytes));

        assert_eq!(
            Transaction::decode(&wire[..wire.len() - 1]),
            Err(WireError::Truncated)
        );
    }

    #[test]
    fn signature_length_is_fixed_for_ed25519() {
        let mut tx = sample_tx();
        tx.signature = vec![0x11; 63];
        assert_eq!(tx.encode(), Err(WireError::InvalidSignatureLen(0x00, 63)));
        tx.signature = vec![0x11; 64];
        assert!(tx.encode().is_ok());
    }

    #[test]
    fn tx_id_is_independent_of_signature() {
        let mut tx = sample_tx();
        let id = tx.tx_id().unwrap();
        tx.signature = vec![0x22; 64];
        assert_eq!(tx.tx_id().unwrap(), id);
    }
}

//! WitnessConfirmation v1 (`PHW1`) — docs/SPEC/wire-format-v1.md §4.

use super::canonical::{validate_extensions, Reader, Writer};
use super::{CommitteeClass, Extension, WireError};

pub const WIT_DOMAIN: [u8; 4] = *b"PHW1";
pub const BLS_DOMAIN: [u8; 4] = *b"PHB1";
pub const FORMAT_VERSION: u16 = 1;

/// Источник энтропии beacon-раунда.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum BeaconSource {
    Drand = 0x00,
    Fallback = 0x01,
}

impl TryFrom<u8> for BeaconSource {
    type Error = WireError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0x00 => Ok(Self::Drand),
            0x01 => Ok(Self::Fallback),
            other => Err(WireError::InvalidBeaconSource(other)),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitnessConfirmation {
    pub committee_class: CommitteeClass,
    pub beacon_source: BeaconSource,
    pub beacon_round: u64,
    pub tx_id: [u8; 32],
    pub vrf_proof: [u8; 80],
    pub bls_aggregate: [u8; 96],
    pub extensions: Vec<Extension>,
}

impl WitnessConfirmation {
    /// Сообщение для пороговой BLS-подписи: `PHB1 || tx_id || source || round` (§4.3).
    pub fn bls_message(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.put_bytes(&BLS_DOMAIN);
        w.put_bytes(&self.tx_id);
        w.put_u8(self.beacon_source as u8);
        w.put_u64(self.beacon_round);
        w.finish()
    }

    pub fn encode(&self) -> Result<Vec<u8>, WireError> {
        validate_extensions(&self.extensions)?;
        let mut w = Writer::new();
        w.put_bytes(&WIT_DOMAIN);
        w.put_u16(FORMAT_VERSION);
        w.put_u8(self.committee_class as u8);
        w.put_u8(self.beacon_source as u8);
        w.put_u64(self.beacon_round);
        w.put_bytes(&self.tx_id);
        w.put_bytes(&self.vrf_proof);
        w.put_bytes(&self.bls_aggregate);
        w.put_extensions(&self.extensions)?;
        Ok(w.finish())
    }

    pub fn decode(buf: &[u8]) -> Result<Self, WireError> {
        let mut r = Reader::new(buf);
        if r.get_array::<4>()? != WIT_DOMAIN {
            return Err(WireError::UnexpectedDomain);
        }
        let version = r.get_u16()?;
        if version != FORMAT_VERSION {
            return Err(WireError::UnsupportedVersion(version));
        }
        let committee_class = CommitteeClass::try_from(r.get_u8()?)?;
        let beacon_source = BeaconSource::try_from(r.get_u8()?)?;
        let beacon_round = r.get_u64()?;
        let tx_id = r.get_array::<32>()?;
        let vrf_proof = r.get_array::<80>()?;
        let bls_aggregate = r.get_array::<96>()?;
        let extensions = r.get_extensions()?;
        r.finish()?;

        let witness = Self {
            committee_class,
            beacon_source,
            beacon_round,
            tx_id,
            vrf_proof,
            bls_aggregate,
            extensions,
        };
        if witness.encode()? != buf {
            return Err(WireError::NonCanonical);
        }
        Ok(witness)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_witness() -> WitnessConfirmation {
        WitnessConfirmation {
            committee_class: CommitteeClass::Financial,
            beacon_source: BeaconSource::Fallback,
            beacon_round: 9,
            tx_id: [0xAA; 32],
            vrf_proof: [0x22; 80],
            bls_aggregate: [0x33; 96],
            extensions: Vec::new(),
        }
    }

    #[test]
    fn round_trip_and_bls_message() {
        let w = sample_witness();
        let wire = w.encode().unwrap();
        assert_eq!(WitnessConfirmation::decode(&wire).unwrap(), w);
        assert_eq!(wire.len(), 4 + 2 + 1 + 1 + 8 + 32 + 80 + 96 + 2);

        let msg = w.bls_message();
        assert_eq!(&msg[..4], b"PHB1");
        assert_eq!(&msg[4..36], &w.tx_id);
        assert_eq!(msg[36], BeaconSource::Fallback as u8);
        assert_eq!(&msg[37..45], &w.beacon_round.to_be_bytes());
    }

    #[test]
    fn decoder_rejects_bad_witness() {
        let wire = sample_witness().encode().unwrap();
        let mut bad = wire.clone();
        bad[0] = b'X';
        assert_eq!(
            WitnessConfirmation::decode(&bad),
            Err(WireError::UnexpectedDomain)
        );

        let mut bad = wire.clone();
        bad[7] = 0x02;
        assert_eq!(
            WitnessConfirmation::decode(&bad),
            Err(WireError::InvalidBeaconSource(0x02))
        );

        let mut bad = wire;
        bad.pop();
        assert_eq!(WitnessConfirmation::decode(&bad), Err(WireError::Truncated));
    }
}

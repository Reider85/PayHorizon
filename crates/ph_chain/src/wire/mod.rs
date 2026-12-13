//! Канонический wire-формат v1: транзакции и witness-подтверждения.

mod canonical;
mod error;
mod replay;
mod tx;
mod witness;

pub use error::WireError;
pub use replay::{NonceCheck, NonceLedger};
pub use tx::{AlgId, CommitteeClass, Transaction, FORMAT_VERSION, MAX_PAYLOAD, TX_DOMAIN};
pub use witness::{BeaconSource, WitnessConfirmation, BLS_DOMAIN, WIT_DOMAIN};

/// Отсортированная по `tag` запись расширения (§5 спеки).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Extension {
    pub tag: u16,
    pub value: Vec<u8>,
}

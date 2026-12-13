//! Инварианты replay/double-spend по `(sender, nonce)` (ARCHITECT §3 L1, G2/G8).
//!
//! Реестр не является частью wire-формата: он модель состояния валидатора,
//! используемая тестовыми векторами PH-S0-S04.

use std::collections::HashMap;

use super::{Transaction, WireError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NonceCheck {
    Accepted,
    Replay,
    DoubleSpend,
    StaleNonce,
}

#[derive(Debug, Default)]
pub struct NonceLedger {
    entries: HashMap<[u8; 32], (u64, [u8; 32])>,
}

impl NonceLedger {
    pub fn new() -> Self {
        Self::default()
    }

    /// Проверяет и (при `Accepted`) запоминает транзакцию.
    pub fn check_and_insert(&mut self, tx: &Transaction) -> Result<NonceCheck, WireError> {
        let id = tx.tx_id()?;
        match self.entries.get(&tx.sender) {
            None => {
                self.entries.insert(tx.sender, (tx.nonce, id));
                Ok(NonceCheck::Accepted)
            }
            Some(&(last_nonce, last_id)) => {
                if tx.nonce < last_nonce {
                    Ok(NonceCheck::StaleNonce)
                } else if tx.nonce == last_nonce {
                    if last_id == id {
                        Ok(NonceCheck::Replay)
                    } else {
                        Ok(NonceCheck::DoubleSpend)
                    }
                } else {
                    self.entries.insert(tx.sender, (tx.nonce, id));
                    Ok(NonceCheck::Accepted)
                }
            }
        }
    }
}

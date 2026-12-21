#![no_main]

use libfuzzer_sys::fuzz_target;
use ph_chain::wire::{Transaction, WitnessConfirmation};

/// PH-S1-S05 / wire-format-v1 §2.2: десериализация tx и witness-подтверждения.
/// Инвариант: произвольные байты -> типизированная ошибка или успех, никогда паника.
fuzz_target!(|data: &[u8]| {
    if let Ok(tx) = Transaction::decode(data) {
        let _ = tx.encode();
        let _ = tx.tx_id();
    }
    if let Ok(witness) = WitnessConfirmation::decode(data) {
        let _ = witness.encode();
    }
});

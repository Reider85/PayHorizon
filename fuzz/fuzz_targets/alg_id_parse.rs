#![no_main]

use libfuzzer_sys::fuzz_target;
use ph_crypto::sign::{alg_id_from_wire_bytes, verify_transaction_bytes};

/// PH-S1-C03 / PH-S1-S05: разбор algId и верификация транзакции из wire-байтов.
/// Неизвестный algId — типизированный reject, не паника и не «пропуск».
fuzz_target!(|data: &[u8]| {
    let _ = alg_id_from_wire_bytes(data);
    let _ = verify_transaction_bytes(data);
});

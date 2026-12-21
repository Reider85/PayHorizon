#![no_main]

use libfuzzer_sys::fuzz_target;
use ph_crypto::vrf::{verifier_from_bytes, verify, vrf_input};

/// PH-S1-C02 / PH-S1-S05: разбор публичного ключа и proof ECVRF.
/// Инвариант: произвольные байты -> типизированная ошибка или успех, никогда паника.
fuzz_target!(|data: &[u8]| {
    if data.len() < 32 {
        return;
    }
    let mut public = [0u8; 32];
    public.copy_from_slice(&data[..32]);
    if let Ok(verifier) = verifier_from_bytes(&public) {
        let alpha = vrf_input(&[7u8; 32], 1);
        let _ = verify(&verifier, &alpha, &data[32..]);
    }
});

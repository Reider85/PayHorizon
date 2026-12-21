#![no_main]

use libfuzzer_sys::fuzz_target;
use ph_crypto::threshold::{compare_aggregate, recompute_aggregate, CommitteeConfig};

const CONFIG: CommitteeConfig = CommitteeConfig { n: 4, t: 3 };
const SHARE_BYTES: usize = 96;
const INDICES: [u32; 3] = [1, 2, 3];

/// ARCHITECT §8 G8 / PH-S1-C01, PH-S1-S05: пересчёт агрегата «чужим» узлом.
/// Инвариант: один и тот же вход даёт байт-одинаковый агрегат; расхождение —
/// типизированное доказательство через `compare_aggregate`, никогда паника.
fuzz_target!(|data: &[u8]| {
    let needed = INDICES.len() * SHARE_BYTES + SHARE_BYTES;
    if data.len() < needed {
        return;
    }
    let shares: Vec<[u8; SHARE_BYTES]> = (0..INDICES.len())
        .map(|index| {
            let mut share = [0u8; SHARE_BYTES];
            let start = index * SHARE_BYTES;
            share.copy_from_slice(&data[start..start + SHARE_BYTES]);
            share
        })
        .collect();
    let mut claimed = [0u8; SHARE_BYTES];
    let start = INDICES.len() * SHARE_BYTES;
    claimed.copy_from_slice(&data[start..start + SHARE_BYTES]);

    let first = recompute_aggregate(CONFIG, &INDICES, &shares);
    let second = recompute_aggregate(CONFIG, &INDICES, &shares);
    match (&first, &second) {
        (Ok(left), Ok(right)) => {
            assert_eq!(left, right, "G8: recompute is not deterministic");
            let _ = compare_aggregate(CONFIG, &INDICES, &shares, &claimed);
        }
        (Err(left), Err(right)) => assert_eq!(left, right, "G8: error is not deterministic"),
        _ => panic!("G8: recompute produced inconsistent result"),
    }
});

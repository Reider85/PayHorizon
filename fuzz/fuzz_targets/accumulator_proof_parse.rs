#![no_main]

use std::sync::OnceLock;

use libfuzzer_sys::fuzz_target;
use ph_crypto::accumulator::{
    verify_checkpoint, AccumulatorCheckpoint, AccumulatorCommittee, NonMembershipProof,
};
use ph_crypto::bls::BlsKeyPair;
use ph_crypto::threshold::CommitteeConfig;

const CONFIG: CommitteeConfig = CommitteeConfig { n: 4, t: 3 };

fn committee() -> &'static AccumulatorCommittee {
    static COMMITTEE: OnceLock<AccumulatorCommittee> = OnceLock::new();
    COMMITTEE.get_or_init(|| {
        let keys: Vec<BlsKeyPair> = (0..CONFIG.n)
            .map(|index| {
                let mut seed = [0u8; 32];
                seed[0] = 0x51;
                seed[1] = index as u8;
                BlsKeyPair::from_seed(&seed).expect("keygen")
            })
            .collect();
        let pks = keys.iter().map(|key| *key.public_bytes()).collect();
        AccumulatorCommittee::new(CONFIG, pks).expect("committee")
    })
}

/// PH-S1-C04 / PH-S1-S05: разбор non-membership proof и чекпоинта с верификацией.
/// Инвариант: произвольные байты -> типизированная ошибка или успех, никогда паника.
fuzz_target!(|data: &[u8]| {
    if let Ok(proof) = NonMembershipProof::from_bytes(data) {
        let _ = committee().verify_non_membership(proof.root(), &proof);
    }
    if let Ok(checkpoint) = AccumulatorCheckpoint::from_bytes(data) {
        let _ = verify_checkpoint(committee(), &checkpoint);
    }
});

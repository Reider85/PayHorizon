//! Property-тесты публичного API `ph_crypto::accumulator` (PH-S1-C04, наследие PH-S0-O08).
//!
//! Каждое свойство содержит ссылку на источник требования в docstring.
//! Харнесс будет систематизирован в PH-S1-S05 (fuzz аккумуляторных proof'ов).

use ph_crypto::accumulator::{
    attestation_share, checkpoint_share, compute_root, merkle_slice_roots, prove_checkpoint,
    prove_non_membership, root_share, slice_root, slice_share, verify_checkpoint,
    AccumulatorCheckpoint, AccumulatorCommittee, AccumulatorError, AccumulatorState,
    NonMembershipProof, NonceRecord, SliceRoot, ACCUMULATOR_ROOT_BYTES, MAX_CHECKPOINT_BYTES,
    NON_MEMBERSHIP_PROOF_BYTES,
};
use ph_crypto::bls::BlsKeyPair;
use ph_crypto::threshold::CommitteeConfig;
use proptest::prelude::*;

const CONFIG: CommitteeConfig = CommitteeConfig { n: 4, t: 3 };

fn committee(seed: u8) -> (AccumulatorCommittee, Vec<BlsKeyPair>) {
    let keys: Vec<BlsKeyPair> = (0..CONFIG.n)
        .map(|index| {
            let mut bytes = [0u8; 32];
            bytes[0] = seed;
            bytes[1] = index as u8;
            BlsKeyPair::from_seed(&bytes).expect("keygen")
        })
        .collect();
    let pks = keys.iter().map(|key| *key.public_bytes()).collect();
    (
        AccumulatorCommittee::new(CONFIG, pks).expect("committee"),
        keys,
    )
}

fn signers() -> Vec<u16> {
    (0..CONFIG.t as u16).collect()
}

fn shares_for(
    keys: &[BlsKeyPair],
    state: &AccumulatorState,
    target: &NonceRecord,
) -> (Vec<[u8; 96]>, Vec<[u8; 96]>, [u8; 96]) {
    let indices = signers();
    let root_shares: Vec<[u8; 96]> = indices
        .iter()
        .map(|&index| root_share(&keys[usize::from(index)], state).expect("root share"))
        .collect();
    let root = compute_root(&CONFIG, &indices, &root_shares).expect("root");
    let attestation_shares: Vec<[u8; 96]> = indices
        .iter()
        .map(|&index| {
            attestation_share(&keys[usize::from(index)], &root, target).expect("attestation share")
        })
        .collect();
    (root_shares, attestation_shares, root)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 64,
        failure_persistence: Some(Box::new(
            proptest::test_runner::FileFailurePersistence::Direct("regressions/accumulator_properties.txt"),
        )),
        ..ProptestConfig::default()
    })]

    /// THREAT_MODEL tampering / prompt-stage1 PH-S1-C04: повторная трата nonce — 100% reject.
    #[test]
    fn spent_nonce_is_rejected_in_all_cases(sender in any::<[u8; 32]>(), nonce in any::<u64>()) {
        let record = NonceRecord::new(sender, nonce);
        let mut state = AccumulatorState::new();
        state.add(record).expect("add");
        let (_, keys) = committee(0x41);
        let (root_shares, attestation_shares, _) = shares_for(&keys, &state, &record);
        prop_assert_eq!(
            prove_non_membership(
                &state, record, &CONFIG, &signers(), &root_shares, &attestation_shares
            ),
            Err(AccumulatorError::NonceAlreadySpent { nonce })
        );
    }

    /// ARCHITECT §8 G4 / prompt-stage1 PH-S1-C04: порядок добавления не влияет на корень.
    #[test]
    fn insertion_order_does_not_change_root(
        first in any::<u64>(),
        second in any::<u64>(),
        flip in any::<bool>()
    ) {
        let a = NonceRecord::new([1; 32], first);
        let b = NonceRecord::new([2; 32], second);
        let mut left = AccumulatorState::new();
        let mut right = AccumulatorState::new();
        let order = if flip { [a, b] } else { [b, a] };
        left.add_batch(&order).expect("left batch");
        for record in order.iter().rev() {
            right.add(*record).expect("right add");
        }
        prop_assert_eq!(left.canonical_bytes(), right.canonical_bytes());
        let (_, keys) = committee(0x42);
        let indices = signers();
        let left_shares: Vec<[u8; 96]> = indices
            .iter()
            .map(|&index| root_share(&keys[usize::from(index)], &left).expect("share"))
            .collect();
        let right_shares: Vec<[u8; 96]> = indices
            .iter()
            .map(|&index| root_share(&keys[usize::from(index)], &right).expect("share"))
            .collect();
        prop_assert_eq!(
            compute_root(&CONFIG, &indices, &left_shares).expect("root left"),
            compute_root(&CONFIG, &indices, &right_shares).expect("root right")
        );
    }

    /// prompt-stage1 PH-S1-C04: независимые аккумуляторы не «просачиваются» друг в друга.
    #[test]
    fn proof_is_bound_to_its_own_root(nonce in any::<u64>(), other_nonce in any::<u64>()) {
        let (verifier, keys) = committee(0x43);
        let target = NonceRecord::new([3; 32], nonce);
        let mut state = AccumulatorState::new();
        state
            .add(NonceRecord::new([4; 32], other_nonce))
            .expect("add");
        let (root_shares, attestation_shares, root) = shares_for(&keys, &state, &target);
        let proof = prove_non_membership(
            &state, target, &CONFIG, &signers(), &root_shares, &attestation_shares
        ).expect("proof");
        prop_assert_eq!(*proof.root(), root);
        prop_assert!(verifier.verify_non_membership(&root, &proof).is_ok());
        let mut foreign_root = root;
        foreign_root[0] ^= 0x01;
        prop_assert_eq!(
            verifier.verify_non_membership(&foreign_root, &proof),
            Err(AccumulatorError::RootMismatch)
        );
    }

    /// prompt-stage1 PH-S1-C04: < t подписавших — типизированная ошибка, не паника.
    #[test]
    fn below_threshold_signers_are_rejected(count in 0usize..CONFIG.t) {
        let indices: Vec<u16> = (0..count as u16).collect();
        let shares: Vec<[u8; 96]> = vec![[0u8; 96]; count];
        prop_assert_eq!(
            compute_root(&CONFIG, &indices, &shares),
            Err(AccumulatorError::NotEnoughShares { got: count, needed: CONFIG.t })
        );
    }

    /// prompt-stage1 PH-S1-C04 / THREAT_MODEL tampering: подмена доли ломает proof.
    #[test]
    fn tampered_attestation_share_rejects(position in 0usize..CONFIG.t, byte in 0usize..96) {
        let (verifier, keys) = committee(0x44);
        let target = NonceRecord::new([5; 32], 17);
        let state = AccumulatorState::new();
        let (root_shares, mut attestation_shares, root) = shares_for(&keys, &state, &target);
        attestation_shares[position][byte] ^= 0x20;
        match prove_non_membership(
            &state, target, &CONFIG, &signers(), &root_shares, &attestation_shares
        ) {
            Ok(proof) => {
                let parsed = NonMembershipProof::from_bytes(&proof.to_bytes()).expect("parse");
                prop_assert!(verifier.verify_non_membership(&root, &parsed).is_err());
            }
            Err(AccumulatorError::InvalidShare { .. }) | Err(AccumulatorError::Bls(_)) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }

    /// Инвариант PH-S1-S05: произвольные байты proof → типизированная ошибка или успех, без паники.
    #[test]
    fn arbitrary_proof_bytes_never_panic(bytes in prop::collection::vec(any::<u8>(), 0..=NON_MEMBERSHIP_PROOF_BYTES + 2)) {
        match NonMembershipProof::from_bytes(&bytes) {
            Ok(proof) => {
                let (verifier, _) = committee(0x45);
                let root = *proof.root();
                let _ = verifier.verify_non_membership(&root, &proof);
            }
            Err(AccumulatorError::InvalidProofLength { .. })
            | Err(AccumulatorError::InvalidSignerList { .. })
            | Err(AccumulatorError::InvalidRecordLength { .. }) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }

    /// ARCHITECT §8 G4 / prompt-stage1 PH-S1-C04 п.3 / ADR-PH-0010-amendment-accumulator v2.2:
    /// slice_root не зависит от порядка добавления записей и привязан к индексу slice'а.
    #[test]
    fn slice_root_is_canonical_and_bound_to_index(
        first in any::<u64>(),
        second in any::<u64>(),
        index in any::<u32>()
    ) {
        let (_, keys) = committee(0x46);
        let indices = signers();
        let a = NonceRecord::new([1; 32], first);
        let b = NonceRecord::new([2; 32], second);
        let mut left = AccumulatorState::new();
        left.add_batch(&[a, b]).expect("left batch");
        let mut right = AccumulatorState::new();
        right.add(b).expect("right b");
        right.add(a).expect("right a");
        let left_shares: Vec<[u8; 96]> = indices
            .iter()
            .map(|&i| slice_share(&keys[usize::from(i)], index, &left).expect("share"))
            .collect();
        let right_shares: Vec<[u8; 96]> = indices
            .iter()
            .map(|&i| slice_share(&keys[usize::from(i)], index, &right).expect("share"))
            .collect();
        let other_shares: Vec<[u8; 96]> = indices
            .iter()
            .map(|&i| slice_share(&keys[usize::from(i)], index.wrapping_add(1), &left).expect("share"))
            .collect();
        let left_root = slice_root(&CONFIG, &indices, &left_shares).expect("left root");
        prop_assert_eq!(
            left_root,
            slice_root(&CONFIG, &indices, &right_shares).expect("right root")
        );
        prop_assert_ne!(
            left_root,
            slice_root(&CONFIG, &indices, &other_shares).expect("other root")
        );
    }

    /// ARCHITECT §3 L5, §8 G4/G5 / prompt-stage1 PH-S1-C04 п.3 / amendment v2.2:
    /// чекпоинт (Merkle-корень slice'ов + BLS-аттестация) детерминированно сериализуется,
    /// круговая разборка и верификация проходят, подмена эпохи отклоняется.
    #[test]
    fn checkpoint_roundtrip_and_verification(
        epoch in any::<u64>(),
        first_index in any::<u32>(),
        second_index in any::<u32>(),
        first_root in any::<[u8; ACCUMULATOR_ROOT_BYTES]>(),
        second_root in any::<[u8; ACCUMULATOR_ROOT_BYTES]>()
    ) {
        let (a, b) = if first_index <= second_index {
            (first_index, second_index)
        } else {
            (second_index, first_index)
        };
        let slice_roots = if a == b {
            vec![SliceRoot::new(a, first_root)]
        } else {
            vec![SliceRoot::new(a, first_root), SliceRoot::new(b, second_root)]
        };
        let (verifier, keys) = committee(0x47);
        let indices = signers();
        let merkle_root = merkle_slice_roots(&slice_roots).expect("merkle");
        let shares: Vec<[u8; 96]> = indices
            .iter()
            .map(|&i| checkpoint_share(&keys[usize::from(i)], epoch, &merkle_root).expect("share"))
            .collect();
        let checkpoint = prove_checkpoint(epoch, slice_roots, &CONFIG, &indices, &shares)
            .expect("checkpoint");
        let parsed = AccumulatorCheckpoint::from_bytes(&checkpoint.to_bytes()).expect("parse");
        prop_assert_eq!(&parsed, &checkpoint);
        verify_checkpoint(&verifier, &parsed).expect("verify");
        let other_epoch = AccumulatorCheckpoint::from_bytes(&{
            let mut bytes = checkpoint.to_bytes();
            let changed = epoch.wrapping_add(1).to_be_bytes();
            bytes[..8].copy_from_slice(&changed);
            bytes
        })
        .expect("parse other epoch");
        prop_assert!(verify_checkpoint(&verifier, &other_epoch).is_err());
    }

    /// Инвариант PH-S1-S05 / amendment v2.2: произвольные байты чекпоинта →
    /// типизированная ошибка или успех, никогда паника.
    #[test]
    fn arbitrary_checkpoint_bytes_never_panic(
        bytes in prop::collection::vec(any::<u8>(), 0..=MAX_CHECKPOINT_BYTES + 2)
    ) {
        match AccumulatorCheckpoint::from_bytes(&bytes) {
            Ok(checkpoint) => {
                let (verifier, _) = committee(0x48);
                let _ = verify_checkpoint(&verifier, &checkpoint);
            }
            Err(AccumulatorError::InvalidCheckpointLength { .. })
            | Err(AccumulatorError::InvalidSignerList { .. })
            | Err(AccumulatorError::TooManySlices { .. })
            | Err(AccumulatorError::DuplicateSliceIndex { .. })
            | Err(AccumulatorError::UnsortedSliceIndex { .. })
            | Err(AccumulatorError::MerkleRootMismatch) => {}
            Err(other) => prop_assert!(false, "unexpected error: {other}"),
        }
    }
}

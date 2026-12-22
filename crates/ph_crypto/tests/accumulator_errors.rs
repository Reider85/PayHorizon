//! Покрытие всех error-ветвей `AccumulatorError` и структурного O(1)-инварианта
//! верификации (PH-S1-C04, ADR-PH-0010-amendment-accumulator v2.2).

use ph_crypto::accumulator::{
    attestation_share, checkpoint_message, checkpoint_share, compute_root, merkle_slice_roots,
    prove_checkpoint, prove_non_membership, root_share, slice_root, slice_share, validate_signers,
    validate_slice_roots, verify_checkpoint, verify_non_membership, AccumulatorCheckpoint,
    AccumulatorCommittee, AccumulatorError, AccumulatorState, NonMembershipProof, NonceRecord,
    SliceRoot, ACCUMULATOR_ROOT_BYTES, CHECKPOINT_MESSAGE_BYTES, CHECKPOINT_SUBDOMAIN,
    MAX_CHECKPOINT_BYTES, MAX_CHECKPOINT_SLICES, MAX_COMMITTEE_SIZE, MERKLE_ROOT_BYTES,
    NON_MEMBERSHIP_PROOF_BYTES,
};
use ph_crypto::bls::{BlsError, BlsKeyPair};
use ph_crypto::threshold::{CommitteeConfig, ThresholdError};

const CONFIG: CommitteeConfig = CommitteeConfig { n: 4, t: 3 };

fn keys(seed: u8) -> Vec<BlsKeyPair> {
    (0..CONFIG.n)
        .map(|index| {
            let mut bytes = [0u8; 32];
            bytes[0] = seed;
            bytes[1] = index as u8;
            BlsKeyPair::from_seed(&bytes).expect("keygen")
        })
        .collect()
}

fn committee(keys: &[BlsKeyPair]) -> AccumulatorCommittee {
    let pks = keys.iter().map(|key| *key.public_bytes()).collect();
    AccumulatorCommittee::new(CONFIG, pks).expect("committee")
}

fn proof_fixture() -> (
    AccumulatorCommittee,
    [u8; ACCUMULATOR_ROOT_BYTES],
    NonMembershipProof,
) {
    let keys = keys(0x71);
    let verifier = committee(&keys);
    let signers: Vec<u16> = (0..CONFIG.t as u16).collect();
    let state = AccumulatorState::new();
    let root_shares: Vec<[u8; 96]> = signers
        .iter()
        .map(|&index| root_share(&keys[usize::from(index)], &state).expect("root share"))
        .collect();
    let root = compute_root(&CONFIG, &signers, &root_shares).expect("root");
    let target = NonceRecord::new([0x31; 32], 99);
    let attestation_shares: Vec<[u8; 96]> = signers
        .iter()
        .map(|&index| {
            attestation_share(&keys[usize::from(index)], &root, &target).expect("attestation")
        })
        .collect();
    let proof = prove_non_membership(
        &state,
        target,
        &CONFIG,
        &signers,
        &root_shares,
        &attestation_shares,
    )
    .expect("proof");
    (verifier, root, proof)
}

fn checkpoint_fixture() -> (AccumulatorCommittee, AccumulatorCheckpoint) {
    let keys = keys(0x72);
    let verifier = committee(&keys);
    let signers: Vec<u16> = (0..CONFIG.t as u16).collect();
    let slice_roots = vec![
        SliceRoot::new(0, [0x11; ACCUMULATOR_ROOT_BYTES]),
        SliceRoot::new(3, [0x22; ACCUMULATOR_ROOT_BYTES]),
    ];
    let merkle_root = merkle_slice_roots(&slice_roots).expect("merkle");
    let shares: Vec<[u8; 96]> = signers
        .iter()
        .map(|&index| checkpoint_share(&keys[usize::from(index)], 5, &merkle_root).expect("share"))
        .collect();
    let checkpoint =
        prove_checkpoint(5, slice_roots, &CONFIG, &signers, &shares).expect("checkpoint");
    (verifier, checkpoint)
}

#[test]
fn state_and_proof_error_branches() {
    let record = NonceRecord::new([1; 32], 7);
    let mut state = AccumulatorState::new();
    state.add(record).expect("add");

    assert_eq!(
        state.add(record),
        Err(AccumulatorError::NonceAlreadySpent { nonce: 7 })
    );
    assert_eq!(
        state.add_batch(&[record, record]),
        Err(AccumulatorError::NonceAlreadySpent { nonce: 7 })
    );

    let mut fresh = AccumulatorState::new();
    assert_eq!(
        fresh.add_batch(&[record, record]),
        Err(AccumulatorError::DuplicateInBatch { index: 1 })
    );
    assert!(fresh.is_empty());

    assert_eq!(
        NonceRecord::from_bytes(&[0; 39]),
        Err(AccumulatorError::InvalidRecordLength { got: 39 })
    );
    assert_eq!(
        NonceRecord::from_bytes(&[0; 41]),
        Err(AccumulatorError::InvalidRecordLength { got: 41 })
    );

    assert!(matches!(
        NonMembershipProof::from_bytes(&[]),
        Err(AccumulatorError::InvalidProofLength { got: 0 })
    ));
    assert!(matches!(
        NonMembershipProof::from_bytes(&[0; NON_MEMBERSHIP_PROOF_BYTES + 1]),
        Err(AccumulatorError::InvalidProofLength { got: _ })
    ));
    let mut count_mismatch = vec![0u8; NON_MEMBERSHIP_PROOF_BYTES];
    count_mismatch[..2].copy_from_slice(&1u16.to_be_bytes());
    assert!(matches!(
        NonMembershipProof::from_bytes(&count_mismatch),
        Err(AccumulatorError::InvalidSignerList { got: 1 })
    ));

    let signers: Vec<u16> = (0..CONFIG.t as u16).collect();
    let shares = vec![[0u8; 96]; CONFIG.t];
    assert_eq!(
        compute_root(&CONFIG, &[CONFIG.n as u16], &shares[..1]),
        Err(AccumulatorError::InvalidSignerIndex { index: 4, n: 4 })
    );
    assert_eq!(
        compute_root(&CONFIG, &[1, 1, 2], &shares),
        Err(AccumulatorError::DuplicateSigner { index: 1 })
    );
    assert_eq!(
        compute_root(&CONFIG, &signers[..2], &shares[..2]),
        Err(AccumulatorError::NotEnoughShares { got: 2, needed: 3 })
    );
    assert_eq!(
        compute_root(&CONFIG, &signers, &shares[..2]),
        Err(AccumulatorError::NotEnoughShares { got: 2, needed: 3 })
    );
    assert_eq!(
        compute_root(&CONFIG, &signers, &shares),
        Err(AccumulatorError::InvalidShare { index: 0 })
    );
    let keys = keys(0x73);
    let mut mixed = shares.clone();
    mixed[0] = root_share(&keys[0], &AccumulatorState::new()).expect("valid share");
    mixed[2] = root_share(&keys[2], &AccumulatorState::new()).expect("valid share");
    assert_eq!(
        compute_root(&CONFIG, &signers, &mixed),
        Err(AccumulatorError::InvalidShare { index: 1 })
    );
    assert_eq!(
        validate_signers(&CONFIG, &[0u16; MAX_COMMITTEE_SIZE + 1]),
        Err(AccumulatorError::InvalidSignerList {
            got: MAX_COMMITTEE_SIZE + 1
        })
    );
    assert_eq!(
        compute_root(&CommitteeConfig { n: 4, t: 1 }, &[0], &[[0u8; 96]]),
        Err(AccumulatorError::Bls(BlsError::NotEnoughShares {
            got: 1,
            needed: 3
        }))
    );
}

#[test]
fn committee_and_verification_error_branches() {
    let keys = keys(0x74);
    let valid_pks: Vec<[u8; 48]> = keys.iter().map(|key| *key.public_bytes()).collect();

    assert_eq!(
        AccumulatorCommittee::new(CONFIG, valid_pks[..3].to_vec()),
        Err(AccumulatorError::CommitteeSize {
            expected: 4,
            got: 3
        })
    );
    assert!(matches!(
        AccumulatorCommittee::new(CommitteeConfig { n: 4, t: 2 }, valid_pks.clone()),
        Err(AccumulatorError::InvalidCommittee(
            ThresholdError::InvalidCommittee { n: 4, t: 2 }
        ))
    ));

    let (verifier, root, proof) = proof_fixture();
    assert_eq!(
        verify_non_membership(&verifier, &[0x99; 96], &proof),
        Err(AccumulatorError::RootMismatch)
    );

    let mut forged_bytes = proof.to_bytes();
    let record_offset = 2 + 2 * proof.signers().len();
    forged_bytes[record_offset + 39] ^= 0x01;
    let forged_record = NonMembershipProof::from_bytes(&forged_bytes).expect("parse");
    assert_eq!(forged_record.record().nonce, proof.record().nonce ^ 1);
    assert_eq!(
        verify_non_membership(&verifier, &root, &forged_record),
        Err(AccumulatorError::InvalidAttestation)
    );

    let mut bad_keys = valid_pks.clone();
    bad_keys[2] = [0xFF; 48];
    let bad_verifier =
        AccumulatorCommittee::new(CONFIG, bad_keys).expect("committee accepts 48-byte slot");
    assert_eq!(
        bad_verifier.verify_non_membership(&root, &proof),
        Err(AccumulatorError::InvalidPublicKey { index: 2 })
    );
}

#[test]
fn checkpoint_error_branches() {
    assert_eq!(
        merkle_slice_roots(&[
            SliceRoot::new(1, [0; ACCUMULATOR_ROOT_BYTES]),
            SliceRoot::new(1, [1; ACCUMULATOR_ROOT_BYTES]),
        ]),
        Err(AccumulatorError::DuplicateSliceIndex { index: 1 })
    );
    assert_eq!(
        merkle_slice_roots(&[
            SliceRoot::new(2, [0; ACCUMULATOR_ROOT_BYTES]),
            SliceRoot::new(1, [1; ACCUMULATOR_ROOT_BYTES]),
        ]),
        Err(AccumulatorError::UnsortedSliceIndex { index: 1 })
    );
    let too_many: Vec<SliceRoot> = (0..MAX_CHECKPOINT_SLICES as u32 + 1)
        .map(|index| SliceRoot::new(index, [0; ACCUMULATOR_ROOT_BYTES]))
        .collect();
    assert_eq!(
        merkle_slice_roots(&too_many),
        Err(AccumulatorError::TooManySlices {
            got: MAX_CHECKPOINT_SLICES + 1
        })
    );
    assert_eq!(
        validate_slice_roots(&[
            SliceRoot::new(0, [0; ACCUMULATOR_ROOT_BYTES]),
            SliceRoot::new(0, [0; ACCUMULATOR_ROOT_BYTES]),
        ]),
        Err(AccumulatorError::DuplicateSliceIndex { index: 0 })
    );
    assert_eq!(
        SliceRoot::from_bytes(&[0; 99]),
        Err(AccumulatorError::InvalidCheckpointLength { got: 99 })
    );
    assert_eq!(
        AccumulatorCheckpoint::from_bytes(&[]),
        Err(AccumulatorError::InvalidCheckpointLength { got: 0 })
    );
    assert!(matches!(
        AccumulatorCheckpoint::from_bytes(&[0; MAX_CHECKPOINT_BYTES + 1]),
        Err(AccumulatorError::InvalidCheckpointLength { got: _ })
    ));

    let (verifier, checkpoint) = checkpoint_fixture();
    let mut bytes = checkpoint.to_bytes();
    bytes[8..10].copy_from_slice(&(MAX_COMMITTEE_SIZE as u16 + 1).to_be_bytes());
    assert!(matches!(
        AccumulatorCheckpoint::from_bytes(&bytes),
        Err(AccumulatorError::InvalidSignerList { .. })
    ));
    let slice_count_offset = 10 + 2 * checkpoint.signers().len();
    let mut bytes = checkpoint.to_bytes();
    bytes[slice_count_offset..slice_count_offset + 2]
        .copy_from_slice(&(MAX_CHECKPOINT_SLICES as u16 + 1).to_be_bytes());
    assert!(matches!(
        AccumulatorCheckpoint::from_bytes(&bytes),
        Err(AccumulatorError::TooManySlices { .. })
    ));

    let mut bytes = checkpoint.to_bytes();
    let merkle_offset = bytes.len() - 128;
    bytes[merkle_offset] ^= 0x01;
    assert_eq!(
        AccumulatorCheckpoint::from_bytes(&bytes),
        Err(AccumulatorError::MerkleRootMismatch)
    );

    let mut corrupted_attestation = checkpoint.to_bytes();
    let last = corrupted_attestation.len() - 1;
    corrupted_attestation[last] ^= 0x01;
    let parsed = AccumulatorCheckpoint::from_bytes(&corrupted_attestation).expect("parse");
    assert_eq!(
        verify_checkpoint(&verifier, &parsed),
        Err(AccumulatorError::InvalidCheckpointAttestation)
    );

    let mut unsorted_bytes = checkpoint.to_bytes();
    let first_slice_offset = slice_count_offset + 2;
    unsorted_bytes[first_slice_offset..first_slice_offset + 4].copy_from_slice(&5u32.to_be_bytes());
    assert_eq!(
        AccumulatorCheckpoint::from_bytes(&unsorted_bytes),
        Err(AccumulatorError::UnsortedSliceIndex { index: 3 })
    );
}

#[test]
fn all_error_variants_have_display() {
    let errors = [
        AccumulatorError::NonceAlreadySpent { nonce: 1 },
        AccumulatorError::DuplicateInBatch { index: 1 },
        AccumulatorError::InvalidRecordLength { got: 1 },
        AccumulatorError::InvalidProofLength { got: 1 },
        AccumulatorError::InvalidSignerList { got: 1 },
        AccumulatorError::InvalidSignerIndex { index: 1, n: 1 },
        AccumulatorError::DuplicateSigner { index: 1 },
        AccumulatorError::NotEnoughShares { got: 1, needed: 2 },
        AccumulatorError::InvalidShare { index: 1 },
        AccumulatorError::InvalidPublicKey { index: 1 },
        AccumulatorError::CommitteeSize {
            expected: 4,
            got: 3,
        },
        AccumulatorError::InvalidCommittee(ThresholdError::InvalidCommittee { n: 4, t: 2 }),
        AccumulatorError::RootMismatch,
        AccumulatorError::InvalidAttestation,
        AccumulatorError::InvalidCheckpointLength { got: 1 },
        AccumulatorError::DuplicateSliceIndex { index: 1 },
        AccumulatorError::UnsortedSliceIndex { index: 1 },
        AccumulatorError::TooManySlices { got: 65 },
        AccumulatorError::MerkleRootMismatch,
        AccumulatorError::InvalidCheckpointAttestation,
        AccumulatorError::Bls(BlsError::InvalidSignature),
    ];
    for error in &errors {
        assert!(!error.to_string().is_empty());
    }
}

#[test]
fn slice_root_and_checkpoint_domain_and_size_invariants() {
    let keys = keys(0x75);
    let signers: Vec<u16> = (0..CONFIG.t as u16).collect();
    let mut forward = AccumulatorState::new();
    let mut backward = AccumulatorState::new();
    let records: Vec<NonceRecord> = (0..5u64)
        .map(|index| NonceRecord::new([0x42; 32], index))
        .collect();
    forward.add_batch(&records).expect("batch");
    for record in records.iter().rev() {
        backward.add(*record).expect("add");
    }
    let shares_forward: Vec<[u8; 96]> = signers
        .iter()
        .map(|&index| slice_share(&keys[usize::from(index)], 3, &forward).expect("share"))
        .collect();
    let shares_backward: Vec<[u8; 96]> = signers
        .iter()
        .map(|&index| slice_share(&keys[usize::from(index)], 3, &backward).expect("share"))
        .collect();
    assert_eq!(
        slice_root(&CONFIG, &signers, &shares_forward).expect("slice root forward"),
        slice_root(&CONFIG, &signers, &shares_backward).expect("slice root backward")
    );
    let other_slice: Vec<[u8; 96]> = signers
        .iter()
        .map(|&index| slice_share(&keys[usize::from(index)], 4, &forward).expect("share"))
        .collect();
    assert_ne!(
        slice_root(&CONFIG, &signers, &shares_forward).expect("root"),
        slice_root(&CONFIG, &signers, &other_slice).expect("other root")
    );

    let message = checkpoint_message(7, &[0xAB; MERKLE_ROOT_BYTES]);
    assert_eq!(message.len(), CHECKPOINT_MESSAGE_BYTES);
    assert_eq!(&message[..4], b"PHAC");
    assert_eq!(&message[4..14], CHECKPOINT_SUBDOMAIN);
    assert_eq!(&message[14..22], &7u64.to_be_bytes());
    assert_eq!(&message[22..], &[0xAB; MERKLE_ROOT_BYTES]);
    assert_ne!(message, checkpoint_message(8, &[0xAB; MERKLE_ROOT_BYTES]));
}

#[test]
fn verification_is_constant_size_in_record_count() {
    let keys = keys(0x76);
    let verifier = committee(&keys);
    let signers: Vec<u16> = (0..CONFIG.t as u16).collect();
    let target = NonceRecord::new([0x77; 32], 1_000_000);
    let mut proof_sizes = Vec::new();
    for count in [16usize, 256, 4096] {
        let mut state = AccumulatorState::new();
        for index in 0..count as u64 {
            state.add(NonceRecord::new([0x55; 32], index)).expect("add");
        }
        let root_shares: Vec<[u8; 96]> = signers
            .iter()
            .map(|&index| root_share(&keys[usize::from(index)], &state).expect("root share"))
            .collect();
        let root = compute_root(&CONFIG, &signers, &root_shares).expect("root");
        let attestation_shares: Vec<[u8; 96]> = signers
            .iter()
            .map(|&index| {
                attestation_share(&keys[usize::from(index)], &root, &target).expect("attestation")
            })
            .collect();
        let proof = prove_non_membership(
            &state,
            target,
            &CONFIG,
            &signers,
            &root_shares,
            &attestation_shares,
        )
        .expect("proof");
        proof_sizes.push(proof.to_bytes().len());
        assert_eq!(proof.signers().len(), CONFIG.t);
        verify_non_membership(&verifier, &root, &proof).expect("verify");
    }
    assert_eq!(proof_sizes[0], proof_sizes[1]);
    assert_eq!(proof_sizes[1], proof_sizes[2]);
}

//! Non-membership proof и верификация аккумулятора (PH-S1-C04).
//!
//! Proof = пороговая BLS-аттестация `PHAC || NONMEMBER || root || record` плюс
//! список индексов подписавших. Verify — одна проверка BLS-агрегата, O(1) от
//! размера набора; доказательство привязано к конкретному корню.

use blst::min_pk::PublicKey;

use crate::bls::{AggregateSignature, BlsKeyPair, BLS_AGGREGATE_BYTES, BLS_PUBLIC_KEY_BYTES};
use crate::threshold::CommitteeConfig;

use super::error::AccumulatorError;
use super::state::{
    aggregate_shares, compute_root, non_membership_message, slice_message, validate_signer_indices,
    validate_signers, AccumulatorState, NonceRecord, ACCUMULATOR_ROOT_BYTES, MAX_COMMITTEE_SIZE,
    NONCE_RECORD_BYTES,
};

/// Верхняя граница сериализованного proof (комитет n=64).
pub const NON_MEMBERSHIP_PROOF_BYTES: usize =
    2 + 2 * MAX_COMMITTEE_SIZE + NONCE_RECORD_BYTES + ACCUMULATOR_ROOT_BYTES + BLS_AGGREGATE_BYTES;

/// Доказательство отсутствия записи в наборе.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NonMembershipProof {
    record: NonceRecord,
    root: [u8; ACCUMULATOR_ROOT_BYTES],
    aggregate: [u8; BLS_AGGREGATE_BYTES],
    signers: Vec<u16>,
}

impl NonMembershipProof {
    #[must_use]
    pub const fn record(&self) -> &NonceRecord {
        &self.record
    }

    #[must_use]
    pub const fn root(&self) -> &[u8; ACCUMULATOR_ROOT_BYTES] {
        &self.root
    }

    #[must_use]
    pub fn signers(&self) -> &[u16] {
        &self.signers
    }

    /// Каноническая сериализация: длины предшествуют данным, целые — BE.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            2 + 2 * self.signers.len()
                + NONCE_RECORD_BYTES
                + ACCUMULATOR_ROOT_BYTES
                + BLS_AGGREGATE_BYTES,
        );
        out.extend_from_slice(&(self.signers.len() as u16).to_be_bytes());
        for index in &self.signers {
            out.extend_from_slice(&index.to_be_bytes());
        }
        out.extend_from_slice(&self.record.to_bytes());
        out.extend_from_slice(&self.root);
        out.extend_from_slice(&self.aggregate);
        out
    }

    /// Разбор proof: любые неканоничные/усечённые байты — типизированная ошибка.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, AccumulatorError> {
        if bytes.len() < 2 + NONCE_RECORD_BYTES + ACCUMULATOR_ROOT_BYTES + BLS_AGGREGATE_BYTES
            || bytes.len() > NON_MEMBERSHIP_PROOF_BYTES
        {
            return Err(AccumulatorError::InvalidProofLength { got: bytes.len() });
        }
        let mut count_bytes = [0u8; 2];
        count_bytes.copy_from_slice(&bytes[..2]);
        let count = usize::from(u16::from_be_bytes(count_bytes));
        let expected =
            2 + 2 * count + NONCE_RECORD_BYTES + ACCUMULATOR_ROOT_BYTES + BLS_AGGREGATE_BYTES;
        if bytes.len() != expected {
            return Err(AccumulatorError::InvalidSignerList { got: count });
        }
        let mut signers = Vec::with_capacity(count);
        let mut offset = 2;
        for _ in 0..count {
            let mut index_bytes = [0u8; 2];
            index_bytes.copy_from_slice(&bytes[offset..offset + 2]);
            signers.push(u16::from_be_bytes(index_bytes));
            offset += 2;
        }
        let record = NonceRecord::from_bytes(&bytes[offset..offset + NONCE_RECORD_BYTES])?;
        offset += NONCE_RECORD_BYTES;
        let mut root = [0u8; ACCUMULATOR_ROOT_BYTES];
        root.copy_from_slice(&bytes[offset..offset + ACCUMULATOR_ROOT_BYTES]);
        offset += ACCUMULATOR_ROOT_BYTES;
        let mut aggregate = [0u8; BLS_AGGREGATE_BYTES];
        aggregate.copy_from_slice(&bytes[offset..offset + BLS_AGGREGATE_BYTES]);
        Ok(Self {
            record,
            root,
            aggregate,
            signers,
        })
    }
}

/// Доля подписи корня: вызывающий подписывает `root_message(state.canonical_bytes())`.
pub fn root_share(
    key: &BlsKeyPair,
    state: &AccumulatorState,
) -> Result<[u8; 96], AccumulatorError> {
    Ok(key.sign(&super::state::root_message(&state.canonical_bytes()))?)
}

/// Доля корня slice'а: вызывающий подписывает
/// `slice_message(index, &state.canonical_bytes())` (индекс входит ровно один раз).
pub fn slice_share(
    key: &BlsKeyPair,
    index: u32,
    state: &AccumulatorState,
) -> Result<[u8; 96], AccumulatorError> {
    Ok(key.sign(&slice_message(index, &state.canonical_bytes()))?)
}

/// Корень slice'а: агрегат долей над `slice_message(index, canonical_set)`.
pub fn slice_root(
    config: &CommitteeConfig,
    signers: &[u16],
    shares: &[[u8; BLS_AGGREGATE_BYTES]],
) -> Result<[u8; ACCUMULATOR_ROOT_BYTES], AccumulatorError> {
    aggregate_shares(config, signers, shares)
}

/// Доля аттестации отсутствия: подпись над `non_membership_message(root, record)`.
pub fn attestation_share(
    key: &BlsKeyPair,
    root: &[u8; ACCUMULATOR_ROOT_BYTES],
    record: &NonceRecord,
) -> Result<[u8; 96], AccumulatorError> {
    Ok(key.sign(&non_membership_message(root, record))?)
}

/// Чистая функция доказательства отсутствия. Повторно потраченный nonce
/// отклоняется до generating proof (100% reject, THREAT_MODEL tampering).
pub fn prove_non_membership(
    set_delta: &AccumulatorState,
    nonce: NonceRecord,
    config: &CommitteeConfig,
    signers: &[u16],
    root_shares: &[[u8; BLS_AGGREGATE_BYTES]],
    attestation_shares: &[[u8; BLS_AGGREGATE_BYTES]],
) -> Result<NonMembershipProof, AccumulatorError> {
    if set_delta.contains(&nonce) {
        return Err(AccumulatorError::NonceAlreadySpent { nonce: nonce.nonce });
    }
    let root = compute_root(config, signers, root_shares)?;
    let aggregate = aggregate_shares(config, signers, attestation_shares)?;
    Ok(NonMembershipProof {
        record: nonce,
        root,
        aggregate,
        signers: signers.to_vec(),
    })
}

/// Проверка индексов подписавших и разбор их публичных ключей из комитета.
pub(crate) fn signer_public_keys(
    public_keys: &[[u8; BLS_PUBLIC_KEY_BYTES]],
    signers: &[u16],
) -> Result<Vec<[u8; BLS_PUBLIC_KEY_BYTES]>, AccumulatorError> {
    validate_signer_indices(signers, public_keys.len())?;
    let mut keys = Vec::with_capacity(signers.len());
    for (position, &index) in signers.iter().enumerate() {
        let bytes = &public_keys[usize::from(index)];
        if PublicKey::from_bytes(bytes).is_err() {
            return Err(AccumulatorError::InvalidPublicKey { index: position });
        }
        keys.push(*bytes);
    }
    Ok(keys)
}

/// Комитет, относительно которого проверяются аккумуляторные proof'ы.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccumulatorCommittee {
    pub(crate) config: CommitteeConfig,
    pub(crate) public_keys: Vec<[u8; BLS_PUBLIC_KEY_BYTES]>,
}

impl AccumulatorCommittee {
    pub fn new(
        config: CommitteeConfig,
        public_keys: Vec<[u8; BLS_PUBLIC_KEY_BYTES]>,
    ) -> Result<Self, AccumulatorError> {
        let config = CommitteeConfig::checked(config.n, config.t)
            .map_err(AccumulatorError::InvalidCommittee)?;
        if public_keys.len() != config.n {
            return Err(AccumulatorError::CommitteeSize {
                expected: config.n,
                got: public_keys.len(),
            });
        }
        Ok(Self {
            config,
            public_keys,
        })
    }

    #[must_use]
    pub const fn config(&self) -> &CommitteeConfig {
        &self.config
    }

    /// O(1)-верификация: одна проверка BLS-агрегата против ключей подписавших.
    pub fn verify_non_membership(
        &self,
        acc_root: &[u8; ACCUMULATOR_ROOT_BYTES],
        proof: &NonMembershipProof,
    ) -> Result<(), AccumulatorError> {
        if proof.root != *acc_root {
            return Err(AccumulatorError::RootMismatch);
        }
        validate_signers(&self.config, &proof.signers)?;
        let keys = signer_public_keys(&self.public_keys, &proof.signers)?;
        let message = non_membership_message(acc_root, &proof.record);
        let signature = AggregateSignature::from_bytes(&proof.aggregate)?;
        if signature.verify(&message, &keys).unwrap_or(false) {
            Ok(())
        } else {
            Err(AccumulatorError::InvalidAttestation)
        }
    }
}

/// Свободная обёртка над методом комитета (сигнатура `verify_non_membership(root, proof)`).
pub fn verify_non_membership(
    committee: &AccumulatorCommittee,
    acc_root: &[u8; ACCUMULATOR_ROOT_BYTES],
    proof: &NonMembershipProof,
) -> Result<(), AccumulatorError> {
    committee.verify_non_membership(acc_root, proof)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn committee(n: usize, seed_base: u8) -> (AccumulatorCommittee, Vec<BlsKeyPair>) {
        let keys: Vec<BlsKeyPair> = (0..n)
            .map(|index| {
                let mut seed = [0u8; 32];
                seed[0] = seed_base;
                seed[1] = index as u8;
                BlsKeyPair::from_seed(&seed).expect("keygen")
            })
            .collect();
        let pks = keys.iter().map(|key| *key.public_bytes()).collect();
        (
            AccumulatorCommittee::new(CommitteeConfig::new(n), pks).expect("committee"),
            keys,
        )
    }

    #[test]
    fn proof_roundtrip_and_verification() {
        let (verifier, keys) = committee(16, 0x31);
        let config = *verifier.config();
        let mut state = AccumulatorState::new();
        state
            .add_batch(&[NonceRecord::new([1; 32], 1), NonceRecord::new([2; 32], 2)])
            .expect("batch");
        let signers: Vec<u16> = (0..config.t as u16).collect();
        let root_shares: Vec<[u8; 96]> = signers
            .iter()
            .map(|&index| root_share(&keys[usize::from(index)], &state).expect("root share"))
            .collect();
        let root = compute_root(&config, &signers, &root_shares).expect("root");

        let target = NonceRecord::new([3; 32], 3);
        let attestation_shares: Vec<[u8; 96]> = signers
            .iter()
            .map(|&index| {
                attestation_share(&keys[usize::from(index)], &root, &target).expect("attestation")
            })
            .collect();
        let proof = prove_non_membership(
            &state,
            target,
            &config,
            &signers,
            &root_shares,
            &attestation_shares,
        )
        .expect("proof");

        let bytes = proof.to_bytes();
        assert!(bytes.len() <= NON_MEMBERSHIP_PROOF_BYTES);
        let parsed = NonMembershipProof::from_bytes(&bytes).expect("parse");
        assert_eq!(parsed, proof);
        verifier
            .verify_non_membership(&root, &parsed)
            .expect("verify");
        assert_eq!(
            verifier.verify_non_membership(&[0x99; 96], &parsed),
            Err(AccumulatorError::RootMismatch)
        );
    }

    #[test]
    fn spent_nonce_cannot_be_proven_absent() {
        let (verifier, keys) = committee(16, 0x32);
        let config = *verifier.config();
        let spent = NonceRecord::new([4; 32], 5);
        let mut state = AccumulatorState::new();
        state.add(spent).expect("add");
        let signers: Vec<u16> = (0..config.t as u16).collect();
        let root_shares: Vec<[u8; 96]> = signers
            .iter()
            .map(|&index| root_share(&keys[usize::from(index)], &state).expect("share"))
            .collect();
        let attestation_shares = root_shares.clone();
        assert_eq!(
            prove_non_membership(
                &state,
                spent,
                &config,
                &signers,
                &root_shares,
                &attestation_shares
            ),
            Err(AccumulatorError::NonceAlreadySpent { nonce: 5 })
        );
    }

    #[test]
    fn malformed_proof_bytes_are_typed_errors() {
        assert!(matches!(
            NonMembershipProof::from_bytes(&[]),
            Err(AccumulatorError::InvalidProofLength { .. })
        ));
        assert!(matches!(
            NonMembershipProof::from_bytes(&[0xFF; NON_MEMBERSHIP_PROOF_BYTES + 1]),
            Err(AccumulatorError::InvalidProofLength { .. })
        ));
    }
}

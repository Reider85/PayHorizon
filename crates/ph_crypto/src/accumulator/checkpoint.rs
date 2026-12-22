//! Чекпоинт аккумулятора: Merkle-корень slice-корней + пороговая BLS-аттестация (PH-S1-C04).
//!
//! Схема зафиксирована в `ADR-PH-0010-amendment-accumulator` v2.2 и ориентирована
//! на якорь каждые 10 мин (ARCHITECT §3 L5) и snapshot sync (G4/G5): snapshot
//! переносит детерминированно сериализованный чекпоинт, а не историю операций.

use sha2::{Digest, Sha256};

use crate::bls::{AggregateSignature, BLS_AGGREGATE_BYTES};

use super::error::AccumulatorError;
use super::proof::{signer_public_keys, AccumulatorCommittee};
use super::state::{
    aggregate_shares, checkpoint_message, validate_signers, ACCUMULATOR_ROOT_BYTES,
    CHECKPOINT_EPOCH_BYTES, MAX_COMMITTEE_SIZE, MERKLE_ROOT_BYTES,
};

/// Длина записи slice-корня: `index_be(4) || root(96)`.
pub const SLICE_ROOT_BYTES: usize = 4 + ACCUMULATOR_ROOT_BYTES;
/// Максимальное число slice-корней в одном чекпоинте.
pub const MAX_CHECKPOINT_SLICES: usize = 64;
/// Минимальная длина чекпоинта (без подписавших и slice-корней).
pub const MIN_CHECKPOINT_BYTES: usize =
    CHECKPOINT_EPOCH_BYTES + 2 + 2 + MERKLE_ROOT_BYTES + BLS_AGGREGATE_BYTES;
/// Верхняя граница сериализованного чекпоинта.
pub const MAX_CHECKPOINT_BYTES: usize = CHECKPOINT_EPOCH_BYTES
    + 2
    + 2 * MAX_COMMITTEE_SIZE
    + 2
    + MAX_CHECKPOINT_SLICES * SLICE_ROOT_BYTES
    + MERKLE_ROOT_BYTES
    + BLS_AGGREGATE_BYTES;

const LEAF_PREFIX: [u8; 1] = [0x01];
const NODE_PREFIX: [u8; 1] = [0x00];
const EMPTY_MERKLE_DOMAIN: &[u8] = b"PHAC||CHECKPOINT||EMPTY";

/// Корень slice'а: индекс и 96-байтовая пороговая BLS-подпись набора slice'а.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SliceRoot {
    pub index: u32,
    pub root: [u8; ACCUMULATOR_ROOT_BYTES],
}

impl SliceRoot {
    #[must_use]
    pub const fn new(index: u32, root: [u8; ACCUMULATOR_ROOT_BYTES]) -> Self {
        Self { index, root }
    }

    /// Канонические байты: `index_be(4) || root(96)`.
    #[must_use]
    pub fn to_bytes(&self) -> [u8; SLICE_ROOT_BYTES] {
        let mut out = [0u8; SLICE_ROOT_BYTES];
        out[..4].copy_from_slice(&self.index.to_be_bytes());
        out[4..].copy_from_slice(&self.root);
        out
    }

    /// Разбор канонических байт; любая длина, кроме `SLICE_ROOT_BYTES`, — ошибка.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, AccumulatorError> {
        if bytes.len() != SLICE_ROOT_BYTES {
            return Err(AccumulatorError::InvalidCheckpointLength { got: bytes.len() });
        }
        let mut index_bytes = [0u8; 4];
        index_bytes.copy_from_slice(&bytes[..4]);
        let mut root = [0u8; ACCUMULATOR_ROOT_BYTES];
        root.copy_from_slice(&bytes[4..]);
        Ok(Self {
            index: u32::from_be_bytes(index_bytes),
            root,
        })
    }
}

/// Проверка канонического порядка slice-корней: уникальность, возрастание, предел числа.
pub fn validate_slice_roots(slice_roots: &[SliceRoot]) -> Result<(), AccumulatorError> {
    if slice_roots.len() > MAX_CHECKPOINT_SLICES {
        return Err(AccumulatorError::TooManySlices {
            got: slice_roots.len(),
        });
    }
    for pair in slice_roots.windows(2) {
        let previous = pair[0].index;
        let current = pair[1].index;
        if previous == current {
            return Err(AccumulatorError::DuplicateSliceIndex { index: current });
        }
        if previous > current {
            return Err(AccumulatorError::UnsortedSliceIndex { index: current });
        }
    }
    Ok(())
}

/// Детерминированный SHA-256 Merkle-корень по отсортированным slice-корням.
///
/// Лист `SHA-256(0x01 || index_be(4) || root)`, узел `SHA-256(0x00 || left || right)`;
/// при нечётном числе узлов последний поднимается без дупликации. Пустой набор даёт
/// фиксированный хеш `SHA-256("PHAC||CHECKPOINT||EMPTY")`.
pub fn merkle_slice_roots(
    slice_roots: &[SliceRoot],
) -> Result<[u8; MERKLE_ROOT_BYTES], AccumulatorError> {
    validate_slice_roots(slice_roots)?;
    if slice_roots.is_empty() {
        return Ok(Sha256::digest(EMPTY_MERKLE_DOMAIN).into());
    }
    let mut level: Vec<[u8; MERKLE_ROOT_BYTES]> = slice_roots
        .iter()
        .map(|entry| {
            let mut hasher = Sha256::new();
            hasher.update(LEAF_PREFIX);
            hasher.update(entry.to_bytes());
            hasher.finalize().into()
        })
        .collect();
    while level.len() > 1 {
        let mut next = Vec::with_capacity(level.len().div_ceil(2));
        for pair in level.chunks(2) {
            let mut hasher = Sha256::new();
            hasher.update(NODE_PREFIX);
            hasher.update(pair[0]);
            if let Some(right) = pair.get(1) {
                hasher.update(right);
            }
            next.push(hasher.finalize().into());
        }
        level = next;
    }
    Ok(level[0])
}

/// Чекпоинт корня для якоря и snapshot sync (ARCHITECT §3 L5, G4/G5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccumulatorCheckpoint {
    epoch: u64,
    signers: Vec<u16>,
    slice_roots: Vec<SliceRoot>,
    merkle_root: [u8; MERKLE_ROOT_BYTES],
    attestation: [u8; BLS_AGGREGATE_BYTES],
}

impl AccumulatorCheckpoint {
    #[must_use]
    pub const fn epoch(&self) -> u64 {
        self.epoch
    }

    #[must_use]
    pub fn signers(&self) -> &[u16] {
        &self.signers
    }

    #[must_use]
    pub fn slice_roots(&self) -> &[SliceRoot] {
        &self.slice_roots
    }

    /// Чекпоинт-корень (Merkle-корень slice-корней) для публикации в якорь.
    #[must_use]
    pub const fn merkle_root(&self) -> &[u8; MERKLE_ROOT_BYTES] {
        &self.merkle_root
    }

    /// Пороговая BLS-аттестация над `PHAC || CHECKPOINT || epoch_be || merkle_root`.
    #[must_use]
    pub const fn attestation(&self) -> &[u8; BLS_AGGREGATE_BYTES] {
        &self.attestation
    }

    /// Каноническая сериализация: длины предшествуют данным, целые — BE.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            CHECKPOINT_EPOCH_BYTES
                + 2
                + 2 * self.signers.len()
                + 2
                + self.slice_roots.len() * SLICE_ROOT_BYTES
                + MERKLE_ROOT_BYTES
                + BLS_AGGREGATE_BYTES,
        );
        out.extend_from_slice(&self.epoch.to_be_bytes());
        out.extend_from_slice(&(self.signers.len() as u16).to_be_bytes());
        for index in &self.signers {
            out.extend_from_slice(&index.to_be_bytes());
        }
        out.extend_from_slice(&(self.slice_roots.len() as u16).to_be_bytes());
        for entry in &self.slice_roots {
            out.extend_from_slice(&entry.to_bytes());
        }
        out.extend_from_slice(&self.merkle_root);
        out.extend_from_slice(&self.attestation);
        out
    }

    /// Разбор чекпоинта: длины, порядок slice'ов и Merkle-корень проверяются строго.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, AccumulatorError> {
        if bytes.len() < MIN_CHECKPOINT_BYTES || bytes.len() > MAX_CHECKPOINT_BYTES {
            return Err(AccumulatorError::InvalidCheckpointLength { got: bytes.len() });
        }
        let mut epoch_bytes = [0u8; CHECKPOINT_EPOCH_BYTES];
        epoch_bytes.copy_from_slice(&bytes[..CHECKPOINT_EPOCH_BYTES]);
        let epoch = u64::from_be_bytes(epoch_bytes);
        let mut count_bytes = [0u8; 2];
        count_bytes.copy_from_slice(&bytes[CHECKPOINT_EPOCH_BYTES..CHECKPOINT_EPOCH_BYTES + 2]);
        let signer_count = usize::from(u16::from_be_bytes(count_bytes));
        if signer_count > MAX_COMMITTEE_SIZE {
            return Err(AccumulatorError::InvalidSignerList { got: signer_count });
        }
        let mut offset = CHECKPOINT_EPOCH_BYTES + 2;
        let signers_end = offset
            .checked_add(2 * signer_count)
            .ok_or(AccumulatorError::InvalidCheckpointLength { got: bytes.len() })?;
        if signers_end + 2 + MERKLE_ROOT_BYTES + BLS_AGGREGATE_BYTES > bytes.len() {
            return Err(AccumulatorError::InvalidCheckpointLength { got: bytes.len() });
        }
        let mut signers = Vec::with_capacity(signer_count);
        for _ in 0..signer_count {
            let mut index_bytes = [0u8; 2];
            index_bytes.copy_from_slice(&bytes[offset..offset + 2]);
            signers.push(u16::from_be_bytes(index_bytes));
            offset += 2;
        }
        count_bytes.copy_from_slice(&bytes[offset..offset + 2]);
        let slice_count = usize::from(u16::from_be_bytes(count_bytes));
        if slice_count > MAX_CHECKPOINT_SLICES {
            return Err(AccumulatorError::TooManySlices { got: slice_count });
        }
        offset += 2;
        let expected = offset
            .checked_add(slice_count * SLICE_ROOT_BYTES + MERKLE_ROOT_BYTES + BLS_AGGREGATE_BYTES)
            .ok_or(AccumulatorError::InvalidCheckpointLength { got: bytes.len() })?;
        if bytes.len() != expected {
            return Err(AccumulatorError::InvalidCheckpointLength { got: bytes.len() });
        }
        let mut slice_roots = Vec::with_capacity(slice_count);
        for _ in 0..slice_count {
            slice_roots.push(SliceRoot::from_bytes(
                &bytes[offset..offset + SLICE_ROOT_BYTES],
            )?);
            offset += SLICE_ROOT_BYTES;
        }
        validate_slice_roots(&slice_roots)?;
        let merkle_root = merkle_slice_roots(&slice_roots)?;
        let mut stored_merkle_root = [0u8; MERKLE_ROOT_BYTES];
        stored_merkle_root.copy_from_slice(&bytes[offset..offset + MERKLE_ROOT_BYTES]);
        if stored_merkle_root != merkle_root {
            return Err(AccumulatorError::MerkleRootMismatch);
        }
        offset += MERKLE_ROOT_BYTES;
        let mut attestation = [0u8; BLS_AGGREGATE_BYTES];
        attestation.copy_from_slice(&bytes[offset..offset + BLS_AGGREGATE_BYTES]);
        Ok(Self {
            epoch,
            signers,
            slice_roots,
            merkle_root,
            attestation,
        })
    }
}

/// Доля BLS-аттестации чекпоинта: подпись над `checkpoint_message(epoch, merkle_root)`.
pub fn checkpoint_share(
    key: &crate::bls::BlsKeyPair,
    epoch: u64,
    merkle_root: &[u8; MERKLE_ROOT_BYTES],
) -> Result<[u8; BLS_AGGREGATE_BYTES], AccumulatorError> {
    Ok(key.sign(&checkpoint_message(epoch, merkle_root))?)
}

/// Сборка чекпоинта из отсортированных slice-корней и `t` долей аттестации.
pub fn prove_checkpoint(
    epoch: u64,
    slice_roots: Vec<SliceRoot>,
    config: &crate::threshold::CommitteeConfig,
    signers: &[u16],
    shares: &[[u8; BLS_AGGREGATE_BYTES]],
) -> Result<AccumulatorCheckpoint, AccumulatorError> {
    let merkle_root = merkle_slice_roots(&slice_roots)?;
    let attestation = aggregate_shares(config, signers, shares)?;
    Ok(AccumulatorCheckpoint {
        epoch,
        signers: signers.to_vec(),
        slice_roots,
        merkle_root,
        attestation,
    })
}

impl AccumulatorCommittee {
    /// O(1)-верификация чекпоинта от числа slice'ов и записей (O(t) от подписавших):
    /// пересчёт Merkle-корня и одна проверка BLS-агрегата.
    pub fn verify_checkpoint(
        &self,
        checkpoint: &AccumulatorCheckpoint,
    ) -> Result<(), AccumulatorError> {
        let expected = merkle_slice_roots(&checkpoint.slice_roots)?;
        if expected != checkpoint.merkle_root {
            return Err(AccumulatorError::MerkleRootMismatch);
        }
        validate_signers(&self.config, &checkpoint.signers)?;
        let keys = signer_public_keys(&self.public_keys, &checkpoint.signers)?;
        let signature = AggregateSignature::from_bytes(&checkpoint.attestation)?;
        let message = checkpoint_message(checkpoint.epoch, &checkpoint.merkle_root);
        if signature.verify(&message, &keys).unwrap_or(false) {
            Ok(())
        } else {
            Err(AccumulatorError::InvalidCheckpointAttestation)
        }
    }
}

/// Свободная обёртка над методом комитета `verify_checkpoint`.
pub fn verify_checkpoint(
    committee: &AccumulatorCommittee,
    checkpoint: &AccumulatorCheckpoint,
) -> Result<(), AccumulatorError> {
    committee.verify_checkpoint(checkpoint)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bls::BlsKeyPair;
    use crate::threshold::CommitteeConfig;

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

    fn checkpoint_fixture(
        n: usize,
        seed: u8,
        epoch: u64,
        slice_roots: Vec<SliceRoot>,
    ) -> AccumulatorCheckpoint {
        let (_verifier, keys) = committee(n, seed);
        let config = CommitteeConfig::new(n);
        let signers: Vec<u16> = (0..config.t as u16).collect();
        let merkle_root = merkle_slice_roots(&slice_roots).expect("merkle");
        let shares: Vec<[u8; BLS_AGGREGATE_BYTES]> = signers
            .iter()
            .map(|&index| {
                checkpoint_share(&keys[usize::from(index)], epoch, &merkle_root).expect("share")
            })
            .collect();
        prove_checkpoint(epoch, slice_roots, &config, &signers, &shares).expect("checkpoint")
    }

    #[test]
    fn slice_root_and_checkpoint_roundtrip_and_verify() {
        let (verifier, _) = committee(16, 0x61);
        let slice_roots = vec![
            SliceRoot::new(0, [0x11; ACCUMULATOR_ROOT_BYTES]),
            SliceRoot::new(7, [0x22; ACCUMULATOR_ROOT_BYTES]),
            SliceRoot::new(9, [0x33; ACCUMULATOR_ROOT_BYTES]),
        ];
        let checkpoint = checkpoint_fixture(16, 0x61, 42, slice_roots);
        let bytes = checkpoint.to_bytes();
        assert!(bytes.len() <= MAX_CHECKPOINT_BYTES);
        let parsed = AccumulatorCheckpoint::from_bytes(&bytes).expect("parse");
        assert_eq!(parsed, checkpoint);
        verifier.verify_checkpoint(&parsed).expect("verify");
        assert_eq!(
            SliceRoot::from_bytes(&checkpoint.slice_roots()[0].to_bytes()),
            Ok(checkpoint.slice_roots()[0])
        );
    }

    #[test]
    fn checkpoint_rejects_tampered_merkle_root_and_attestation() {
        let (verifier, _) = committee(16, 0x62);
        let roots = vec![SliceRoot::new(1, [0x44; ACCUMULATOR_ROOT_BYTES])];
        let checkpoint = checkpoint_fixture(16, 0x62, 7, roots);
        let mut tampered = checkpoint.clone();
        tampered.merkle_root[0] ^= 0x01;
        assert_eq!(
            verifier.verify_checkpoint(&tampered),
            Err(AccumulatorError::MerkleRootMismatch)
        );
        let mut parsed = AccumulatorCheckpoint::from_bytes(&checkpoint.to_bytes()).expect("parse");
        parsed.attestation[95] ^= 0x01;
        assert_eq!(
            verifier.verify_checkpoint(&parsed),
            Err(AccumulatorError::InvalidCheckpointAttestation)
        );
    }
}

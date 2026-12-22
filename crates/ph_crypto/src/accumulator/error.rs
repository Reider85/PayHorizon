//! Ошибки ECC-аккумулятора nonce (PH-S1-C04).
//!
//! Все ошибки типизированные: произвольные байты и некорректные входы
//! никогда не вызывают панику (инвариант PH-S1-S05).

use crate::bls::BlsError;
use crate::threshold::ThresholdError;

/// Ошибки состояния, доказательств и верификации аккумулятора.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AccumulatorError {
    /// Запись `(sender, nonce)` уже присутствует в наборе: повторная трата.
    NonceAlreadySpent {
        nonce: u64,
    },
    /// Дубликат внутри одной батч-операции.
    DuplicateInBatch {
        index: usize,
    },
    /// Неверная длина записи nonce.
    InvalidRecordLength {
        got: usize,
    },
    /// Неверная длина сериализованного proof.
    InvalidProofLength {
        got: usize,
    },
    /// Неверная длина списка подписавших.
    InvalidSignerList {
        got: usize,
    },
    /// Индекс подписавшего вне диапазона комитета.
    InvalidSignerIndex {
        index: u16,
        n: usize,
    },
    /// Повторяющийся индекс подписавшего.
    DuplicateSigner {
        index: u16,
    },
    /// Недостаточно долей комитета.
    NotEnoughShares {
        got: usize,
        needed: usize,
    },
    /// Некорректная доля подписавшего.
    InvalidShare {
        index: usize,
    },
    /// Размер публичного ключа комитета не совпадает с ожидаемым.
    InvalidPublicKey {
        index: usize,
    },
    /// Число публичных ключей не совпадает с `n` комитета.
    CommitteeSize {
        expected: usize,
        got: usize,
    },
    /// Некорректная конфигурация комитета.
    InvalidCommittee(ThresholdError),
    /// Root в proof не совпадает с ожидаемым.
    RootMismatch,
    /// Attestation не прошла проверку BLS-агрегата.
    InvalidAttestation,
    /// Неверная длина сериализованного чекпоинта.
    InvalidCheckpointLength {
        got: usize,
    },
    /// Индекс slice'а повторяется в чекпоинте.
    DuplicateSliceIndex {
        index: u32,
    },
    /// Индексы slice'ов в чекпоинте не отсортированы по возрастанию.
    UnsortedSliceIndex {
        index: u32,
    },
    /// Число slice-корней в чекпоинте превышает предел.
    TooManySlices {
        got: usize,
    },
    /// Merkle-корень в чекпоинте не совпадает с пересчитанным по slice-корням.
    MerkleRootMismatch,
    /// BLS-аттестация чекпоинта не прошла проверку.
    InvalidCheckpointAttestation,
    Bls(BlsError),
}

impl core::fmt::Display for AccumulatorError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NonceAlreadySpent { nonce } => write!(f, "nonce already spent: {nonce}"),
            Self::DuplicateInBatch { index } => write!(f, "duplicate nonce in batch at {index}"),
            Self::InvalidRecordLength { got } => write!(f, "invalid nonce record length: {got}"),
            Self::InvalidProofLength { got } => write!(f, "invalid proof length: {got}"),
            Self::InvalidSignerList { got } => write!(f, "invalid signer list length: {got}"),
            Self::InvalidSignerIndex { index, n } => {
                write!(f, "signer index {index} outside committee of {n}")
            }
            Self::DuplicateSigner { index } => write!(f, "duplicate signer index {index}"),
            Self::NotEnoughShares { got, needed } => {
                write!(f, "not enough shares: {got} < {needed}")
            }
            Self::InvalidShare { index } => write!(f, "invalid share at index {index}"),
            Self::InvalidPublicKey { index } => write!(f, "invalid public key at index {index}"),
            Self::CommitteeSize { expected, got } => {
                write!(f, "committee size mismatch: expected {expected}, got {got}")
            }
            Self::InvalidCommittee(error) => write!(f, "invalid committee: {error}"),
            Self::RootMismatch => f.write_str("proof root does not match accumulator root"),
            Self::InvalidAttestation => f.write_str("non-membership attestation rejected"),
            Self::InvalidCheckpointLength { got } => write!(f, "invalid checkpoint length: {got}"),
            Self::DuplicateSliceIndex { index } => write!(f, "duplicate slice index {index}"),
            Self::UnsortedSliceIndex { index } => write!(f, "unsorted slice index {index}"),
            Self::TooManySlices { got } => write!(f, "too many slices: {got}"),
            Self::MerkleRootMismatch => f.write_str("checkpoint merkle root mismatch"),
            Self::InvalidCheckpointAttestation => f.write_str("checkpoint attestation rejected"),
            Self::Bls(error) => write!(f, "blst: {error}"),
        }
    }
}

impl std::error::Error for AccumulatorError {}

impl From<BlsError> for AccumulatorError {
    fn from(error: BlsError) -> Self {
        Self::Bls(error)
    }
}

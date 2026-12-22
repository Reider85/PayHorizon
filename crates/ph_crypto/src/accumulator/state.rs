//! Состояние ECC-аккумулятора: канонический набор записей `(sender, nonce)`.
//!
//! Схема зафиксирована в `ADR-PH-0010-amendment-accumulator`: корень — пороговая
//! BLS-подпись над отсортированным набором, proof — пороговая BLS-аттестация
//! отсутствия записи. Порядок добавления не влияет на корень; дубликаты отклоняются.

use crate::bls::{check_threshold, threshold, AggregateSignature, BLS_AGGREGATE_BYTES};
use crate::threshold::CommitteeConfig;

use super::error::AccumulatorError;

/// Доменный тег аккумулятора (ADR-PH-0010-amendment-accumulator, wire-format-v1 §2.2).
pub const PHAC_DOMAIN_TAG: &[u8; 4] = b"PHAC";
/// Поддомен корня набора.
pub const ROOT_SUBDOMAIN: &[u8] = b"ROOT";
/// Поддомен slice'а (G4, ротация witness-набора).
pub const SLICE_SUBDOMAIN: &[u8] = b"SLICE";
/// Поддомен аттестации отсутствия nonce.
pub const NONMEMBER_SUBDOMAIN: &[u8] = b"NONMEMBER";
/// Поддомен BLS-аттестации Merkle-корня slice'ов (чекпоинт, G4/G5).
pub const CHECKPOINT_SUBDOMAIN: &[u8] = b"CHECKPOINT";
/// Размер сжатой G2-точки — корень аккумулятора и BLS-агрегат.
pub const ACCUMULATOR_ROOT_BYTES: usize = BLS_AGGREGATE_BYTES;
/// Размер записи: публичный ключ отправителя (32) + nonce big-endian (8).
pub const NONCE_RECORD_BYTES: usize = 40;
/// Размер Merkle-корня slice-корней (SHA-256, ARCHITECT §3 L5).
pub const MERKLE_ROOT_BYTES: usize = 32;
/// Размер номера эпохи чекпоинта.
pub const CHECKPOINT_EPOCH_BYTES: usize = 8;
/// Размер сообщения BLS-аттестации чекпоинта.
pub const CHECKPOINT_MESSAGE_BYTES: usize =
    PHAC_DOMAIN_TAG.len() + CHECKPOINT_SUBDOMAIN.len() + CHECKPOINT_EPOCH_BYTES + MERKLE_ROOT_BYTES;
/// Максимальный размер комитета (класс n=64, ARCHITECT §3 L3).
pub const MAX_COMMITTEE_SIZE: usize = 64;

/// Запись потраченного nonce. `sender` — 32-байтовая ed25519-идентичность агента
/// (wire-format-v1 I-4), `nonce` — монотонный u64 из поля 7 транзакции.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NonceRecord {
    pub sender: [u8; 32],
    pub nonce: u64,
}

impl NonceRecord {
    #[must_use]
    pub const fn new(sender: [u8; 32], nonce: u64) -> Self {
        Self { sender, nonce }
    }

    /// Канонические байты: `sender || nonce_be` (wire-format-v1: все целые BE).
    #[must_use]
    pub fn to_bytes(&self) -> [u8; NONCE_RECORD_BYTES] {
        let mut out = [0u8; NONCE_RECORD_BYTES];
        out[..32].copy_from_slice(&self.sender);
        out[32..].copy_from_slice(&self.nonce.to_be_bytes());
        out
    }

    /// Разбор канонических байт; любая длина, кроме 40, — типизированная ошибка.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, AccumulatorError> {
        if bytes.len() != NONCE_RECORD_BYTES {
            return Err(AccumulatorError::InvalidRecordLength { got: bytes.len() });
        }
        let mut sender = [0u8; 32];
        sender.copy_from_slice(&bytes[..32]);
        let mut nonce_bytes = [0u8; 8];
        nonce_bytes.copy_from_slice(&bytes[32..]);
        Ok(Self {
            sender,
            nonce: u64::from_be_bytes(nonce_bytes),
        })
    }
}

/// Детерминированное состояние набора: записи всегда отсортированы по
/// `(sender, nonce)`, поэтому результат не зависит от порядка добавления.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccumulatorState {
    records: Vec<NonceRecord>,
}

impl AccumulatorState {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            records: Vec::new(),
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    #[must_use]
    pub fn records(&self) -> &[NonceRecord] {
        &self.records
    }

    #[must_use]
    pub fn contains(&self, record: &NonceRecord) -> bool {
        self.records.binary_search(record).is_ok()
    }

    /// Добавляет одну запись. Повторная трата — типизированный отказ.
    pub fn add(&mut self, record: NonceRecord) -> Result<(), AccumulatorError> {
        match self.records.binary_search(&record) {
            Ok(_) => Err(AccumulatorError::NonceAlreadySpent {
                nonce: record.nonce,
            }),
            Err(position) => {
                self.records.insert(position, record);
                Ok(())
            }
        }
    }

    /// Атомарный batch-add: сначала проверяются все дубликаты, затем вставка.
    pub fn add_batch(&mut self, records: &[NonceRecord]) -> Result<(), AccumulatorError> {
        let mut pending = records.to_vec();
        for (index, record) in pending.iter().enumerate() {
            if self.contains(record) {
                return Err(AccumulatorError::NonceAlreadySpent {
                    nonce: record.nonce,
                });
            }
            if pending[..index].contains(record) {
                return Err(AccumulatorError::DuplicateInBatch { index });
            }
        }
        pending.sort_unstable();
        self.records.extend(pending);
        self.records.sort_unstable();
        Ok(())
    }

    /// Канонические байты набора: `count_be(4) || record[0] || ... || record[n-1]`.
    /// Длины предшествуют данным, целые — big-endian (wire-format-v1 §5).
    #[must_use]
    pub fn canonical_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(4 + self.records.len() * NONCE_RECORD_BYTES);
        out.extend_from_slice(&(self.records.len() as u32).to_be_bytes());
        for record in &self.records {
            out.extend_from_slice(&record.to_bytes());
        }
        out
    }

    /// Канонические байты slice'а: собственный поддомен и индекс исключают cross-slice replay.
    #[must_use]
    pub fn slice_canonical_bytes(&self, index: u32) -> Vec<u8> {
        let mut out = Vec::with_capacity(4 + 4 + self.records.len() * NONCE_RECORD_BYTES);
        out.extend_from_slice(&index.to_be_bytes());
        out.extend_from_slice(&self.canonical_bytes());
        out
    }
}

/// Сообщение подписи корня: `PHAC || ROOT || canonical_set`.
#[must_use]
pub fn root_message(canonical_set: &[u8]) -> Vec<u8> {
    let mut message =
        Vec::with_capacity(PHAC_DOMAIN_TAG.len() + ROOT_SUBDOMAIN.len() + canonical_set.len());
    message.extend_from_slice(PHAC_DOMAIN_TAG);
    message.extend_from_slice(ROOT_SUBDOMAIN);
    message.extend_from_slice(canonical_set);
    message
}

/// Сообщение подписи slice'а: `PHAC || SLICE || index_be || canonical_set`.
#[must_use]
pub fn slice_message(index: u32, canonical_set: &[u8]) -> Vec<u8> {
    let mut message =
        Vec::with_capacity(PHAC_DOMAIN_TAG.len() + SLICE_SUBDOMAIN.len() + 4 + canonical_set.len());
    message.extend_from_slice(PHAC_DOMAIN_TAG);
    message.extend_from_slice(SLICE_SUBDOMAIN);
    message.extend_from_slice(&index.to_be_bytes());
    message.extend_from_slice(canonical_set);
    message
}

/// Сообщение аттестации отсутствия: `PHAC || NONMEMBER || root || record`.
#[must_use]
pub fn non_membership_message(
    root: &[u8; ACCUMULATOR_ROOT_BYTES],
    record: &NonceRecord,
) -> [u8; 149] {
    let mut message = [0u8; 149];
    let mut offset = 0;
    message[offset..offset + 4].copy_from_slice(PHAC_DOMAIN_TAG);
    offset += 4;
    message[offset..offset + NONMEMBER_SUBDOMAIN.len()].copy_from_slice(NONMEMBER_SUBDOMAIN);
    offset += NONMEMBER_SUBDOMAIN.len();
    message[offset..offset + ACCUMULATOR_ROOT_BYTES].copy_from_slice(root);
    offset += ACCUMULATOR_ROOT_BYTES;
    message[offset..].copy_from_slice(&record.to_bytes());
    message
}

/// Сообщение BLS-аттестации чекпоинта:
/// `PHAC || CHECKPOINT || epoch_be(8) || merkle_root(32)`.
#[must_use]
pub fn checkpoint_message(
    epoch: u64,
    merkle_root: &[u8; MERKLE_ROOT_BYTES],
) -> [u8; CHECKPOINT_MESSAGE_BYTES] {
    let mut message = [0u8; CHECKPOINT_MESSAGE_BYTES];
    let mut offset = 0;
    message[offset..offset + PHAC_DOMAIN_TAG.len()].copy_from_slice(PHAC_DOMAIN_TAG);
    offset += PHAC_DOMAIN_TAG.len();
    message[offset..offset + CHECKPOINT_SUBDOMAIN.len()].copy_from_slice(CHECKPOINT_SUBDOMAIN);
    offset += CHECKPOINT_SUBDOMAIN.len();
    message[offset..offset + CHECKPOINT_EPOCH_BYTES].copy_from_slice(&epoch.to_be_bytes());
    offset += CHECKPOINT_EPOCH_BYTES;
    message[offset..].copy_from_slice(merkle_root);
    message
}

/// Проверка уникальности и границ индексов подписавших без проверки порога.
pub fn validate_signer_indices(signers: &[u16], n: usize) -> Result<(), AccumulatorError> {
    if signers.len() > MAX_COMMITTEE_SIZE {
        return Err(AccumulatorError::InvalidSignerList { got: signers.len() });
    }
    let mut seen = [false; MAX_COMMITTEE_SIZE];
    for &index in signers {
        let position = usize::from(index);
        if position >= n {
            return Err(AccumulatorError::InvalidSignerIndex { index, n });
        }
        if seen[position] {
            return Err(AccumulatorError::DuplicateSigner { index });
        }
        seen[position] = true;
    }
    Ok(())
}

/// Проверка набора индексов подписавших: уникальность, границы `n`, порог `t`.
pub fn validate_signers(config: &CommitteeConfig, signers: &[u16]) -> Result<(), AccumulatorError> {
    validate_signer_indices(signers, config.n)?;
    if signers.len() < config.t {
        return Err(AccumulatorError::NotEnoughShares {
            got: signers.len(),
            needed: config.t,
        });
    }
    Ok(())
}

/// Агрегация долей в 96 байт. Порядок `shares` обязан совпадать с `signers`.
pub fn aggregate_shares(
    config: &CommitteeConfig,
    signers: &[u16],
    shares: &[[u8; BLS_AGGREGATE_BYTES]],
) -> Result<[u8; BLS_AGGREGATE_BYTES], AccumulatorError> {
    validate_signers(config, signers)?;
    if shares.len() != signers.len() {
        return Err(AccumulatorError::NotEnoughShares {
            got: shares.len(),
            needed: signers.len(),
        });
    }
    check_threshold(config.n, shares.len())?;
    for (index, share) in shares.iter().enumerate() {
        AggregateSignature::from_bytes(share)
            .map_err(|_| AccumulatorError::InvalidShare { index })?;
    }
    let aggregate = AggregateSignature::from_shares(shares).map_err(AccumulatorError::Bls)?;
    Ok(*aggregate.as_bytes())
}

/// Корень набора: агрегат долей, подписанных над `root_message(canonical_set)`.
pub fn compute_root(
    config: &CommitteeConfig,
    signers: &[u16],
    shares: &[[u8; BLS_AGGREGATE_BYTES]],
) -> Result<[u8; ACCUMULATOR_ROOT_BYTES], AccumulatorError> {
    aggregate_shares(config, signers, shares)
}

/// Порог комитета из размера n (переиспользует формулу консенсуса).
#[must_use]
pub const fn committee_threshold(n: usize) -> usize {
    threshold(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_encoding_is_canonical_and_roundtrips() {
        let record = NonceRecord::new([0xA5; 32], 0x0102_0304_0506_0708);
        let bytes = record.to_bytes();
        assert_eq!(bytes.len(), NONCE_RECORD_BYTES);
        assert_eq!(&bytes[..32], &[0xA5; 32]);
        assert_eq!(&bytes[32..], &0x0102_0304_0506_0708u64.to_be_bytes());
        assert_eq!(NonceRecord::from_bytes(&bytes), Ok(record));
        assert!(matches!(
            NonceRecord::from_bytes(&bytes[..39]),
            Err(AccumulatorError::InvalidRecordLength { got: 39 })
        ));
    }

    #[test]
    fn insertion_order_does_not_change_canonical_set() {
        let records = [
            NonceRecord::new([2; 32], 7),
            NonceRecord::new([1; 32], 9),
            NonceRecord::new([1; 32], 3),
        ];
        let mut forward = AccumulatorState::new();
        forward.add_batch(&records).expect("batch");
        let mut backward = AccumulatorState::new();
        for record in records.iter().rev() {
            backward.add(*record).expect("add");
        }
        assert_eq!(forward.canonical_bytes(), backward.canonical_bytes());
    }

    #[test]
    fn spent_nonce_is_rejected() {
        let record = NonceRecord::new([7; 32], 1);
        let mut state = AccumulatorState::new();
        state.add(record).expect("add");
        assert_eq!(
            state.add(record),
            Err(AccumulatorError::NonceAlreadySpent { nonce: 1 })
        );
        assert_eq!(
            state.add_batch(&[NonceRecord::new([8; 32], 2), record]),
            Err(AccumulatorError::NonceAlreadySpent { nonce: 1 })
        );
        assert_eq!(state.len(), 1);
    }

    #[test]
    fn domain_messages_are_disjoint_and_fixed_size() {
        let root = [0x11; ACCUMULATOR_ROOT_BYTES];
        let message = non_membership_message(&root, &NonceRecord::new([3; 32], 4));
        assert_eq!(message.len(), 149);
        assert_eq!(&message[..4], PHAC_DOMAIN_TAG);
        assert_eq!(&message[4..13], NONMEMBER_SUBDOMAIN);
        let other = non_membership_message(
            &[0x22; ACCUMULATOR_ROOT_BYTES],
            &NonceRecord::new([3; 32], 4),
        );
        assert_ne!(message, other);
        assert_ne!(root_message(&[1, 2, 3]), slice_message(0, &[1, 2, 3]));
    }
}

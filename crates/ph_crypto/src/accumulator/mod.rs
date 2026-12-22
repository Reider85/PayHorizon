//! ECC-аккумулятор потраченных nonce (countereign), PH-S1-C04.
//!
//! # Схема (зафиксирована в `ADR-PH-0010-amendment-accumulator`)
//!
//! Состояние — канонически отсортированный набор записей `(sender || nonce_be)`.
//! Корень — 96-байтовая пороговая BLS-подпись комитета над
//! `PHAC || ROOT || canonical_set`. Non-membership proof — пороговая аттестация
//! над `PHAC || NONMEMBER || root || record`. Verify — одна проверка BLS-агрегата,
//! O(1) от размера набора (ARCHITECT §1, ADR-PH-0002 п.4).
//!
//! Повторная трата nonce отклоняется на стадии доказательства типизированной
//! ошибкой. Slice'ы с собственными корнями и чекпоинт (Merkle-корень slice'ов
//! и пороговая BLS-аттестация) — задел G4/G5 (ротация witness-набора, snapshot
//! несёт чекпоинт, а не историю); внедрение в протокол — Stage 3.
//!
//! # Детерминизм
//!
//! Ни в одном пути нет float, wall-clock или генератора случайности. Все сиды
//! и доли подписей внедряются вызывающим; wire-байты производит `blst`.

pub mod checkpoint;
pub mod error;
pub mod proof;
pub mod state;

pub use checkpoint::{
    checkpoint_share, merkle_slice_roots, prove_checkpoint, validate_slice_roots,
    verify_checkpoint, AccumulatorCheckpoint, SliceRoot, MAX_CHECKPOINT_BYTES,
    MAX_CHECKPOINT_SLICES, MIN_CHECKPOINT_BYTES, SLICE_ROOT_BYTES,
};
pub use error::AccumulatorError;
pub use proof::{
    attestation_share, prove_non_membership, root_share, slice_root, slice_share,
    verify_non_membership, AccumulatorCommittee, NonMembershipProof, NON_MEMBERSHIP_PROOF_BYTES,
};
pub use state::{
    checkpoint_message, committee_threshold, compute_root, non_membership_message, root_message,
    slice_message, validate_signer_indices, validate_signers, AccumulatorState, NonceRecord,
    ACCUMULATOR_ROOT_BYTES, CHECKPOINT_EPOCH_BYTES, CHECKPOINT_MESSAGE_BYTES, CHECKPOINT_SUBDOMAIN,
    MAX_COMMITTEE_SIZE, MERKLE_ROOT_BYTES, NONCE_RECORD_BYTES, NONMEMBER_SUBDOMAIN,
    PHAC_DOMAIN_TAG, ROOT_SUBDOMAIN, SLICE_SUBDOMAIN,
};

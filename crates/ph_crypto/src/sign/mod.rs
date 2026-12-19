//! Гибридный подписной контур L1 (PH-S1-C03, ADR-PH-0002 п.2/п.3, ТП-7).
//!
//! Активная реализация — ed25519: генерация из сида, подпись, детерминированное
//! 32-байтовое кодирование публичного ключа и чистая верификация. Слот `alg_id`
//! mirrors wire-format-v1 §3.3; гибрид `0x01` и остальные значения остаются
//! зарезервированными и дают типизированный reject. `SignatureScheme` плюс
//! `Composite<A, B>` — type-level задел ТРИЗ 40 без живой PQ-реализации
//! (полная миграция deferred по ROADMAP §7).

mod alg;
mod ed25519;
mod error;
mod scheme;
mod verify;

pub use alg::{
    AlgId, ALG_ID_APPLICATION_START, ALG_ID_ED25519, ALG_ID_HYBRID_ED25519_MLDSA,
    ALG_ID_RESERVED_END,
};
pub use ed25519::{
    verify as verify_ed25519, Ed25519KeyPair, ED25519_PUBLIC_KEY_BYTES, ED25519_SIGNATURE_BYTES,
};
pub use error::SignError;
#[cfg(feature = "pq-reserved")]
pub use scheme::MldsaSlot;
pub use scheme::{Composite, Ed25519Scheme, SignatureScheme};
pub use verify::{
    alg_id_from_wire_bytes, sign_transaction, verify_transaction, verify_transaction_bytes,
};

//! Идентичность агента: ed25519-ключи, подпись и верификация (ADR-PH-0002 п.2).
//!
//! Ключи принимаются только как фиксированный сид вызывающего: в контуре нет
//! RNG, wall-clock и float. Публичный ключ кодируется детерминированно — 32 байта
//! (wire-format-v1 §1 I-4: идентификатор агента не меняется при миграции подписей).

use core::fmt;

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};

use super::SignError;

/// Сжатый ed25519-публичный ключ (wire `sender: [u8; 32]`).
pub const ED25519_PUBLIC_KEY_BYTES: usize = 32;
/// Длина подписи для `alg_id = 0x00` (wire-format-v1 §3.3).
pub const ED25519_SIGNATURE_BYTES: usize = 64;

/// Детерминированная пара ключей из 32-байтового сида.
pub struct Ed25519KeyPair {
    secret: [u8; ED25519_PUBLIC_KEY_BYTES],
}

impl Ed25519KeyPair {
    #[must_use]
    pub fn from_seed(seed: &[u8; ED25519_PUBLIC_KEY_BYTES]) -> Self {
        Self { secret: *seed }
    }

    /// Детерминированное кодирование публичного ключа (32 байта).
    #[must_use]
    pub fn public_bytes(&self) -> [u8; ED25519_PUBLIC_KEY_BYTES] {
        signing_key(&self.secret).verifying_key().to_bytes()
    }

    /// Подпись 32-байтового `tx_id` (wire-format-v1 §3.6).
    #[must_use]
    pub fn sign(&self, message: &[u8]) -> [u8; ED25519_SIGNATURE_BYTES] {
        signing_key(&self.secret).sign(message).to_bytes()
    }
}

impl fmt::Debug for Ed25519KeyPair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ed25519KeyPair")
            .field("public_key", &self.public_bytes())
            .finish_non_exhaustive()
    }
}

fn signing_key(seed: &[u8; ED25519_PUBLIC_KEY_BYTES]) -> SigningKey {
    SigningKey::from_bytes(seed)
}

/// Чистая проверка: произвольные байты дают типизированную ошибку, never panic.
pub fn verify(
    public_key: &[u8; ED25519_PUBLIC_KEY_BYTES],
    message: &[u8],
    signature: &[u8],
) -> Result<(), SignError> {
    let verifying_key =
        VerifyingKey::from_bytes(public_key).map_err(|_| SignError::InvalidPublicKey)?;
    let parsed = Signature::from_slice(signature).map_err(|_| {
        if signature.len() == ED25519_SIGNATURE_BYTES {
            SignError::InvalidSignature
        } else {
            SignError::WrongSignatureLen {
                got: signature.len(),
                expected: ED25519_SIGNATURE_BYTES,
            }
        }
    })?;
    verifying_key
        .verify(message, &parsed)
        .map_err(|_| SignError::InvalidSignature)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(seed_byte: u8) -> Ed25519KeyPair {
        let mut seed = [0u8; 32];
        seed[0] = seed_byte;
        Ed25519KeyPair::from_seed(&seed)
    }

    #[test]
    fn round_trip_and_deterministic_encoding() {
        let first = key(7);
        let second = key(7);
        assert_eq!(first.public_bytes(), second.public_bytes());
        assert_eq!(first.public_bytes().len(), ED25519_PUBLIC_KEY_BYTES);

        let signature = first.sign(b"PHX1: tx_id");
        assert_eq!(signature.len(), ED25519_SIGNATURE_BYTES);
        assert_eq!(signature, second.sign(b"PHX1: tx_id"));
        assert!(verify(&first.public_bytes(), b"PHX1: tx_id", &signature).is_ok());
        assert!(verify(&first.public_bytes(), b"PHX1: other", &signature).is_err());
        assert!(verify(&key(8).public_bytes(), b"PHX1: tx_id", &signature).is_err());
    }

    #[test]
    fn malformed_signature_is_typed_error() {
        let public = key(7).public_bytes();
        assert_eq!(
            verify(&public, b"msg", &[0u8; 63]),
            Err(SignError::WrongSignatureLen {
                got: 63,
                expected: 64
            })
        );
        assert_eq!(
            verify(&public, b"msg", &[0u8; 64]),
            Err(SignError::InvalidSignature)
        );
    }

    #[test]
    fn debug_does_not_expose_secret() {
        let rendered = format!("{:?}", key(7));
        assert!(!rendered.contains("secret"));
        assert!(rendered.contains("public_key"));
    }
}

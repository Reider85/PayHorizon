//! Типизированные ошибки подписного контура — никогда не panic (PH-S1-C03, PH-S1-S05).

use core::fmt;

use ph_chain::WireError;

use super::AlgId;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SignError {
    /// Незнакомый байт `alg_id` (не описан в wire-формате v1 §3.3).
    InvalidAlgId(u8),
    /// Слот описан в wire-формате, но реализации нет (например, гибрид `0x01`).
    UnimplementedAlgId(AlgId),
    /// 32 байта не дают корректного ed25519-ключа.
    InvalidPublicKey,
    /// Подпись не прошла проверку.
    InvalidSignature,
    /// Длина подписи не совпадает с ожидаемой для слота.
    WrongSignatureLen { got: usize, expected: usize },
    /// Длина сида не равна 32 байтам.
    InvalidSeedLen { got: usize },
    /// Некорректная length-prefixed композиция (ТРИЗ 40).
    MalformedComposite,
    /// Ошибка эталонного декодера wire-формата (`ph_chain`).
    Wire(WireError),
}

impl fmt::Display for SignError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAlgId(value) => write!(f, "unknown alg_id 0x{value:02X}"),
            Self::UnimplementedAlgId(alg) => {
                write!(f, "alg_id {alg} is reserved and not implemented")
            }
            Self::InvalidPublicKey => f.write_str("invalid ed25519 public key"),
            Self::InvalidSignature => f.write_str("invalid ed25519 signature"),
            Self::WrongSignatureLen { got, expected } => {
                write!(f, "signature length {got} != {expected}")
            }
            Self::InvalidSeedLen { got } => write!(f, "ed25519 seed length {got} != 32"),
            Self::MalformedComposite => f.write_str("malformed composite signature"),
            Self::Wire(error) => write!(f, "wire format: {error}"),
        }
    }
}

impl std::error::Error for SignError {}

impl From<WireError> for SignError {
    fn from(error: WireError) -> Self {
        Self::Wire(error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_typed_and_displayable() {
        assert_eq!(
            SignError::WrongSignatureLen {
                got: 63,
                expected: 64
            }
            .to_string(),
            "signature length 63 != 64"
        );
        assert_ne!(SignError::InvalidPublicKey, SignError::InvalidSignature);
    }
}

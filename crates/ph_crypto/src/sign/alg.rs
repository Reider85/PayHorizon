//! Слот алгоритма подписи `alg_id` строго по wire-формату v1 §3.3 (ADR-PH-0002 п.3).
//!
//! Замороженный `ph_chain::AlgId` содержит только активный Ed25519. Здесь
//! моделируются все значения таблицы §3.3, чтобы зарезервированные слоты давали
//! типизированный reject, а не «пропуск». Сериализация не дублируется.

use core::fmt;

use ph_chain::{AlgId as WireAlgId, WireError};

/// `0x00` — активный Ed25519 (wire-format-v1 §3.3).
pub const ALG_ID_ED25519: u8 = 0x00;
/// `0x01` — зарезервированный гибрид ed25519 + ML-DSA-65.
pub const ALG_ID_HYBRID_ED25519_MLDSA: u8 = 0x01;
/// `0x02..=0x7F` — зарезервировано ядром.
pub const ALG_ID_RESERVED_END: u8 = 0x7F;
/// `0x80..=0xFF` — прикладные алгоритмы.
pub const ALG_ID_APPLICATION_START: u8 = 0x80;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlgId {
    Ed25519,
    /// Зарезервирован: гибрид ed25519 + ML-DSA-65 (deferred, ROADMAP §7).
    HybridEd25519Mldsa,
    /// `0x02..=0x7F`, исходный байт сохранён для диагностики.
    Reserved(u8),
    /// `0x80..=0xFF`, исходный байт сохранён для диагностики.
    Application(u8),
}

impl AlgId {
    /// Числовой код из таблицы wire-format-v1 §3.3.
    #[must_use]
    pub const fn code(self) -> u8 {
        match self {
            Self::Ed25519 => ALG_ID_ED25519,
            Self::HybridEd25519Mldsa => ALG_ID_HYBRID_ED25519_MLDSA,
            Self::Reserved(value) | Self::Application(value) => value,
        }
    }

    /// Реализован в v1 только `0x00`.
    #[must_use]
    pub const fn is_implemented(self) -> bool {
        matches!(self, Self::Ed25519)
    }
}

impl TryFrom<u8> for AlgId {
    type Error = WireError;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            ALG_ID_ED25519 => Ok(Self::Ed25519),
            ALG_ID_HYBRID_ED25519_MLDSA => Ok(Self::HybridEd25519Mldsa),
            0x02..=ALG_ID_RESERVED_END => Ok(Self::Reserved(value)),
            ALG_ID_APPLICATION_START..=0xFF => Ok(Self::Application(value)),
        }
    }
}

impl From<WireAlgId> for AlgId {
    fn from(value: WireAlgId) -> Self {
        match value {
            WireAlgId::Ed25519 => Self::Ed25519,
        }
    }
}

impl TryFrom<AlgId> for WireAlgId {
    type Error = WireError;

    fn try_from(value: AlgId) -> Result<Self, Self::Error> {
        match value {
            AlgId::Ed25519 => Ok(Self::Ed25519),
            other => Err(WireError::InvalidAlgId(other.code())),
        }
    }
}

impl fmt::Display for AlgId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Ed25519 => f.write_str("ed25519"),
            Self::HybridEd25519Mldsa => f.write_str("ed25519+ml-dsa-65 (reserved)"),
            Self::Reserved(value) => write!(f, "reserved 0x{value:02X}"),
            Self::Application(value) => write!(f, "application 0x{value:02X}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_wire_table_ranges_are_modeled() {
        assert_eq!(AlgId::try_from(0x00).unwrap(), AlgId::Ed25519);
        assert_eq!(AlgId::try_from(0x01).unwrap(), AlgId::HybridEd25519Mldsa);
        assert_eq!(AlgId::try_from(0x7F).unwrap(), AlgId::Reserved(0x7F));
        assert_eq!(AlgId::try_from(0x80).unwrap(), AlgId::Application(0x80));
        assert_eq!(AlgId::try_from(0xFF).unwrap(), AlgId::Application(0xFF));
    }

    #[test]
    fn only_ed25519_is_implemented_and_maps_to_wire() {
        assert!(AlgId::Ed25519.is_implemented());
        assert!(!AlgId::HybridEd25519Mldsa.is_implemented());
        assert_eq!(
            WireAlgId::try_from(AlgId::Ed25519).unwrap(),
            WireAlgId::Ed25519
        );
        assert_eq!(
            WireAlgId::try_from(AlgId::HybridEd25519Mldsa),
            Err(WireError::InvalidAlgId(0x01))
        );
    }

    #[test]
    fn code_round_trips_for_every_byte() {
        for value in 0x00u8..=0xFF {
            let alg = AlgId::try_from(value).expect("all bytes are mapped");
            assert_eq!(alg.code(), value);
        }
    }
}

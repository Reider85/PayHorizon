use core::fmt;

/// Ошибки кодирования/декодирования wire-формата v1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireError {
    UnexpectedDomain,
    UnsupportedVersion(u16),
    InvalidCommitteeClass(u8),
    InvalidAlgId(u8),
    InvalidBeaconSource(u8),
    InvalidSignatureLen(u8, usize),
    DuplicateExtensionTag(u16),
    NonCanonicalExtension,
    NonCanonical,
    ReservedFieldNonZero(&'static str),
    PayloadTooLarge(u32),
    LengthTooLarge(usize),
    Truncated,
    TrailingBytes,
}

impl fmt::Display for WireError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedDomain => f.write_str("неверный domain-тег"),
            Self::UnsupportedVersion(v) => write!(f, "неподдерживаемая версия формата: {v}"),
            Self::InvalidCommitteeClass(v) => write!(f, "неизвестный класс комитета: {v}"),
            Self::InvalidAlgId(v) => write!(f, "неизвестный alg_id: {v}"),
            Self::InvalidBeaconSource(v) => write!(f, "неизвестный beacon_source: {v}"),
            Self::InvalidSignatureLen(a, n) => {
                write!(f, "неверная длина подписи для alg_id={a}: {n}")
            }
            Self::DuplicateExtensionTag(t) => write!(f, "дублирующий тэг расширения: {t}"),
            Self::NonCanonicalExtension => f.write_str("расширения не отсортированы по тэгу"),
            Self::NonCanonical => f.write_str("неканоничная кодировка"),
            Self::ReservedFieldNonZero(name) => {
                write!(f, "зарезервированное поле {name} не равно нулю")
            }
            Self::PayloadTooLarge(n) => write!(f, "payload слишком большой: {n}"),
            Self::LengthTooLarge(n) => write!(f, "длина не помещается в length-префикс: {n}"),
            Self::Truncated => f.write_str("обрезанные байты"),
            Self::TrailingBytes => f.write_str("лишние байты в конце"),
        }
    }
}

impl std::error::Error for WireError {}

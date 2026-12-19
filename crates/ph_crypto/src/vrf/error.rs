use core::fmt;

/// Типизированные ошибки ECVRF — никогда не panic (PH-S1-C02, инвариант PH-S1-S05).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EcvrfError {
    InvalidKey,
    InvalidProof,
    WrongProofLength { got: usize },
}

impl fmt::Display for EcvrfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKey => f.write_str("invalid ECVRF public key"),
            Self::InvalidProof => f.write_str("invalid ECVRF proof"),
            Self::WrongProofLength { got } => write!(f, "ECVRF proof length {got} != 80"),
        }
    }
}

impl std::error::Error for EcvrfError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_typed_and_displayable() {
        assert_eq!(
            EcvrfError::WrongProofLength { got: 79 }.to_string(),
            "ECVRF proof length 79 != 80"
        );
        assert_ne!(EcvrfError::InvalidKey, EcvrfError::InvalidProof);
    }
}

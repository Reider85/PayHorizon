//! Коэффициенты Лагранжа в точке 0 для интерполяции пороговой подписи.
//!
//! λ_i = Π_{j≠i} x_j / (x_j − x_i), где x_i — номер участника (1-based).
//! Все вычисления в поле `Fr` кривой BLS12-381, без float и случайности.

use std::collections::BTreeSet;

use bls12_381::Scalar;

use super::{CommitteeConfig, ThresholdError};

/// Коэффициенты для ровно `t` различных номеров участников.
pub fn lagrange_coefficients(
    config: CommitteeConfig,
    indices: &[u32],
) -> Result<Vec<Scalar>, ThresholdError> {
    if indices.len() != config.t {
        return Err(ThresholdError::InsufficientShares {
            got: indices.len(),
            needed: config.t,
        });
    }

    let mut seen = BTreeSet::new();
    for &index in indices {
        if index == 0 || index as usize > config.n {
            return Err(ThresholdError::InvalidIndex { index, n: config.n });
        }
        if !seen.insert(index) {
            return Err(ThresholdError::DuplicateShare { index });
        }
    }

    let points: Vec<Scalar> = indices
        .iter()
        .map(|&i| Scalar::from(u64::from(i)))
        .collect();
    let mut coefficients = Vec::with_capacity(points.len());

    for (i, xi) in points.iter().enumerate() {
        let mut lambda = Scalar::one();
        for (j, xj) in points.iter().enumerate() {
            if i == j {
                continue;
            }
            let denominator = Option::<Scalar>::from((xj - xi).invert())
                .ok_or(ThresholdError::InvalidScalar { index: indices[i] })?;
            lambda *= xj * denominator;
        }
        coefficients.push(lambda);
    }

    Ok(coefficients)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coefficients_sum_to_one() {
        let config = CommitteeConfig::normal();
        let indices: Vec<u32> = (1..=config.t as u32).collect();
        let lambdas = lagrange_coefficients(config, &indices).expect("lagrange");
        let sum = lambdas
            .iter()
            .fold(Scalar::zero(), |acc, value| acc + value);
        assert_eq!(sum, Scalar::one());
    }

    #[test]
    fn rejects_duplicates_bad_indices_and_wrong_count() {
        let config = CommitteeConfig::normal();
        let duplicates = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 10];
        assert!(lagrange_coefficients(config, &duplicates).is_err());
        let out_of_range = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 17];
        assert!(lagrange_coefficients(config, &out_of_range).is_err());
        assert!(lagrange_coefficients(config, &[1, 2, 3]).is_err());
    }
}

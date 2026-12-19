//! Gennaro-style DKG с Фельдмановскими коммитментами (PH-S1-C01, п.1).
//!
//! Каждый участник вносит полином степени `t-1`, публикует коммитменты в G1 и
//! рассылает доли всем участникам. Получатель проверяет долю по коммитментам;
//! итоговая доля — сумма принятых долей, мастер-ключ — сумма константных
//! коммитментов. Энтропия приходит только через `seed` вызывающего.

use std::collections::BTreeSet;

use bls12_381::{G1Affine, G1Projective, Scalar};
use sha2::{Digest, Sha256};

use super::{
    expand_scalar, scalar_from_be, scalar_to_be, CommitteeConfig, SecretShare, ThresholdError,
};

/// Сжатый коммитмент в G1 (`blst`/`bls12_381` совместимы побайтово).
pub const COMMITMENT_BYTES: usize = 48;
/// Канонический big-endian скаляр `blst`.
pub const SHARE_BYTES: usize = 32;

const COEFFICIENT_DOMAIN: &[u8] = b"PH-DKG-COEFF-v1";

/// Вклад одного участника DKG: коммитменты и доли для всех `n` получателей.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Contribution {
    pub sender: u32,
    pub commitments: Vec<[u8; COMMITMENT_BYTES]>,
    /// `shares[recipient - 1]` — доля для участника `recipient`.
    pub shares: Vec<[u8; SHARE_BYTES]>,
}

/// Проверка номера участника.
fn check_index(index: u32, config: CommitteeConfig) -> Result<(), ThresholdError> {
    if index == 0 || index as usize > config.n {
        return Err(ThresholdError::InvalidIndex { index, n: config.n });
    }
    Ok(())
}

/// Полином `f(x) = Σ a_k x^k` в точке `x` (схема Горнера).
fn evaluate(coefficients: &[Scalar], x: Scalar) -> Scalar {
    let mut acc = Scalar::zero();
    for coefficient in coefficients.iter().rev() {
        acc = acc * x + coefficient;
    }
    acc
}

/// Создать вклад участника без доверенного дилера.
pub fn generate_contribution(
    config: CommitteeConfig,
    sender: u32,
    seed: &[u8; 32],
) -> Result<Contribution, ThresholdError> {
    check_index(sender, config)?;

    let coefficients: Vec<Scalar> = (0..config.t)
        .map(|degree| expand_scalar(seed, COEFFICIENT_DOMAIN, degree as u32))
        .collect();

    let commitments = coefficients
        .iter()
        .map(|coefficient| {
            let point: G1Affine = (G1Projective::generator() * coefficient).into();
            point.to_compressed()
        })
        .collect();

    let shares = (1..=config.n)
        .map(|recipient| scalar_to_be(&evaluate(&coefficients, Scalar::from(recipient as u64))))
        .collect();

    Ok(Contribution {
        sender,
        commitments,
        shares,
    })
}

/// Проверить долю `share` от `contribution.sender` для `recipient` по коммитментам:
/// `g^{share} == Π C_k^{recipient^k}`.
pub fn verify_share(
    config: CommitteeConfig,
    contribution: &Contribution,
    recipient: u32,
    share: &[u8; SHARE_BYTES],
) -> Result<(), ThresholdError> {
    check_index(contribution.sender, config)?;
    check_index(recipient, config)?;

    if contribution.commitments.len() != config.t || contribution.shares.len() != config.n {
        return Err(ThresholdError::InvalidCommitment {
            sender: contribution.sender,
        });
    }

    let share_scalar =
        scalar_from_be(share).ok_or(ThresholdError::InvalidScalar { index: recipient })?;
    let x = Scalar::from(u64::from(recipient));

    // expected = g^{share} · Π C_k^{-x^k}; валидная доля даёт точку в бесконечности.
    let mut expected = G1Projective::generator() * share_scalar;
    let mut power = Scalar::one();
    for encoded in &contribution.commitments {
        let point = G1Affine::from_compressed(encoded);
        if !bool::from(point.is_some()) {
            return Err(ThresholdError::InvalidCommitment {
                sender: contribution.sender,
            });
        }
        expected -= G1Projective::from(point.unwrap()) * power;
        power *= x;
    }

    if bool::from(expected.is_identity()) {
        Ok(())
    } else {
        Err(ThresholdError::InvalidShare {
            sender: contribution.sender,
            recipient,
        })
    }
}

/// Батч-проверка всех долей одного вклада (Fiat–Shamir-коэффициенты из
/// хеша коммитментов). Стоимость — `t+1` умножений в G1 вместо `n·t`
/// и `n·t` декомпрессий точек: это делает DKG пригодным для debug/CI.
pub fn verify_all_shares(
    config: CommitteeConfig,
    contributions: &[Contribution],
) -> Result<(), ThresholdError> {
    for contribution in contributions {
        check_index(contribution.sender, config)?;
        if contribution.commitments.len() != config.t || contribution.shares.len() != config.n {
            return Err(ThresholdError::InvalidCommitment {
                sender: contribution.sender,
            });
        }

        let mut hasher = Sha256::new();
        hasher.update(contribution.sender.to_be_bytes());
        for commitment in &contribution.commitments {
            hasher.update(commitment);
        }
        let digest = hasher.finalize();
        let mut seed = [0u8; 32];
        seed.copy_from_slice(&digest);

        let mut points = Vec::with_capacity(config.t);
        for commitment in &contribution.commitments {
            let point = G1Affine::from_compressed(commitment);
            if !bool::from(point.is_some()) {
                return Err(ThresholdError::InvalidCommitment {
                    sender: contribution.sender,
                });
            }
            points.push(G1Projective::from(point.unwrap()));
        }

        // lhs = g^{Σ r_i s_i}; rhs = Π C_k^{Σ r_i i^k}.
        let mut lhs_exponent = Scalar::zero();
        let mut rhs_exponents = vec![Scalar::zero(); config.t];
        for (recipient, encoded) in contribution.shares.iter().enumerate() {
            let index = recipient as u32 + 1;
            let share = scalar_from_be(encoded).ok_or(ThresholdError::InvalidScalar { index })?;
            let weight = expand_scalar(&seed, b"PH-DKG-BATCH-v1", index);
            lhs_exponent += weight * share;

            let x = Scalar::from(u64::from(index));
            let mut power = Scalar::one();
            for exponent in rhs_exponents.iter_mut() {
                *exponent += weight * power;
                power *= x;
            }
        }

        let lhs = G1Projective::generator() * lhs_exponent;
        let mut rhs = G1Projective::identity();
        for (point, exponent) in points.iter().zip(rhs_exponents.iter()) {
            rhs += *point * exponent;
        }
        if lhs != rhs {
            return Err(ThresholdError::InvalidShare {
                sender: contribution.sender,
                recipient: 0,
            });
        }
    }
    Ok(())
}

/// Собрать все `n` секретных долей сразу с батч-проверкой вкладов.
pub fn combine_all_shares(
    config: CommitteeConfig,
    contributions: &[Contribution],
) -> Result<Vec<SecretShare>, ThresholdError> {
    if contributions.len() != config.n {
        return Err(ThresholdError::InsufficientShares {
            got: contributions.len(),
            needed: config.n,
        });
    }
    let mut senders = BTreeSet::new();
    for contribution in contributions {
        check_index(contribution.sender, config)?;
        if !senders.insert(contribution.sender) {
            return Err(ThresholdError::DuplicateShare {
                index: contribution.sender,
            });
        }
    }
    verify_all_shares(config, contributions)?;

    (1..=config.n)
        .map(|recipient| {
            let mut total = Scalar::zero();
            for contribution in contributions {
                total += scalar_from_be(&contribution.shares[recipient - 1]).ok_or(
                    ThresholdError::InvalidScalar {
                        index: recipient as u32,
                    },
                )?;
            }
            SecretShare::new(recipient as u32, scalar_to_be(&total))
        })
        .collect()
}

/// Собрать итоговую секретную долю участника из вкладов всех `n` дилеров.
pub fn combine_shares(
    config: CommitteeConfig,
    recipient: u32,
    contributions: &[Contribution],
) -> Result<SecretShare, ThresholdError> {
    check_index(recipient, config)?;
    if contributions.len() != config.n {
        return Err(ThresholdError::InsufficientShares {
            got: contributions.len(),
            needed: config.n,
        });
    }

    let mut senders = BTreeSet::new();
    let mut total = Scalar::zero();

    for contribution in contributions {
        check_index(contribution.sender, config)?;
        if !senders.insert(contribution.sender) {
            return Err(ThresholdError::DuplicateShare {
                index: contribution.sender,
            });
        }
        let share = contribution.shares.get(recipient as usize - 1).ok_or(
            ThresholdError::InvalidShare {
                sender: contribution.sender,
                recipient,
            },
        )?;
        verify_share(config, contribution, recipient, share)?;
        total += scalar_from_be(share).ok_or(ThresholdError::InvalidScalar { index: recipient })?;
    }

    SecretShare::new(recipient, scalar_to_be(&total))
}

/// Мастер-публичный ключ комитета `Y = Π C_{p,0}` (48 байт G1).
pub fn master_public_key(
    config: CommitteeConfig,
    contributions: &[Contribution],
) -> Result<[u8; COMMITMENT_BYTES], ThresholdError> {
    if contributions.len() != config.n {
        return Err(ThresholdError::InsufficientShares {
            got: contributions.len(),
            needed: config.n,
        });
    }

    let mut master = G1Projective::identity();
    for contribution in contributions {
        let commitment =
            contribution
                .commitments
                .first()
                .ok_or(ThresholdError::InvalidCommitment {
                    sender: contribution.sender,
                })?;
        let point = G1Affine::from_compressed(commitment);
        if !bool::from(point.is_some()) {
            return Err(ThresholdError::InvalidCommitment {
                sender: contribution.sender,
            });
        }
        master += G1Projective::from(point.unwrap());
    }

    let encoded: [u8; COMMITMENT_BYTES] = G1Affine::from(master).to_compressed();
    blst::min_pk::PublicKey::from_bytes(&encoded)
        .map_err(|_| ThresholdError::Bls(crate::BlsError::InvalidKey))?;
    Ok(encoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn contributions(config: CommitteeConfig) -> Vec<Contribution> {
        (1..=config.n)
            .map(|sender| {
                let mut seed = [0u8; 32];
                seed[0] = sender as u8;
                seed[1] = (sender >> 8) as u8;
                generate_contribution(config, sender as u32, &seed).expect("contribution")
            })
            .collect()
    }

    #[test]
    fn dkg_accepts_valid_shares_and_rejects_tampered() {
        let config = CommitteeConfig::normal();
        let all = contributions(config);
        let recipient = 3;
        let share = all[0].shares[recipient as usize - 1];
        assert!(verify_share(config, &all[0], recipient, &share).is_ok());

        let mut tampered = share;
        tampered[31] ^= 0x01;
        assert!(verify_share(config, &all[0], recipient, &tampered).is_err());
    }

    #[test]
    fn batch_check_accepts_valid_and_rejects_tampered() {
        let config = CommitteeConfig::normal();
        let mut all = contributions(config);
        assert!(verify_all_shares(config, &all).is_ok());
        all[0].shares[2][10] ^= 0x20;
        assert!(verify_all_shares(config, &all).is_err());
    }

    #[test]
    fn combines_shares_and_derives_master_key() {
        let config = CommitteeConfig::normal();
        let all = contributions(config);
        let share = combine_shares(config, 5, &all).expect("share");
        assert_eq!(share.index, 5);
        let master = master_public_key(config, &all).expect("master key");
        assert_eq!(master.len(), COMMITMENT_BYTES);
    }
}

//! `SignatureScheme` и задел ТРИЗ 40 «композит» (PH-S1-C03 п.2/п.4).
//!
//! Сигнатура трейта оперирует непрозрачными байтами ключей и подписей, поэтому
//! добавление ML-DSA в будущем не меняет форматы вызовов: достаточно новой
//! реализации трейта и нового `alg_id` через ADR. Живой PQ-код в v1 отсутствует.

use core::marker::PhantomData;

use super::{ed25519, AlgId, Ed25519KeyPair, SignError};

/// Контракт одного подписного слота. Валидационные пути только чистые.
pub trait SignatureScheme {
    const ALG_ID: AlgId;

    fn sign(seed: &[u8], message: &[u8]) -> Result<Vec<u8>, SignError>;

    fn verify(public_key: &[u8], message: &[u8], signature: &[u8]) -> Result<(), SignError>;
}

/// Активная реализация `alg_id = 0x00`.
pub struct Ed25519Scheme;

impl SignatureScheme for Ed25519Scheme {
    const ALG_ID: AlgId = AlgId::Ed25519;

    fn sign(seed: &[u8], message: &[u8]) -> Result<Vec<u8>, SignError> {
        let seed: &[u8; ed25519::ED25519_PUBLIC_KEY_BYTES] = seed
            .try_into()
            .map_err(|_| SignError::InvalidSeedLen { got: seed.len() })?;
        Ok(Ed25519KeyPair::from_seed(seed).sign(message).to_vec())
    }

    fn verify(public_key: &[u8], message: &[u8], signature: &[u8]) -> Result<(), SignError> {
        let key: &[u8; ed25519::ED25519_PUBLIC_KEY_BYTES] = public_key
            .try_into()
            .map_err(|_| SignError::InvalidPublicKey)?;
        ed25519::verify(key, message, signature)
    }
}

/// Разбор `u16 BE`-префиксного фрагмента; без паник на любом вводе.
fn take_prefixed(input: &[u8]) -> Result<(&[u8], &[u8]), SignError> {
    if input.len() < 2 {
        return Err(SignError::MalformedComposite);
    }
    let len = u16::from_be_bytes([input[0], input[1]]) as usize;
    let rest = &input[2..];
    if rest.len() < len {
        return Err(SignError::MalformedComposite);
    }
    Ok((&rest[..len], &rest[len..]))
}

fn push_prefixed(target: &mut Vec<u8>, value: &[u8]) -> Result<(), SignError> {
    let len = u16::try_from(value.len()).map_err(|_| SignError::MalformedComposite)?;
    target.extend_from_slice(&len.to_be_bytes());
    target.extend_from_slice(value);
    Ok(())
}

/// Композит двух схем: обе компоненты обязаны принять подпись (ТРИЗ 40).
///
/// Публичный ключ и подпись — последовательности `u16 BE`-length-prefixed
/// фрагментов по одному на компоненту. Сид likewise: по фрагменту на компоненту.
pub struct Composite<A, B>(PhantomData<(A, B)>);

impl<A: SignatureScheme, B: SignatureScheme> SignatureScheme for Composite<A, B> {
    const ALG_ID: AlgId = AlgId::HybridEd25519Mldsa;

    fn sign(seed: &[u8], message: &[u8]) -> Result<Vec<u8>, SignError> {
        let (seed_a, rest) = take_prefixed(seed)?;
        let (seed_b, tail) = take_prefixed(rest)?;
        if !tail.is_empty() {
            return Err(SignError::MalformedComposite);
        }
        let sig_a = A::sign(seed_a, message)?;
        let sig_b = B::sign(seed_b, message)?;
        let mut out = Vec::with_capacity(sig_a.len() + sig_b.len() + 4);
        push_prefixed(&mut out, &sig_a)?;
        push_prefixed(&mut out, &sig_b)?;
        Ok(out)
    }

    fn verify(public_key: &[u8], message: &[u8], signature: &[u8]) -> Result<(), SignError> {
        let (key_a, rest) = take_prefixed(public_key)?;
        let (key_b, key_tail) = take_prefixed(rest)?;
        let (sig_a, rest) = take_prefixed(signature)?;
        let (sig_b, sig_tail) = take_prefixed(rest)?;
        if !key_tail.is_empty() || !sig_tail.is_empty() {
            return Err(SignError::MalformedComposite);
        }
        A::verify(key_a, message, sig_a)?;
        B::verify(key_b, message, sig_b)
    }
}

/// Заглушка зарезервированного слота `0x01`: типаж есть, живой ML-DSA — нет.
/// Включается только feature `pq-reserved` (ROADMAP §7).
#[cfg(feature = "pq-reserved")]
pub struct MldsaSlot;

#[cfg(feature = "pq-reserved")]
impl SignatureScheme for MldsaSlot {
    const ALG_ID: AlgId = AlgId::HybridEd25519Mldsa;

    fn sign(_seed: &[u8], _message: &[u8]) -> Result<Vec<u8>, SignError> {
        Err(SignError::UnimplementedAlgId(Self::ALG_ID))
    }

    fn verify(_public_key: &[u8], _message: &[u8], _signature: &[u8]) -> Result<(), SignError> {
        Err(SignError::UnimplementedAlgId(Self::ALG_ID))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seed(byte: u8) -> [u8; 32] {
        let mut value = [0u8; 32];
        value[0] = byte;
        value
    }

    #[test]
    fn ed25519_scheme_round_trip() {
        let material = seed(3);
        let signature = Ed25519Scheme::sign(&material, b"msg").expect("sign");
        assert_eq!(signature.len(), ed25519::ED25519_SIGNATURE_BYTES);
        let key = Ed25519KeyPair::from_seed(&material).public_bytes();
        assert!(Ed25519Scheme::verify(&key, b"msg", &signature).is_ok());
        assert!(Ed25519Scheme::verify(&key, b"other", &signature).is_err());
    }

    #[test]
    fn ed25519_scheme_rejects_wrong_lengths_without_panic() {
        assert_eq!(
            Ed25519Scheme::sign(&[0u8; 31], b"msg"),
            Err(SignError::InvalidSeedLen { got: 31 })
        );
        assert_eq!(
            Ed25519Scheme::verify(&[0u8; 31], b"msg", &[0u8; 64]),
            Err(SignError::InvalidPublicKey)
        );
    }

    #[test]
    fn composite_requires_every_component() {
        let seed_a = seed(5);
        let seed_b = seed(9);
        let mut composite_seed = Vec::new();
        push_prefixed(&mut composite_seed, &seed_a).expect("prefix");
        push_prefixed(&mut composite_seed, &seed_b).expect("prefix");

        let signature = <Composite<Ed25519Scheme, Ed25519Scheme>>::sign(&composite_seed, b"msg")
            .expect("composite sign");
        let mut public = Vec::new();
        push_prefixed(
            &mut public,
            &Ed25519KeyPair::from_seed(&seed_a).public_bytes(),
        )
        .expect("prefix");
        push_prefixed(
            &mut public,
            &Ed25519KeyPair::from_seed(&seed_b).public_bytes(),
        )
        .expect("prefix");

        assert!(
            <Composite<Ed25519Scheme, Ed25519Scheme>>::verify(&public, b"msg", &signature).is_ok()
        );
        assert!(
            <Composite<Ed25519Scheme, Ed25519Scheme>>::verify(&public, b"other", &signature)
                .is_err()
        );

        let mut broken = signature.clone();
        broken[0] ^= 0xFF;
        assert!(
            <Composite<Ed25519Scheme, Ed25519Scheme>>::verify(&public, b"msg", &broken).is_err()
        );
    }

    #[test]
    fn composite_rejects_malformed_fragments() {
        assert_eq!(
            <Composite<Ed25519Scheme, Ed25519Scheme>>::verify(&[0u8; 1], b"msg", &[0u8; 1]),
            Err(SignError::MalformedComposite)
        );
        assert_eq!(
            <Composite<Ed25519Scheme, Ed25519Scheme>>::verify(
                &[0u8, 1, 0xAA],
                b"msg",
                &[0u8, 0, 0, 0]
            ),
            Err(SignError::MalformedComposite)
        );
    }

    #[cfg(feature = "pq-reserved")]
    #[test]
    fn mldsa_slot_is_reserved_not_live() {
        assert_eq!(
            MldsaSlot::sign(b"anything", b"msg"),
            Err(SignError::UnimplementedAlgId(AlgId::HybridEd25519Mldsa))
        );
        assert_eq!(
            MldsaSlot::verify(b"anything", b"msg", b"anything"),
            Err(SignError::UnimplementedAlgId(AlgId::HybridEd25519Mldsa))
        );
    }
}

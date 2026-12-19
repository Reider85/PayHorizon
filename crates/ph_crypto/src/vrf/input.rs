//! Доменно-разделенный вход ECVRF (ADR-PH-0010-amendment-vrf, PH-S1-C02 п.5).
//!
//! `alpha = PHV1 || tx_id[32] || beacon_round_be[8]`. Домен исключает
//! cross-protocol replay; `tx_id` уже является `H(tx)` из wire-формата PHX1.

/// Домен ECVRF-входа (ASCII `PHV1`), отделен от PHX1/PHW1/PHB1.
pub const PHV1_DOMAIN_TAG: &[u8; 4] = b"PHV1";
/// `PHV1`(4) + `tx_id`(32) + `beacon_round`(8).
pub const VRF_INPUT_BYTES: usize = 44;

const TX_ID_BYTES: usize = 32;
const ROUND_BYTES: usize = 8;

/// Чистый детерминированный конструктор входной строки VRF.
///
/// ARCHITECT §1/§3 L3, wire-format-v1 §2.2/§4.3: формат фиксирован, чтобы
/// свидетели Stage 2 и проверяющие не собирали alpha по-разному.
pub fn vrf_input(tx_id: &[u8; TX_ID_BYTES], beacon_round: u64) -> [u8; VRF_INPUT_BYTES] {
    let mut alpha = [0u8; VRF_INPUT_BYTES];
    alpha[..PHV1_DOMAIN_TAG.len()].copy_from_slice(PHV1_DOMAIN_TAG);
    alpha[4..4 + TX_ID_BYTES].copy_from_slice(tx_id);
    alpha[VRF_INPUT_BYTES - ROUND_BYTES..].copy_from_slice(&beacon_round.to_be_bytes());
    alpha
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn input_is_domain_tagged_and_big_endian() {
        let tx_id = [0xABu8; 32];
        let alpha = vrf_input(&tx_id, 0x0102_0304_0506_0708);
        assert_eq!(&alpha[..4], PHV1_DOMAIN_TAG);
        assert_eq!(&alpha[4..36], &tx_id);
        assert_eq!(&alpha[36..], &0x0102_0304_0506_0708u64.to_be_bytes());
    }

    #[test]
    fn different_rounds_produce_different_input() {
        let tx_id = [7u8; 32];
        assert_ne!(vrf_input(&tx_id, 1), vrf_input(&tx_id, 2));
    }
}

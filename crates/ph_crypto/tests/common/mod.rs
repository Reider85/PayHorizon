//! Общая фикстура интеграционных тестов пороговой BLS (PH-S1-C01).
//! Все ключи детерминированы из фиксированных сидов — живых ключей нет.

use ph_crypto::threshold::{
    combine_all_shares, generate_contribution, master_public_key, CommitteeConfig, Contribution,
    SecretShare,
};

pub struct ThresholdFixture {
    pub shares: Vec<SecretShare>,
    pub master_public_key: [u8; 48],
}

/// DKG без доверенного дилера: `n` вкладов от `n` участников.
pub fn setup(config: CommitteeConfig) -> ThresholdFixture {
    let contributions: Vec<Contribution> = (1..=config.n)
        .map(|sender| {
            let mut seed = [0u8; 32];
            seed[0] = sender as u8;
            seed[1] = (sender >> 8) as u8;
            seed[2] = 0xA7;
            generate_contribution(config, sender as u32, &seed).expect("contribution")
        })
        .collect();

    let shares: Vec<SecretShare> =
        combine_all_shares(config, &contributions).expect("secret shares");

    ThresholdFixture {
        master_public_key: master_public_key(config, &contributions).expect("master key"),
        shares,
    }
}

/// Подписи всех участников одного сообщения; порядок совпадает с индексами 1..=n.
pub fn sign_all(fixture: &ThresholdFixture, message: &[u8]) -> Vec<[u8; 96]> {
    fixture
        .shares
        .iter()
        .map(|share| share.sign(message).expect("share signature"))
        .collect()
}

/// Циклический набор ровно `t` различных индексов из 1..=n.
pub fn subset(config: CommitteeConfig, offset: usize) -> Vec<u32> {
    (0..config.t)
        .map(|step| ((offset + step) % config.n) as u32 + 1)
        .collect()
}

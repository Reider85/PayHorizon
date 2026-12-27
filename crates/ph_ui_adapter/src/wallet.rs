//! Типизированные модели и контракт источника экрана Wallet (PH-S4B-U06 / ui-screens-v0.md §2.3).
//! Каждое значение несёт обязательный [`Provenance`]; недоступные данные — `Unavailable`.

use ph_ui_states::{DataState, UnavailableSource, ValueWithSource};

pub const SCREEN_ID: &str = "wallet";
pub const BLOCK_IDS: [&str; 3] = ["balances", "witness-fee-report", "agent-keys"];

/// Балансы агента; несинхронизированный баланс — `unavailable`, не «0».
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Balances {
    pub agent: ValueWithSource<String>,
    pub entries: Vec<ValueWithSource<String>>,
    pub unavailable_entries: Vec<UnavailableSource>,
}

/// Отчёт witness-fee с детализацией fee-split 50/30/20.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WitnessFeeReport {
    pub period: ValueWithSource<String>,
    pub entries: Vec<ValueWithSource<String>>,
    pub unavailable_entries: Vec<UnavailableSource>,
}

/// Agent-ключи и карточка A2A после ротации (ADR-PH-0009).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AgentKeys {
    pub agent: ValueWithSource<String>,
    pub keys: Vec<ValueWithSource<String>>,
    pub unavailable_keys: Vec<UnavailableSource>,
}

/// Контракт источника данных экрана Wallet: только `DataState<T>`.
pub trait WalletAdapter {
    fn balances(&self, agent: &str) -> DataState<Balances>;
    fn witness_fee_report(&self, period: &str) -> DataState<WitnessFeeReport>;
    fn agent_keys(&self, agent: &str) -> DataState<AgentKeys>;
}

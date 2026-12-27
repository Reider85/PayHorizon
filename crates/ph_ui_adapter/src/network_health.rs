//! Типизированные модели и контракт источника экрана Network health
//! (PH-S4B-U07 / ui-screens-v0.md §2.4, ARCHITECT §10).
//! Метрики Prometheus из карты экранов помечены `proposal`; каждая метрика несёт источник.

use ph_ui_states::{DataState, UnavailableSource, ValueWithSource};

pub const SCREEN_ID: &str = "network-health";
pub const BLOCK_IDS: [&str; 4] = [
    "vrf-histograms",
    "first-attempt-threshold",
    "anchor-lag",
    "slot-concentration-16",
];

/// Гистограмма VRF за эпоху (`ph_vrf_output_histogram{epoch}`, proposal).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VrfHistograms {
    pub epoch: ValueWithSource<String>,
    pub bins: Vec<ValueWithSource<String>>,
    pub unavailable_bins: Vec<UnavailableSource>,
}

/// Доля раундов с порогом с 1-й попытки (`ph_witness_round_first_attempt_ratio`, proposal).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FirstAttemptThreshold {
    pub epoch: ValueWithSource<String>,
    pub ratio: ValueWithSource<String>,
    pub unavailable_epochs: Vec<UnavailableSource>,
}

/// Лаг якорей BTC/ETH (`ph_anchor_lag_seconds`, proposal).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnchorLag {
    pub network: ValueWithSource<String>,
    pub lag: ValueWithSource<String>,
    pub unavailable_networks: Vec<UnavailableSource>,
}

/// Концентрация слотов по /16-подсетям (`ph_witness_slot_per16_concentration`, proposal).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SlotConcentration16 {
    pub rows: Vec<ValueWithSource<String>>,
    pub unavailable_prefixes: Vec<UnavailableSource>,
}

/// Статус сети для общего хедера: tip height и последний anchor round
/// обязаны нести источник (AI-8); без транспорта — `Unavailable`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NetworkStatus {
    pub tip_height: ValueWithSource<String>,
    pub last_anchor_round: ValueWithSource<String>,
    pub unavailable_fields: Vec<UnavailableSource>,
}

pub trait NetworkHealthAdapter {
    fn vrf_histograms(&self, epoch: &str) -> DataState<VrfHistograms>;
    fn first_attempt_threshold(&self, epoch: &str) -> DataState<FirstAttemptThreshold>;
    fn anchor_lag(&self, network: &str) -> DataState<AnchorLag>;
    fn slot_concentration_16(&self, prefix16: &str) -> DataState<SlotConcentration16>;
    fn network_status(&self) -> DataState<NetworkStatus>;
}

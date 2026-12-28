//! Слой live-подписок: SSE/WebSocket-события, reconnect, Offline, инкрементальные патчи.
//!
//! Модель транспорт-независима: реальные SSE/WebSocket подключаются на Stage 4
//! через [`ph_ui_adapter::Transport`], а здесь зафиксированы детерминированные
//! правила маршрутизации, backoff, деградации частоты и обязательной метки
//! последнего обновления с [`Provenance`] (AI-8). Без wall-clock и float.

use ph_ui_adapter::{
    connection_unavailable_source, header_unavailable_source, AdapterEvent, DataSourceId,
    EventKind, SubscriptionManager,
};
use ph_ui_states::{DataState, Provenance, SourceKind, ValueWithSource};

use crate::{MAX_DEFERRED_PATCHES, MAX_PATCHES_PER_FLUSH};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum LiveEvent {
    Finalized,
    WitnessRound,
    Anchor,
    Offline,
    Reconnected,
}

impl LiveEvent {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Finalized => "finalized",
            Self::WitnessRound => "witness_round",
            Self::Anchor => "anchor",
            Self::Offline => "offline",
            Self::Reconnected => "reconnected",
        }
    }

    pub fn from_adapter(kind: EventKind) -> Self {
        match kind {
            EventKind::Finalized => Self::Finalized,
            EventKind::WitnessRound => Self::WitnessRound,
            EventKind::Anchor => Self::Anchor,
            EventKind::Offline => Self::Offline,
            EventKind::Reconnected => Self::Reconnected,
        }
    }
}

/// Инкрементальное изменение одного блока: «refresh», «offline», «reload» или «deferred».
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockPatch {
    pub block: DataSourceId,
    pub action: &'static str,
}

impl BlockPatch {
    pub fn new(block: DataSourceId, action: &'static str) -> Self {
        Self { block, action }
    }
}

#[derive(Clone, Debug)]
pub struct LiveUpdateLayer {
    routes: SubscriptionManager,
    deferred: Vec<BlockPatch>,
    last_update: Option<ValueWithSource<String>>,
    degraded: bool,
}

impl Default for LiveUpdateLayer {
    fn default() -> Self {
        Self::new(SubscriptionManager::from_screens())
    }
}

impl LiveUpdateLayer {
    pub fn new(routes: SubscriptionManager) -> Self {
        Self {
            routes,
            deferred: Vec::new(),
            last_update: None,
            degraded: false,
        }
    }

    pub fn from_screens() -> Self {
        Self::default()
    }

    /// Детерминированный backoff reconnect: 500 → 1000 → … → 30000 мс.
    pub fn backoff_delay_ms(&self) -> u64 {
        self.routes.backoff_delay_ms()
    }

    pub fn reconnect_attempt(&self) -> u32 {
        self.routes.reconnect_attempt()
    }

    pub fn is_offline(&self, block: DataSourceId) -> bool {
        self.routes.is_offline(block)
    }

    pub fn subscribed_blocks(&self) -> Vec<DataSourceId> {
        self.routes.subscribed_blocks()
    }

    pub fn last_update(&self) -> Option<&ValueWithSource<String>> {
        self.last_update.as_ref()
    }

    pub fn degraded(&self) -> bool {
        self.degraded
    }

    pub fn deferred(&self) -> &[BlockPatch] {
        &self.deferred
    }

    /// Доставка события адаптера: маршрутизация только по затронутым блокам,
    /// обрыв → `Offline` для всех подписанных блоков, восстановление → `reload`.
    pub fn deliver(&mut self, event: &AdapterEvent) -> Vec<BlockPatch> {
        match event.kind {
            EventKind::Offline => {
                self.last_update = None;
                self.degraded = false;
                self.deferred.clear();
                self.routes
                    .disconnect()
                    .into_iter()
                    .map(|transition| BlockPatch::new(transition.block, "offline"))
                    .collect()
            }
            EventKind::Reconnected => {
                self.degraded = false;
                self.deferred.clear();
                self.routes
                    .reconnect()
                    .into_iter()
                    .map(|transition| BlockPatch::new(transition.block, "reload"))
                    .collect()
            }
            _ => {
                self.set_last_update(&event.source);
                self.routes
                    .deliver(event)
                    .into_iter()
                    .map(|transition| BlockPatch::new(transition.block, transition.action))
                    .collect()
            }
        }
    }

    /// Штамп последнего обновления несёт только источник (`txid`/`round`/`anchor_id`/…).
    /// Значение времени не генерируется ядром (без wall-clock): SourceKind проверяется.
    pub fn set_last_update(&mut self, source: &Provenance) {
        let allowed = [
            SourceKind::Txid,
            SourceKind::Round,
            SourceKind::AnchorId,
            SourceKind::DhtKey,
            SourceKind::PrometheusMetric,
        ];
        if !allowed.contains(&source.kind()) || source.reference().is_empty() {
            self.last_update = None;
            return;
        }
        let stamp = format!("{}#{}", source.kind().as_str(), source.reference());
        self.last_update = Some(ValueWithSource::new(stamp, source.clone()));
    }

    /// Коалесцинг: один патч на блок, последнее действие побеждает, порядок детерминирован.
    pub fn coalesce(patches: &[BlockPatch]) -> Vec<BlockPatch> {
        let mut out: Vec<BlockPatch> = Vec::new();
        for patch in patches {
            if let Some(existing) = out.iter_mut().find(|item| item.block == patch.block) {
                existing.action = patch.action;
            } else {
                out.push(patch.clone());
            }
        }
        out
    }

    /// Ограничение частоты на слабом железе: не более `MAX_PATCHES_PER_FLUSH` обновлений
    /// за сброс; переполнение не теряется молча, а помечается `deferred` (partial/offline).
    pub fn flush(&mut self, patches: &[BlockPatch]) -> Vec<BlockPatch> {
        let coalesced = Self::coalesce(patches);
        let (ready, overflow) = coalesced.split_at(coalesced.len().min(MAX_PATCHES_PER_FLUSH));
        self.degraded = !overflow.is_empty();
        self.deferred = overflow
            .iter()
            .take(MAX_DEFERRED_PATCHES)
            .cloned()
            .collect();
        let mut out = ready.to_vec();
        for patch in &self.deferred {
            if !out.iter().any(|item| item.block == patch.block) {
                out.push(BlockPatch::new(patch.block, "deferred"));
            }
        }
        out
    }
}

/// Штамп последнего обновления при отсутствии подключения: `Unavailable`, без «0» и без даты.
pub fn last_update_unavailable() -> DataState<String> {
    DataState::Unavailable {
        source: header_unavailable_source(),
    }
}

/// Источник offline-состояния соединения для тултипа `OfflineBanner`.
pub fn connection_offline_source(reference: &str) -> ph_ui_states::UnavailableSource {
    connection_unavailable_source(reference)
}

/// События, на которые подписан слой интерактивности (строго из `ALLOWED_EVENTS`).
pub fn allowed_events() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = crate::PALETTE_EVENTS.to_vec();
    out.sort_unstable();
    out
}

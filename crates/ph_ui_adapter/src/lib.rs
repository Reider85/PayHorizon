#![forbid(unsafe_code)]

//! # PH-S4B-U12 — стек-независимый data-adapter real/dev-mock
//!
//! **Основание:** `analytics/ARCHITECT.md` §14; `docs/ADR/ADR-PH-0007-ui-design-system.md`;
//! `docs/ADR/ADR-PH-0008-ui-stack-deferred.md`; `docs/SPEC/ui-screens-v0.md` (PH-S0-U02);
//! `docs/SPEC/ui-states-v0.md` (PH-S4B-U03); `analytics/prompt-stage1.md` §3 (п.7 §0).
//!
//! Адаптер не зависит от rendering-стека (выбор — PH-S4B-U11, триггер не закрыт),
//! поэтому реализован по образцу U01–U05: единый контракт [`DataSource`] по всем
//! 16 блокам карты экранов, возвращающий только `DataState<T>` из `ph_ui_states`,
//! обязательная [`Provenance`] у каждого значения, real-транспорт (MCP/GraphQL/SSE/WebSocket)
//! и dev-mock под опциональным feature `dev-mock` (по умолчанию выключен, из
//! production-сборки исключён).
//!
//! Запуск: `cargo run -p ph_ui_adapter --bin gen_adapter_spec` (или `--check`),
//! `cargo run -p ph_ui_adapter --bin check_no_mock_in_prod`.

use std::collections::BTreeSet;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use ph_ui_screens::{Screen, SCREENS};
use ph_ui_states::{
    message_key, skeleton_geometry, DataState, Provenance, SkeletonGeometry, SourceKind, UiError,
    UnavailableSource, ValueWithSource,
};

pub mod adapters;
#[cfg(feature = "dev-mock")]
pub mod dev_mock;
pub mod network_health;
pub mod spec;
pub mod wallet;

pub const WORK_ITEM: &str = "PH-S4B-U12";
pub const DOC_VERSION: &str = "v0";
/// Сгенерированная спека контракта адаптера.
pub const SPEC_PATH: &str = "docs/SPEC/ui-adapter-v0.md";
/// Детерминированный манифест фикстур для CI-гейтов.
pub const FIXTURES_MANIFEST_PATH: &str = "docs/SPEC/ui-adapter-fixtures.json";
/// Манифест cargo-пакета адаптера (проверяется гейтом no-mock).
pub const ADAPTER_MANIFEST_PATH: &str = "crates/ph_ui_adapter/Cargo.toml";
/// Имя dev-фичи, включающей mock-реализацию.
pub const DEV_MOCK_FEATURE: &str = "dev-mock";
/// Префикс ссылки источника, помечающий каждое mock-значение (AI-8, V-UI-02).
pub const MOCK_REFERENCE_PREFIX: &str = "mock://"; // ALLOW-MOCK-PREFIX (только проверка provenance)
/// Стартовый и максимальный backoff reconnect (детерминированная последовательность без wall-clock/float).
pub const INITIAL_RECONNECT_BACKOFF_MS: u64 = 500;
pub const MAX_RECONNECT_BACKOFF_MS: u64 = 30_000;
pub const MAX_BACKOFF_ATTEMPTS: u32 = 6;
/// Источник статуса сети в хедере (не входит в 16 блоков карты экранов).
pub const HEADER_STATUS_ID: DataSourceId = DataSourceId::new("network.connection");

/// Идентификатор DataSource в формате `<screen>.<block>` из `ph_ui_screens::SCREENS`.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct DataSourceId(&'static str);

impl DataSourceId {
    pub const fn new(id: &'static str) -> Self {
        Self(id)
    }

    pub const fn as_str(self) -> &'static str {
        self.0
    }

    pub fn screen(self) -> &'static str {
        self.0
            .split_once('.')
            .map(|(screen, _)| screen)
            .unwrap_or("")
    }

    pub fn block(self) -> &'static str {
        self.0.split_once('.').map(|(_, block)| block).unwrap_or("")
    }
}

impl Display for DataSourceId {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// Спецификация блока: источники, live-подписки, геометрия скелетона — из единой модели.
#[derive(Clone, Copy, Debug)]
pub struct BlockSpec {
    pub id: DataSourceId,
    pub screen: &'static str,
    pub sources: &'static [ph_ui_screens::Source],
    pub live: ph_ui_screens::LiveUpdate,
    pub honesty: &'static str,
    pub geometry: SkeletonGeometry,
}

impl BlockSpec {
    /// Допустимые типы источников значения для этого блока.
    pub fn allowed_kinds(&self) -> Vec<SourceKind> {
        self.sources
            .iter()
            .map(|source| {
                SourceKind::parse(source.kind)
                    .unwrap_or_else(|error| panic!("источник {}: {error}", source.kind))
            })
            .collect()
    }

    pub fn primary_kind(&self) -> SourceKind {
        self.allowed_kinds()[0]
    }

    pub fn primary_pattern(&self) -> &'static str {
        self.sources[0].pattern
    }

    pub fn primary_proposal(&self) -> bool {
        self.sources[0].proposal
    }
}

/// Все 16 блоков из `ph_ui_screens::SCREENS` в детерминированном порядке.
pub fn all_block_specs() -> Vec<BlockSpec> {
    let mut out = Vec::new();
    for screen in SCREENS.iter() {
        out.extend(screen_blocks(screen));
    }
    out
}

/// Статический идентификатор `<screen>.<block>` для блока из карты экранов.
/// Список зафиксирован константами, чтобы `DataSourceId` оставался `Copy + 'static`.
fn full_block_id(screen: &'static str, block: &'static str) -> &'static str {
    match (screen, block) {
        ("explorer", "dht-map") => concat!("explorer", ".", "dht-map"),
        ("explorer", "source-chain-browser") => concat!("explorer", ".", "source-chain-browser"),
        ("explorer", "witness-rounds") => concat!("explorer", ".", "witness-rounds"),
        ("explorer", "anchors") => concat!("explorer", ".", "anchors"),
        ("explorer", "tx-agent-detail") => concat!("explorer", ".", "tx-agent-detail"),
        ("agent-console", "acp-inspector") => concat!("agent-console", ".", "acp-inspector"),
        ("agent-console", "delegation-graph") => {
            concat!("agent-console", ".", "delegation-graph")
        }
        ("agent-console", "escrow-timeline") => concat!("agent-console", ".", "escrow-timeline"),
        ("agent-console", "mcp-playground") => concat!("agent-console", ".", "mcp-playground"),
        ("wallet", "balances") => concat!("wallet", ".", "balances"),
        ("wallet", "witness-fee-report") => concat!("wallet", ".", "witness-fee-report"),
        ("wallet", "agent-keys") => concat!("wallet", ".", "agent-keys"),
        ("network-health", "vrf-histograms") => concat!("network-health", ".", "vrf-histograms"),
        ("network-health", "first-attempt-threshold") => {
            concat!("network-health", ".", "first-attempt-threshold")
        }
        ("network-health", "anchor-lag") => concat!("network-health", ".", "anchor-lag"),
        ("network-health", "slot-concentration-16") => {
            concat!("network-health", ".", "slot-concentration-16")
        }
        _ => panic!("неизвестный блок карты экранов: {screen}.{block}"),
    }
}

fn screen_blocks(screen: &Screen) -> Vec<BlockSpec> {
    screen
        .blocks
        .iter()
        .map(|block| BlockSpec {
            id: DataSourceId::new(full_block_id(screen.id, block.id)),
            screen: screen.id,
            sources: block.sources,
            live: block.live,
            honesty: block.honesty,
            geometry: skeleton_geometry(block),
        })
        .collect()
}

pub fn all_block_ids() -> Vec<DataSourceId> {
    all_block_specs().iter().map(|spec| spec.id).collect()
}

pub fn block_spec(id: DataSourceId) -> Option<BlockSpec> {
    all_block_specs().into_iter().find(|spec| spec.id == id)
}

/// Единственный контракт источника данных: только `DataState<T>`, без «просто значения».
///
/// `Query` — параметр запроса (txid, agent, prefix16, epoch и т.д.); тип результата
/// всегда обёрнут в состояние с обязательным источником (AI-8).
pub trait DataSource<Query, T> {
    fn fetch(&self, source: DataSourceId, query: Query) -> DataState<T>;
}

/// Режим сборки/работы адаптера.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AdapterMode {
    /// Production: mock-код не скомпилирован, без транспорта — только `Unavailable`.
    Prod,
    /// Dev: структурно корректные данные с явной пометкой `mock://` на каждом значении.
    DevMock,
}

impl AdapterMode {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Prod => "prod",
            Self::DevMock => "dev-mock",
        }
    }
}

/// Ошибка транспорта (MCP tool / GraphQL indexer / SSE / WebSocket).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TransportError {
    pub code: &'static str,
    pub message: String,
}

impl TransportError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

impl Display for TransportError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.code, self.message)
    }
}

/// Тип события live-подписки: три события из `ALLOWED_EVENTS` плюс состояние соединения.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum EventKind {
    Finalized,
    WitnessRound,
    Anchor,
    Offline,
    Reconnected,
}

impl EventKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Finalized => "finalized",
            Self::WitnessRound => "witness_round",
            Self::Anchor => "anchor",
            Self::Offline => "offline",
            Self::Reconnected => "reconnected",
        }
    }
}

impl Display for EventKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Событие адаптера: несёт источник, без произвольных значений.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdapterEvent {
    pub kind: EventKind,
    pub source: Provenance,
}

impl AdapterEvent {
    pub fn new(kind: EventKind, source: Provenance) -> Self {
        Self { kind, source }
    }
}

/// Преобразование событий между транспорт-независимым адаптером и контрактами экранов.
pub fn explorer_event_kinds(events: &[ph_ui_explorer::ExplorerEventKind]) -> Vec<EventKind> {
    events
        .iter()
        .map(|kind| match kind {
            ph_ui_explorer::ExplorerEventKind::Finalized => EventKind::Finalized,
            ph_ui_explorer::ExplorerEventKind::WitnessRound => EventKind::WitnessRound,
            ph_ui_explorer::ExplorerEventKind::Anchor => EventKind::Anchor,
        })
        .collect()
}

pub fn agent_console_event_kinds(
    events: &[ph_ui_agent_console::AgentConsoleEventKind],
) -> Vec<EventKind> {
    events
        .iter()
        .map(|kind| match kind {
            ph_ui_agent_console::AgentConsoleEventKind::Finalized => EventKind::Finalized,
            ph_ui_agent_console::AgentConsoleEventKind::WitnessRound => EventKind::WitnessRound,
        })
        .collect()
}

pub fn explorer_event(event: &AdapterEvent) -> ph_ui_explorer::ExplorerEvent {
    use ph_ui_explorer::ExplorerEvent;
    match event.kind {
        EventKind::Finalized => ExplorerEvent::Finalized {
            txid: event.source.clone(),
        },
        EventKind::WitnessRound => ExplorerEvent::WitnessRound {
            round: event.source.clone(),
        },
        EventKind::Anchor => ExplorerEvent::Anchor {
            anchor_id: event.source.clone(),
        },
        _ => ExplorerEvent::Offline {
            source: connection_unavailable_source(event.source.reference()),
        },
    }
}

pub fn agent_console_event(event: &AdapterEvent) -> ph_ui_agent_console::AgentConsoleEvent {
    use ph_ui_agent_console::AgentConsoleEvent;
    match event.kind {
        EventKind::Finalized => AgentConsoleEvent::Finalized {
            txid: event.source.clone(),
        },
        EventKind::WitnessRound => AgentConsoleEvent::WitnessRound {
            round: event.source.clone(),
        },
        _ => AgentConsoleEvent::Offline {
            source: connection_unavailable_source(event.source.reference()),
        },
    }
}

/// Транспорт реальных данных (подключается на Stage 4: MCP tools, GraphQL indexer, SSE/WebSocket).
///
/// Возвращает дескриптор отписки; при закрытии или обрыве подписка обязана
/// доставить `EventKind::Offline`, чтобы блок перешёл в `DataState::Offline`.
pub trait Transport {
    fn fetch(&self, source: DataSourceId, query: &str) -> Result<String, TransportError>;

    fn subscribe(
        &self,
        events: &[EventKind],
        on_event: Box<dyn Fn(AdapterEvent)>,
    ) -> Result<Box<dyn FnOnce()>, TransportError>;
}

/// Источник недоступности конкретного блока (тултип `UnavailableBadge`).
pub fn unavailable_source(id: DataSourceId) -> UnavailableSource {
    let spec = block_spec(id).unwrap_or_else(|| panic!("неизвестный DataSource: {id}"));
    UnavailableSource::new(
        id.as_str(),
        spec.primary_kind(),
        Some(spec.primary_pattern().to_owned()),
        message_key(spec.screen, id.block(), "unavailable"),
    )
    .unwrap_or_else(|errors| panic!("unavailable_source {id}: {}", errors.join("; ")))
}

/// Источник состояния соединения (для статус-бара и перехода блоков в `Offline`).
pub fn connection_unavailable_source(reference: &str) -> UnavailableSource {
    UnavailableSource::new(
        reference,
        SourceKind::DhtKey,
        Some("connection".to_owned()),
        message_key("network", "connection", "unavailable"),
    )
    .unwrap_or_else(|errors| panic!("connection_unavailable_source: {}", errors.join("; ")))
}

/// `Unavailable` без поля значения: ни заглушки, ни «0», ни прошлого значения (AI-8).
pub fn unavailable_state<T>(id: DataSourceId) -> DataState<T> {
    DataState::Unavailable {
        source: unavailable_source(id),
    }
}

/// Источник недоступности статуса сети для хедера.
pub fn header_unavailable_source() -> UnavailableSource {
    connection_unavailable_source(HEADER_STATUS_ID.as_str())
}

/// `Unavailable` для статуса хедера.
pub fn unavailable_header_status<T>() -> DataState<T> {
    DataState::Unavailable {
        source: header_unavailable_source(),
    }
}

/// Валидация статуса сети хедера: tip height (`round`) и последний anchor round (`anchor_id`).
pub fn validate_network_status<T>(
    state: &DataState<T>,
    expect_mock: bool,
) -> Result<(), Vec<String>> {
    let mut errors = ph_ui_states::validate_state(state)
        .err()
        .unwrap_or_default();
    for value in state.values() {
        if !matches!(
            value.source().kind(),
            SourceKind::Round | SourceKind::AnchorId
        ) {
            errors.push(format!(
                "header: тип источника {} не разрешён для статуса сети",
                value.source().kind().as_str()
            ));
        }
        if is_mock_reference(value.source().reference()) != expect_mock {
            errors.push(format!(
                "header: значение с source='{}' не соответствует режиму {}",
                value.source().reference(),
                if expect_mock { "dev-mock" } else { "prod" }
            ));
        }
    }
    for source in state.unavailable_sources() {
        if source.i18n_key() != message_key("network", "connection", "unavailable") {
            errors.push(format!(
                "header: неверный ключ недоступного источника '{}'",
                source.i18n_key()
            ));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Типизированная ошибка транспорта с обязательным i18n-ключом блока.
/// Детали ошибки не подставляются в UI как произвольный текст (V-UI-02).
pub fn transport_error_state<T>(id: DataSourceId, _error: &TransportError) -> DataState<T> {
    let spec = block_spec(id).unwrap_or_else(|| panic!("неизвестный DataSource: {id}"));
    let ui_error = UiError::new(
        "TRANSPORT",
        None,
        true,
        message_key(spec.screen, id.block(), "error"),
    )
    .unwrap_or_else(|errors| panic!("transport_error_state: {}", errors.join("; ")));
    DataState::Error { error: ui_error }
}

/// Проверка, помечено ли значение как mock (префикс в ссылке источника).
pub fn is_mock_reference(reference: &str) -> bool {
    reference.starts_with(MOCK_REFERENCE_PREFIX)
}

/// Источник для ответа реального транспорта: тип/паттерн из карты экранов + запрос.
pub fn real_provenance(id: DataSourceId, query: &str) -> Provenance {
    let spec = block_spec(id).unwrap_or_else(|| panic!("неизвестный DataSource: {id}"));
    let reference = if query.trim().is_empty() {
        spec.primary_pattern().to_owned()
    } else {
        format!("{}#{}", spec.primary_pattern(), query)
    };
    Provenance::new(spec.primary_kind(), reference, spec.primary_proposal())
        .unwrap_or_else(|errors| panic!("real_provenance {id}: {}", errors.join("; ")))
}

/// Валидация состояния конкретного блока: базовые инварианты `ph_ui_states`,
/// соответствие типа источника карте экранов и согласованность метки mock (AI-8, V-UI-02).
pub fn validate_adapter_state<T>(
    id: DataSourceId,
    state: &DataState<T>,
    expect_mock: bool,
) -> Result<(), Vec<String>> {
    let mut errors = ph_ui_states::validate_state(state)
        .err()
        .unwrap_or_default();
    let Some(spec) = block_spec(id) else {
        errors.push(format!("неизвестный DataSource: {id}"));
        return Err(errors);
    };
    let allowed = spec.allowed_kinds();
    for value in state.values() {
        if !allowed.contains(&value.source().kind()) {
            errors.push(format!(
                "{id}: тип источника {} не разрешён блоком",
                value.source().kind().as_str()
            ));
        }
        if is_mock_reference(value.source().reference()) != expect_mock {
            errors.push(format!(
                "{id}: значение с source='{}' не соответствует режиму {}",
                value.source().reference(),
                if expect_mock { "dev-mock" } else { "prod" }
            ));
        }
    }
    for source in state.unavailable_sources() {
        if source.data_source() != id.as_str()
            && !source.data_source().eq_ignore_ascii_case("connection")
        {
            errors.push(format!(
                "{id}: недоступный источник '{}' не принадлежит блоку",
                source.data_source()
            ));
        }
        if !allowed.contains(&source.kind()) {
            errors.push(format!(
                "{id}: тип недоступного источника {} не разрешён",
                source.kind().as_str()
            ));
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Real-источник: работает только через инъекцию транспорта.
/// Без транспорта любой блок честно переходит в `Unavailable`.
#[derive(Clone)]
pub struct RealDataSource {
    transport: Option<Arc<dyn Transport>>,
}

impl RealDataSource {
    pub fn new(transport: Option<Arc<dyn Transport>>) -> Self {
        Self { transport }
    }

    pub fn has_transport(&self) -> bool {
        self.transport.is_some()
    }

    pub fn transport(&self) -> Option<&Arc<dyn Transport>> {
        self.transport.as_ref()
    }
}

impl DataSource<&str, String> for RealDataSource {
    fn fetch(&self, source: DataSourceId, query: &str) -> DataState<String> {
        let Some(transport) = self.transport.as_ref() else {
            return unavailable_state(source);
        };
        match transport.fetch(source, query) {
            Ok(raw) => DataState::Ready(ValueWithSource::new(raw, real_provenance(source, query))),
            Err(error) => transport_error_state(source, &error),
        }
    }
}

/// Переход блока при доставке события или смене состояния соединения.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BlockTransition {
    pub block: DataSourceId,
    pub action: &'static str,
}

/// Транспорт-независимый менеджер подписок (SSE/WebSocket) с reconnect и Offline.
#[derive(Clone, Debug, Default)]
pub struct SubscriptionManager {
    routes: Vec<(EventKind, DataSourceId)>,
    offline: BTreeSet<DataSourceId>,
    reconnect_attempt: u32,
}

impl SubscriptionManager {
    pub fn new() -> Self {
        Self::default()
    }

    /// Маршруты строго из `ph_ui_screens::SCREENS` §3 (какие блоки слушают какие события).
    pub fn from_screens() -> Self {
        let mut manager = Self::new();
        for screen in SCREENS.iter() {
            for spec in screen_blocks(screen) {
                for event in spec.live.events {
                    let kind = match *event {
                        "finalized" => EventKind::Finalized,
                        "witness_round" => EventKind::WitnessRound,
                        "anchor" => EventKind::Anchor,
                        other => panic!("неизвестное событие live в карте экранов: {other}"),
                    };
                    manager.register(kind, spec.id);
                }
            }
        }
        manager
    }

    pub fn register(&mut self, kind: EventKind, block: DataSourceId) {
        if !self.routes.contains(&(kind, block)) {
            self.routes.push((kind, block));
        }
    }

    pub fn is_offline(&self, block: DataSourceId) -> bool {
        self.offline.contains(&block)
    }

    pub fn reconnect_attempt(&self) -> u32 {
        self.reconnect_attempt
    }

    /// Детерминированный ограниченный backoff в мс: 500 → 1000 → 2000 → … → 30 000.
    pub fn backoff_delay_ms(&self) -> u64 {
        let exponent = self.reconnect_attempt.min(MAX_BACKOFF_ATTEMPTS);
        INITIAL_RECONNECT_BACKOFF_MS
            .saturating_mul(1u64 << exponent)
            .min(MAX_RECONNECT_BACKOFF_MS)
    }

    /// Обрыв соединения: все подписанные блоки обязаны перейти в `Offline`.
    pub fn disconnect(&mut self) -> Vec<BlockTransition> {
        let blocks = self.subscribed_blocks();
        for block in &blocks {
            self.offline.insert(*block);
        }
        self.reconnect_attempt = self.reconnect_attempt.saturating_add(1);
        blocks
            .into_iter()
            .map(|block| BlockTransition {
                block,
                action: "offline",
            })
            .collect()
    }

    /// Восстановление соединения: блоки выходят из `Offline` и требуют повторной загрузки.
    pub fn reconnect(&mut self) -> Vec<BlockTransition> {
        let blocks: Vec<DataSourceId> = self.offline.iter().copied().collect();
        self.offline.clear();
        self.reconnect_attempt = 0;
        blocks
            .into_iter()
            .map(|block| BlockTransition {
                block,
                action: "reload",
            })
            .collect()
    }

    /// Доставка события: офлайн-блоки не получают `refresh` до reconnect.
    pub fn deliver(&mut self, event: &AdapterEvent) -> Vec<BlockTransition> {
        match event.kind {
            EventKind::Offline => self.disconnect(),
            EventKind::Reconnected => self.reconnect(),
            _ => self
                .routes
                .iter()
                .filter(|(kind, block)| *kind == event.kind && !self.offline.contains(block))
                .map(|(_, block)| BlockTransition {
                    block: *block,
                    action: "refresh",
                })
                .collect(),
        }
    }

    pub fn subscribed_blocks(&self) -> Vec<DataSourceId> {
        let mut blocks: Vec<DataSourceId> = self.routes.iter().map(|(_, block)| *block).collect();
        blocks.sort_unstable();
        blocks.dedup();
        blocks
    }
}

/// Фасад адаптера: real-слой + dev-mock только под feature `dev-mock`.
#[derive(Clone)]
pub struct PayHorizonAdapter {
    mode: AdapterMode,
    real: RealDataSource,
    #[cfg(feature = "dev-mock")]
    mock: dev_mock::DevMockDataSource,
}

impl PayHorizonAdapter {
    /// Prod-конструктор: mock-код отсутствует в сборке по определению.
    pub fn prod(transport: Option<Arc<dyn Transport>>) -> Self {
        Self {
            mode: AdapterMode::Prod,
            real: RealDataSource::new(transport),
            #[cfg(feature = "dev-mock")]
            mock: dev_mock::DevMockDataSource::new(),
        }
    }

    /// Dev-конструктор: доступен только при включённой фиче `dev-mock`.
    pub fn dev_mock(transport: Option<Arc<dyn Transport>>) -> Result<Self, Vec<String>> {
        #[cfg(feature = "dev-mock")]
        {
            Ok(Self {
                mode: AdapterMode::DevMock,
                real: RealDataSource::new(transport),
                mock: dev_mock::DevMockDataSource::new(),
            })
        }
        #[cfg(not(feature = "dev-mock"))]
        {
            let _ = transport;
            Err(vec![format!(
                "{WORK_ITEM}: dev-mock отключён — включите фичу {DEV_MOCK_FEATURE} в dev-сборке"
            )])
        }
    }

    pub fn mode(&self) -> AdapterMode {
        self.mode
    }

    pub fn real(&self) -> &RealDataSource {
        &self.real
    }

    pub fn fetch_string(&self, id: DataSourceId, query: &str) -> DataState<String> {
        #[cfg(feature = "dev-mock")]
        if self.mode == AdapterMode::DevMock {
            use DataSource as _;
            return self.mock.fetch(id, query);
        }
        self.real.fetch(id, query)
    }

    /// Единая точка подписки: без транспорта возвращает типизированную ошибку, не заглушку.
    pub fn subscribe(
        &self,
        events: &[EventKind],
        on_event: Box<dyn Fn(AdapterEvent)>,
    ) -> Result<Box<dyn FnOnce()>, UiError> {
        let spec = block_spec(all_block_ids()[0]).expect("карта экранов не пуста");
        let error = UiError::new(
            "TRANSPORT",
            None,
            true,
            message_key(spec.screen, spec.id.block(), "error"),
        )
        .unwrap_or_else(|errors| panic!("subscribe: {}", errors.join("; ")));
        let transport = self.real.transport().ok_or(error)?;
        transport.subscribe(events, on_event).map_err(|_failure| {
            UiError::new(
                "TRANSPORT",
                None,
                true,
                message_key(spec.screen, spec.id.block(), "error"),
            )
            .unwrap_or_else(|errors| panic!("subscribe: {}", errors.join("; ")))
        })
    }
}

pub fn workspace_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

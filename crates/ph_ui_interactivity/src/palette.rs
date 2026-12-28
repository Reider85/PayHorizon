//! Командная палитра (⌘K): 4 экрана, 12 команд из `ph_ui_screens`, поиск по адаптеру.

use ph_ui_adapter::{is_mock_reference, validate_adapter_state, DataSource, DataSourceId};
use ph_ui_screens::{screens, Command, Screen};
use ph_ui_states::{DataState, SourceKind};

use crate::{i18n, SEARCH_TARGETS};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum SearchKind {
    Tx,
    Agent,
    Anchor,
}

impl SearchKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Tx => "tx",
            Self::Agent => "agent",
            Self::Anchor => "anchor",
        }
    }

    pub fn from_prefix(prefix: &str) -> Option<Self> {
        match prefix {
            "tx" => Some(Self::Tx),
            "agent" => Some(Self::Agent),
            "anchor" => Some(Self::Anchor),
            _ => None,
        }
    }

    /// Блок адаптера, через который выполняется поиск.
    pub fn source_block(self) -> DataSourceId {
        let (_, block, _) = SEARCH_TARGETS
            .iter()
            .find(|(name, _, _)| *name == self.as_str())
            .expect("цель поиска зафиксирована в SEARCH_TARGETS");
        DataSourceId::new(block)
    }

    pub fn allowed_kind(self) -> SourceKind {
        let (_, _, kind) = SEARCH_TARGETS
            .iter()
            .find(|(name, _, _)| *name == self.as_str())
            .expect("цель поиска зафиксирована в SEARCH_TARGETS");
        SourceKind::parse(kind).expect("тип источника из карты экранов")
    }

    pub fn title_key(self) -> &'static str {
        match self {
            Self::Tx => "search.tx",
            Self::Agent => "search.agent",
            Self::Anchor => "search.anchor",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PaletteAction {
    Navigate(&'static str),
    Command(&'static str),
    Search(SearchKind),
    ToggleTheme,
    SwitchLocale,
    RepeatLast,
    ToggleHelp,
    Close,
}

impl PaletteAction {
    pub fn id(self) -> &'static str {
        match self {
            Self::Navigate(screen) => screen,
            Self::Command(command) => command,
            Self::Search(kind) => kind.as_str(),
            Self::ToggleTheme => "action.toggle-theme",
            Self::SwitchLocale => "action.switch-locale",
            Self::RepeatLast => "action.repeat",
            Self::ToggleHelp => "action.help",
            Self::Close => "palette.close",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum PaletteGroup {
    Screens,
    Commands,
    Search,
    Actions,
}

impl PaletteGroup {
    pub fn title_key(self) -> &'static str {
        match self {
            Self::Screens => "palette.group.screens",
            Self::Commands => "palette.group.commands",
            Self::Search => "palette.group.search",
            Self::Actions => "palette.group.actions",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PaletteEntry {
    pub id: &'static str,
    pub title_key: &'static str,
    pub action: PaletteAction,
    pub target: &'static str,
    pub shortcut: &'static str,
    pub group: PaletteGroup,
}

/// Все 4 экрана, 12 команд из `ph_ui_screens` §4, 3 поисковые цели и 4 действия.
/// Порядок полностью детерминирован (по порядку `SCREENS` и констант).
pub fn all_entries() -> Vec<PaletteEntry> {
    let mut out = Vec::new();
    for (index, screen) in screens().iter().enumerate() {
        out.push(PaletteEntry {
            id: screen.id,
            title_key: screen_title_key(screen),
            action: PaletteAction::Navigate(screen.id),
            target: screen.id,
            shortcut: ["Alt+1", "Alt+2", "Alt+3", "Alt+4"][index],
            group: PaletteGroup::Screens,
        });
    }
    for screen in screens() {
        for command in screen.commands {
            out.push(command_entry(screen, command));
        }
    }
    for (name, block, _) in SEARCH_TARGETS {
        let kind = SearchKind::from_prefix(name).expect("поисковая цель из SEARCH_TARGETS");
        out.push(PaletteEntry {
            id: name,
            title_key: kind.title_key(),
            action: PaletteAction::Search(kind),
            target: block,
            shortcut: ["tx:", "agent:", "anchor:"][kind_index(kind)],
            group: PaletteGroup::Search,
        });
    }
    out.push(PaletteEntry {
        id: "action.toggle-theme",
        title_key: "action.toggle-theme",
        action: PaletteAction::ToggleTheme,
        target: "theme",
        shortcut: "Mod+Shift+T",
        group: PaletteGroup::Actions,
    });
    out.push(PaletteEntry {
        id: "action.switch-locale",
        title_key: "action.switch-locale",
        action: PaletteAction::SwitchLocale,
        target: "locale",
        shortcut: "Mod+Shift+L",
        group: PaletteGroup::Actions,
    });
    out.push(PaletteEntry {
        id: "action.repeat",
        title_key: "action.repeat",
        action: PaletteAction::RepeatLast,
        target: "history",
        shortcut: "Mod+Shift+R",
        group: PaletteGroup::Actions,
    });
    out.push(PaletteEntry {
        id: "action.help",
        title_key: "action.help",
        action: PaletteAction::ToggleHelp,
        target: "hotkeys",
        shortcut: "?",
        group: PaletteGroup::Actions,
    });
    out
}

fn kind_index(kind: SearchKind) -> usize {
    match kind {
        SearchKind::Tx => 0,
        SearchKind::Agent => 1,
        SearchKind::Anchor => 2,
    }
}

pub fn screen_title_key(screen: &Screen) -> &'static str {
    match screen.id {
        "explorer" => "screen.explorer",
        "agent-console" => "screen.agent-console",
        "wallet" => "screen.wallet",
        "network-health" => "screen.network-health",
        other => panic!("неизвестный экран карты: {other}"),
    }
}

pub fn command_title_key(command: &Command) -> String {
    format!("command.{}", command.id)
}

fn command_entry(_screen: &Screen, command: &Command) -> PaletteEntry {
    // Ключ строки фиксируется таблицей i18n::ENTRIES и проверяется validate().
    let key: &'static str = match command.id {
        "explorer.open-tx" => "command.explorer.open-tx",
        "explorer.open-agent" => "command.explorer.open-agent",
        "explorer.anchors" => "command.explorer.anchors",
        "agent.inspector" => "command.agent.inspector",
        "agent.graph" => "command.agent.graph",
        "agent.escrow" => "command.agent.escrow",
        "wallet.balances" => "command.wallet.balances",
        "wallet.fee" => "command.wallet.fee",
        "wallet.rotate-key" => "command.wallet.rotate-key",
        "health.vrf" => "command.health.vrf",
        "health.threshold" => "command.health.threshold",
        "health.anchor-lag" => "command.health.anchor-lag",
        other => panic!("неизвестная команда карты экранов: {other}"),
    };
    PaletteEntry {
        id: command.id,
        title_key: key,
        action: PaletteAction::Command(command.id),
        target: command.target,
        shortcut: crate::PALETTE_SHORTCUT,
        group: PaletteGroup::Commands,
    }
}

/// Состояние палитры: запрос и последняя выполненная команда (для repeat).
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Palette {
    query: String,
    last_action: Option<PaletteAction>,
}

impl Palette {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn query(&self) -> &str {
        &self.query
    }

    pub fn set_query(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    pub fn last_action(&self) -> Option<PaletteAction> {
        self.last_action
    }

    /// Выполнение команды фиксирует историю для repeat; `RepeatLast` и `Close` не перезаписывают её.
    pub fn execute(&mut self, action: PaletteAction) -> PaletteAction {
        match action {
            PaletteAction::RepeatLast | PaletteAction::Close => {}
            other => self.last_action = Some(other),
        }
        action
    }

    pub fn repeat_last(&self) -> Option<PaletteAction> {
        self.last_action
    }
}

/// Фильтрация пунктов по локализованному заголовку, id и цели; порядок детерминирован.
pub fn filter_entries<'a>(
    entries: &'a [PaletteEntry],
    query: &str,
    locale: &str,
) -> Vec<&'a PaletteEntry> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return entries.iter().collect();
    }
    let prefix_kind = needle
        .split_once(':')
        .and_then(|(head, _)| SearchKind::from_prefix(head));
    entries
        .iter()
        .filter(|entry| {
            let title = i18n::text(locale, entry.title_key)
                .unwrap_or(entry.title_key)
                .to_ascii_lowercase();
            let group = i18n::text(locale, entry.group.title_key())
                .unwrap_or("")
                .to_ascii_lowercase();
            if let Some(kind) = prefix_kind {
                return entry.action == PaletteAction::Search(kind);
            }
            title.contains(&needle)
                || entry.id.to_ascii_lowercase().contains(&needle)
                || entry.target.to_ascii_lowercase().contains(&needle)
                || group.contains(&needle)
                || entry.shortcut.to_ascii_lowercase().contains(&needle)
        })
        .collect()
}

/// Поиск tx/agent/anchor строго через адаптер; результат — только `DataState<T>` + `Provenance`.
pub fn search_via_source<'a>(
    source: &dyn DataSource<&'a str, String>,
    kind: SearchKind,
    query: &'a str,
) -> DataState<String> {
    let state = source.fetch(kind.source_block(), query);
    let expect_mock = state
        .values()
        .first()
        .is_some_and(|value| is_mock_reference(value.source().reference()));
    let errors = validate_adapter_state(kind.source_block(), &state, expect_mock)
        .err()
        .unwrap_or_default();
    if errors.is_empty() {
        state
    } else {
        ph_ui_adapter::unavailable_state(kind.source_block())
    }
}

/// Все пункты палитры имеют резолвимую цель, i18n-ключ во всех локалях и допустимый источник поиска.
pub fn validate() -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let entries = all_entries();
    for entry in &entries {
        if !ph_ui_screens::resolve_target(entry.target)
            && !matches!(
                entry.action,
                PaletteAction::ToggleTheme
                    | PaletteAction::SwitchLocale
                    | PaletteAction::RepeatLast
                    | PaletteAction::ToggleHelp
            )
        {
            errors.push(format!(
                "палитра {}: цель '{}' не резолвится в карте экранов",
                entry.id, entry.target
            ));
        }
        for locale in crate::LOCALES {
            if i18n::text(locale, entry.title_key).is_none() {
                errors.push(format!(
                    "палитра {}: нет i18n-ключа '{}' для {locale}",
                    entry.id, entry.title_key
                ));
            }
            if i18n::text(locale, entry.group.title_key()).is_none() {
                errors.push(format!(
                    "палитра {}: нет i18n-ключа группы '{}' для {locale}",
                    entry.id,
                    entry.group.title_key()
                ));
            }
        }
        if let PaletteAction::Search(kind) = entry.action {
            let spec = ph_ui_adapter::block_spec(kind.source_block())
                .expect("поисковый блок есть в карте экранов");
            if !spec.allowed_kinds().contains(&kind.allowed_kind()) {
                errors.push(format!(
                    "палитра {}: тип источника {} не разрешён блоком {}",
                    entry.id,
                    kind.allowed_kind().as_str(),
                    entry.target
                ));
            }
        }
    }
    if entries.len() != 23 {
        errors.push(format!(
            "ожидалось 23 пункта палитры (4 экрана + 12 команд + 3 поиска + 4 действия), получено {}",
            entries.len()
        ));
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

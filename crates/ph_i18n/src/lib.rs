#![forbid(unsafe_code)]

//! # PH-S0-U03 / PH-S4B-U09 — i18n-контур en/ru/zh, единый источник и parity-гейт
//!
//! **README / метаданные артефакта.**
//!
//! Единый источник — плоские TOML-файлы `tools/design/i18n/{en,ru,zh}/*.toml`:
//! по одному на экран (плюс `ui.toml` для общих строк, состояний, ошибок адаптера,
//! палитры ⌘K, hotkeys и live-слоя). Крейт `ph_i18n` их читает, валидирует,
//! сравнивает множества ключей, встраивает в бинарник через `include_str!`
//! (компиляторная привязка к единственному источнику) и детерминированно
//! генерирует `docs/SPEC/ui-i18n-v1.md`. Стек рендеринга не выбирается
//! (ADR-PH-0008 отложен); контур стек-независим по прецеденту U01–U08.
//!
//! Запуск: `cargo run -p ph_i18n` (генерация), `cargo run -p ph_i18n -- --check`
//! (сверка документа), `cargo run -p ph_i18n --bin check_i18n_parity` (паритет и
//! глоссарий), `cargo run -p ph_i18n --bin check_i18n_hardcode` (запрет хардкода).
//!
//! Детерминизм: без RNG, wall-clock, float и сортировки по хеш-таблицам — все
//! множества проецируются через `BTreeSet`/`BTreeMap`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ph_ui_screens::{screens, STATE_IDS};

pub mod format;
pub mod lint;

/// Директория с исходниками строк.
pub const I18N_DIR: &str = "tools/design/i18n";
/// Генерируемый документ v1 (v0 остаётся снимком Stage 0).
pub const OUTPUT_PATH: &str = "docs/SPEC/ui-i18n-v1.md";
/// Замороженный документ Stage 0.
pub const LEGACY_OUTPUT_PATH: &str = "docs/SPEC/ui-i18n-v0.md";
/// Версия документа.
pub const DOC_VERSION: &str = "v1";
/// Имя файла общих строк в каждой локали.
pub const UI_FILE: &str = "ui";
/// Имя файла статуса соединения хедера (`network.connection`).
pub const NETWORK_FILE: &str = "network";
/// Детерминированный вектор форматирования значений.
pub const FORMAT_VECTORS_PATH: &str = "docs/SPEC/vectors/ui-i18n-format.json";
/// Локали из ADR-PH-0007 §6.
pub const LOCALES: [&str; 3] = ["en", "ru", "zh"];
/// Элементы строки: статический заголовок и сообщение состояния.
pub const ELEMENTS: [&str; 2] = ["title", "message"];
/// Псевдо-состояние для статического заголовка блока.
pub const TITLE_STATE: &str = "default";
/// Состояние AI-8, для которого действует отдельная проверка честности.
pub const UNAVAILABLE_STATE: &str = "unavailable";
/// Локализованные маркеры `unavailable` — без них бейдж не считается явным.
pub const UNAVAILABLE_MARKERS: [(&str, &str); 3] = [
    ("en", "unavailable"),
    ("ru", "недоступно"),
    ("zh", "不可用"),
];
/// Терминологический глоссарий PayHorizon (ru — ARCHITECT/ADR, zh — криптотерминология).
/// Слова, отсутствующие в ADR-PH-0007 §6, помечены как proposal в спеке v1.
pub const GLOSSARY: [(&str, &str, &str, &str); 16] = [
    ("witness", "witness", "свидетель", "见证人"),
    (
        "witness-round",
        "witness round",
        "witness-раунд",
        "见证人轮次",
    ),
    ("anchor", "anchor", "якор (якорь)", "锚点"),
    ("source chain", "source chain", "source chain", "源链"),
    ("beacon", "beacon", "маяк", "信标"),
    ("round", "round", "раунд", "轮次"),
    ("fee", "fee", "fee (комиссия)", "手续费"),
    ("escrow", "escrow", "escrow", "托管"),
    (
        "delegation",
        "delegation",
        "делегирован (делегирование)",
        "委托",
    ),
    ("agent", "agent", "агент", "智能体"),
    (
        "threshold-bls",
        "threshold BLS",
        "пороговая BLS",
        "门限 BLS",
    ),
    ("accumulator", "accumulator", "аккумулятор", "累加器"),
    ("finality", "finality", "финальность", "最终性"),
    (
        "palette",
        "command palette",
        "командная палитра",
        "命令面板",
    ),
    ("provenance", "source", "источник", "来源"),
    ("unavailable", "unavailable", "недоступно", "不可用"),
];

/// Ссылки строк на термины глоссария: точный ключ → id термина из `GLOSSARY`.
/// Паритет-гейт требует наличия термина во всех трёх локалях для каждого ключа.
pub const GLOSSARY_REFS: [(&str, &str); 10] = [
    ("explorer.witness-rounds.title.default", "witness-round"),
    (
        "explorer.witness-rounds.message.unavailable",
        "witness-round",
    ),
    ("explorer.anchors.title.default", "anchor"),
    ("explorer.anchors.message.unavailable", "anchor"),
    (
        "explorer.source-chain-browser.title.default",
        "source chain",
    ),
    ("wallet.witness-fee-report.title.default", "fee"),
    ("agent-console.delegation-graph.title.default", "delegation"),
    ("agent-console.escrow-timeline.title.default", "escrow"),
    ("ui.palette.title.default", "palette"),
    ("ui.command.wallet.fee.default", "fee"),
];

/// 68 ключей слоя интерактивности (U08), перенесённых из `ph_ui_interactivity::i18n::ENTRIES`.
pub const UI_LEGACY_KEYS: [&str; 68] = [
    "screen.explorer",
    "screen.agent-console",
    "screen.wallet",
    "screen.network-health",
    "command.explorer.open-tx",
    "command.explorer.open-agent",
    "command.explorer.anchors",
    "command.agent.inspector",
    "command.agent.graph",
    "command.agent.escrow",
    "command.wallet.balances",
    "command.wallet.fee",
    "command.wallet.rotate-key",
    "command.health.vrf",
    "command.health.threshold",
    "command.health.anchor-lag",
    "search.tx",
    "search.agent",
    "search.anchor",
    "action.toggle-theme",
    "action.switch-locale",
    "action.repeat",
    "action.help",
    "palette.title",
    "palette.placeholder",
    "palette.group.screens",
    "palette.group.commands",
    "palette.group.search",
    "palette.group.actions",
    "palette.empty",
    "palette.unavailable",
    "palette.hint",
    "palette.open",
    "palette.close",
    "palette.results",
    "hotkey.legend.title",
    "hotkey.legend.close",
    "hotkey.open-palette",
    "hotkey.toggle-help",
    "hotkey.close",
    "hotkey.up",
    "hotkey.down",
    "hotkey.execute",
    "hotkey.screens",
    "hotkey.toggle-theme",
    "hotkey.switch-locale",
    "hotkey.repeat",
    "hotkey.tab",
    "live.connected",
    "live.offline",
    "live.unavailable",
    "live.reconnect",
    "live.degraded",
    "live.last_update",
    "live.offline_banner",
    "a11y.skip",
    "a11y.nav",
    "a11y.status",
    "state.loading",
    "state.empty",
    "state.partial",
    "state.error",
    "state.offline",
    "state.unavailable",
    "state.ready",
    "common.source",
    "common.retry",
    "common.refresh",
];

/// Дополнительные ключи хрома UI (тулбар, темы, статус адаптера).
pub const UI_EXTRA_KEYS: [&str; 4] = [
    "common.language",
    "theme.dark",
    "theme.light",
    "adapter.disconnected",
];

/// Коды типизированной ошибки адаптера (`ph_ui_states::ERROR_CODES`).
pub const UI_ERROR_CODES: [&str; 5] = [
    "DATA_SOURCE",
    "DECODE",
    "TIMEOUT",
    "TRANSPORT",
    "VALIDATION",
];

/// Ключи `ui.*`, обязанные нести локализованный маркер `unavailable` и не содержать цифр.
pub const UNAVAILABLE_UI_KEYS: [&str; 3] = [
    "ui.palette.unavailable.default",
    "ui.live.unavailable.default",
    "ui.state.unavailable.default",
];

/// Один прочитанный файл локали.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocaleFile {
    pub locale: String,
    pub screen: String,
    pub path: String,
    pub entries: BTreeMap<String, String>,
}

/// Все файлы трёх локалей.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Catalog {
    pub files: Vec<LocaleFile>,
}

pub fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn locale_rel_path(locale: &str, screen: &str) -> String {
    format!("{I18N_DIR}/{locale}/{screen}.toml")
}

/// Ключ общих строк UI из единственного источника `ui.toml`.
pub fn ui_key(legacy: &str) -> String {
    format!("ui.{legacy}.{TITLE_STATE}")
}

/// Ожидаемые ключи в детерминированном порядке: сначала 112 ключей экранов
/// (`title.default` + 6 состояний на блок), затем 77 ключей `ui.*` из U09.
pub fn expected_keys() -> Vec<String> {
    let mut keys = Vec::new();
    for screen in screens() {
        for block in screen.blocks {
            keys.push(format!("{}.{}.title.{}", screen.id, block.id, TITLE_STATE));
            for state in STATE_IDS {
                keys.push(format!("{}.{}.message.{}", screen.id, block.id, state));
            }
        }
    }
    for legacy in UI_LEGACY_KEYS {
        keys.push(ui_key(legacy));
    }
    for extra in UI_EXTRA_KEYS {
        keys.push(ui_key(extra));
    }
    for code in UI_ERROR_CODES {
        keys.push(ui_key(&format!("error.{code}")));
    }
    keys.push("network.connection.title.default".to_owned());
    keys.push("network.connection.message.unavailable".to_owned());
    keys
}

fn valid_name(part: &str) -> bool {
    !part.is_empty()
        && part
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// Ключ экрана — ровно 4 сегмента `screen.block.element.state`; ключ общих строк —
/// `ui.<...>.default` (не менее 4 сегментов, конечный `default`, U09).
pub fn valid_key(key: &str) -> bool {
    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() < 4 {
        return false;
    }
    if parts[0] == "ui" {
        return parts.len() >= 4
            && parts[parts.len() - 1] == TITLE_STATE
            && parts[1..parts.len() - 1]
                .iter()
                .all(|part| valid_name(part));
    }
    if parts[0] == NETWORK_FILE {
        return parts.len() >= 4
            && parts[1..parts.len() - 1]
                .iter()
                .all(|part| valid_name(part))
            && ((parts[parts.len() - 2] == "message"
                && STATE_IDS.contains(&parts[parts.len() - 1]))
                || (parts[parts.len() - 2] == "title" && parts[parts.len() - 1] == TITLE_STATE));
    }
    if parts.len() != 4
        || !screens().iter().any(|screen| screen.id == parts[0])
        || !valid_name(parts[1])
    {
        return false;
    }
    match parts[2] {
        "title" => parts[3] == TITLE_STATE,
        "message" => STATE_IDS.contains(&parts[3]),
        _ => false,
    }
}

fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut escaped = false;
    for (index, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..index],
            _ => {}
        }
    }
    line
}

fn parse_value(raw: &str) -> Result<String, String> {
    let inner = raw.strip_prefix('"').ok_or_else(|| {
        "значение должно быть строкой в кавычках (float/int запрещены)".to_owned()
    })?;
    let inner = inner
        .strip_suffix('"')
        .ok_or_else(|| "незакрытая строка".to_owned())?;
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Err("неожидаемая кавычка внутри строки".to_owned()),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => return Err(format!("неподдерживаемый escape \\{other}")),
                None => return Err("завершающий backslash".to_owned()),
            },
            _ => out.push(ch),
        }
    }
    Ok(out)
}

/// Парсер ограниченного подмножества TOML: только `key = "value"` и комментарии.
pub fn parse(input: &str) -> Result<BTreeMap<String, String>, Vec<String>> {
    let mut errors = Vec::new();
    let mut entries = BTreeMap::new();
    for (index, raw) in input.lines().enumerate() {
        let line_no = index + 1;
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            errors.push(format!("строка {line_no}: ожидается key = \"value\""));
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key.is_empty() {
            errors.push(format!("строка {line_no}: пустой ключ"));
            continue;
        }
        if entries.contains_key(key) {
            errors.push(format!("строка {line_no}: дублирующийся ключ {key}"));
            continue;
        }
        match parse_value(value) {
            Ok(value) => {
                if value.is_empty() {
                    errors.push(format!("строка {line_no}: пустое значение {key}"));
                } else {
                    entries.insert(key.to_owned(), value);
                }
            }
            Err(error) => errors.push(format!("строка {line_no}: {key}: {error}")),
        }
    }
    if errors.is_empty() {
        Ok(entries)
    } else {
        Err(errors)
    }
}

/// Прочитать все 18 файлов локалей (4 экрана + `ui.toml` + `network.toml` × 3 локали).
pub fn load(root: &Path) -> Result<Catalog, Vec<String>> {
    let mut errors = Vec::new();
    let mut files = Vec::new();
    for locale in LOCALES {
        for screen in screens() {
            let relative = locale_rel_path(locale, screen.id);
            let path = root.join(&relative);
            match fs::read_to_string(&path) {
                Ok(text) => match parse(&text) {
                    Ok(entries) => files.push(LocaleFile {
                        locale: locale.to_owned(),
                        screen: screen.id.to_owned(),
                        path: relative,
                        entries,
                    }),
                    Err(parse_errors) => errors.extend(
                        parse_errors
                            .into_iter()
                            .map(|error| format!("{relative}: {error}")),
                    ),
                },
                Err(error) => errors.push(format!("{}: {error}", path.display())),
            }
        }
        for extra in [UI_FILE, NETWORK_FILE] {
            let relative = locale_rel_path(locale, extra);
            let path = root.join(&relative);
            match fs::read_to_string(&path) {
                Ok(text) => match parse(&text) {
                    Ok(entries) => files.push(LocaleFile {
                        locale: locale.to_owned(),
                        screen: extra.to_owned(),
                        path: relative,
                        entries,
                    }),
                    Err(parse_errors) => errors.extend(
                        parse_errors
                            .into_iter()
                            .map(|error| format!("{relative}: {error}")),
                    ),
                },
                Err(error) => errors.push(format!("{}: {error}", path.display())),
            }
        }
    }
    if errors.is_empty() {
        Ok(Catalog { files })
    } else {
        Err(errors)
    }
}

/// Компиляторно встроенный каталог: `include_str!` гарантирует, что бинарник
/// использует ровно те же TOML-файлы, что и parity-гейт (единственный источник).
fn embedded_files() -> [(&'static str, &'static str, &'static str); 18] {
    [
        (
            "en",
            "explorer",
            include_str!("../../../tools/design/i18n/en/explorer.toml"),
        ),
        (
            "en",
            "agent-console",
            include_str!("../../../tools/design/i18n/en/agent-console.toml"),
        ),
        (
            "en",
            "wallet",
            include_str!("../../../tools/design/i18n/en/wallet.toml"),
        ),
        (
            "en",
            "network-health",
            include_str!("../../../tools/design/i18n/en/network-health.toml"),
        ),
        (
            "en",
            UI_FILE,
            include_str!("../../../tools/design/i18n/en/ui.toml"),
        ),
        (
            "en",
            NETWORK_FILE,
            include_str!("../../../tools/design/i18n/en/network.toml"),
        ),
        (
            "ru",
            "explorer",
            include_str!("../../../tools/design/i18n/ru/explorer.toml"),
        ),
        (
            "ru",
            "agent-console",
            include_str!("../../../tools/design/i18n/ru/agent-console.toml"),
        ),
        (
            "ru",
            "wallet",
            include_str!("../../../tools/design/i18n/ru/wallet.toml"),
        ),
        (
            "ru",
            "network-health",
            include_str!("../../../tools/design/i18n/ru/network-health.toml"),
        ),
        (
            "ru",
            UI_FILE,
            include_str!("../../../tools/design/i18n/ru/ui.toml"),
        ),
        (
            "ru",
            NETWORK_FILE,
            include_str!("../../../tools/design/i18n/ru/network.toml"),
        ),
        (
            "zh",
            "explorer",
            include_str!("../../../tools/design/i18n/zh/explorer.toml"),
        ),
        (
            "zh",
            "agent-console",
            include_str!("../../../tools/design/i18n/zh/agent-console.toml"),
        ),
        (
            "zh",
            "wallet",
            include_str!("../../../tools/design/i18n/zh/wallet.toml"),
        ),
        (
            "zh",
            "network-health",
            include_str!("../../../tools/design/i18n/zh/network-health.toml"),
        ),
        (
            "zh",
            UI_FILE,
            include_str!("../../../tools/design/i18n/zh/ui.toml"),
        ),
        (
            "zh",
            NETWORK_FILE,
            include_str!("../../../tools/design/i18n/zh/network.toml"),
        ),
    ]
}

static EMBEDDED: OnceLock<Catalog> = OnceLock::new();

/// Каталог строк, встроенный в бинарник; идентичен `load(workspace_root())`.
pub fn embedded_catalog() -> &'static Catalog {
    EMBEDDED.get_or_init(|| {
        let mut files = Vec::new();
        for (locale, screen, text) in embedded_files() {
            let entries = parse(text).expect("встроенный TOML валиден");
            files.push(LocaleFile {
                locale: locale.to_owned(),
                screen: screen.to_owned(),
                path: locale_rel_path(locale, screen),
                entries,
            });
        }
        Catalog { files }
    })
}

/// Локализованный текст по ключу из единственного источника, без IO и аллокаций.
pub fn text(locale: &str, key: &str) -> Option<&'static str> {
    embedded_catalog()
        .files
        .iter()
        .filter(|file| file.locale == locale)
        .find_map(|file| file.entries.get(key))
        .map(String::as_str)
}

/// Текст общего ключа UI по короткому имени (`palette.title` → `ui.palette.title.default`).
pub fn ui_text(locale: &str, legacy: &str) -> Option<&'static str> {
    text(locale, &ui_key(legacy))
}

/// Строка термина из `GLOSSARY` для заданной локали (до пояснения в скобках).
pub fn glossary_term(locale: &str, term_id: &str) -> Option<&'static str> {
    let index = LOCALES.iter().position(|id| *id == locale)?;
    GLOSSARY
        .iter()
        .find(|(id, _, _, _)| *id == term_id)
        .map(|entry| {
            [entry.1, entry.2, entry.3][index]
                .split(" (")
                .next()
                .unwrap_or("")
        })
}

fn keys_of(files: &[LocaleFile], locale: &str) -> BTreeSet<String> {
    files
        .iter()
        .filter(|file| file.locale == locale)
        .flat_map(|file| file.entries.keys().cloned())
        .collect()
}

fn marker_for(locale: &str) -> &'static str {
    UNAVAILABLE_MARKERS
        .iter()
        .find(|(id, _)| *id == locale)
        .map(|(_, marker)| *marker)
        .unwrap_or("unavailable")
}

/// Паритет ключей трёх локалей и все инварианты контура.
pub fn validate(catalog: &Catalog) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    let expected: BTreeSet<String> = expected_keys().into_iter().collect();

    for file in &catalog.files {
        if !LOCALES.contains(&file.locale.as_str()) {
            errors.push(format!("{}: неизвестная локаль {}", file.path, file.locale));
        }
        for (key, value) in &file.entries {
            if !valid_key(key) {
                errors.push(format!("{}: неверный формат ключа {}", file.path, key));
            }
            let scope = key.split('.').next().unwrap_or_default();
            let owner = match scope {
                "ui" => UI_FILE,
                "network" => NETWORK_FILE,
                other => other,
            };
            if owner != file.screen {
                errors.push(format!(
                    "{}: ключ {} относится к {}, а не к {}",
                    file.path, key, owner, file.screen
                ));
            }
            if value.is_empty() {
                errors.push(format!("{}: пустое значение {}", file.path, key));
            }
            if key.ends_with(&format!(".message.{UNAVAILABLE_STATE}"))
                || UNAVAILABLE_UI_KEYS.contains(&key.as_str())
            {
                let marker = marker_for(&file.locale);
                if !value.to_lowercase().contains(marker) {
                    errors.push(format!(
                        "{}: {} без маркера \"{}\" (AI-8)",
                        file.path, key, marker
                    ));
                }
                if value.chars().any(|ch| ch.is_ascii_digit()) {
                    errors.push(format!(
                        "{}: {} содержит цифру — фиктивное значение (AI-8, V-UI-02)",
                        file.path, key
                    ));
                }
            }
            for (ref_key, term_id) in GLOSSARY_REFS {
                if key == ref_key {
                    if let Some(term) = glossary_term(&file.locale, term_id) {
                        if !value.to_lowercase().contains(&term.to_lowercase()) {
                            errors.push(format!(
                                "{}: {} в локали {} не содержит термин глоссария \"{}\" ({})",
                                file.path, key, file.locale, term, term_id
                            ));
                        }
                    }
                }
            }
        }
    }

    for locale in LOCALES {
        let actual = keys_of(&catalog.files, locale);
        for key in expected.difference(&actual) {
            errors.push(format!("локаль {locale}: отсутствует ключ {key}"));
        }
        for key in actual.difference(&expected) {
            errors.push(format!("локаль {locale}: лишний ключ {key}"));
        }
    }

    let baseline = keys_of(&catalog.files, LOCALES[0]);
    for locale in LOCALES.iter().skip(1) {
        let actual = keys_of(&catalog.files, locale);
        for key in baseline.difference(&actual) {
            errors.push(format!(
                "паритет: {key} есть в {}, нет в {locale}",
                LOCALES[0]
            ));
        }
        for key in actual.difference(&baseline) {
            errors.push(format!(
                "паритет: {key} есть в {locale}, нет в {}",
                LOCALES[0]
            ));
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Детерминированная проекция модели в `docs/SPEC/ui-i18n-v1.md`.
pub fn format_ui_i18n() -> String {
    let mut out = String::new();
    let total = expected_keys().len();

    let _ = writeln!(
        out,
        "# PayHorizon — i18n-контур {DOC_VERSION} (PH-S0-U03, PH-S4B-U09)"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** Stage 4B — реализовано стек-независимо (PH-S4B-U09); v0 ([`ui-i18n-v0.md`](ui-i18n-v0.md)) остаётся снимком Stage 0."
    );
    let _ = writeln!(
        out,
        "> **Сгенерировано:** `cargo run -p ph_i18n` из [`crates/ph_i18n`](../../crates/ph_i18n). Не редактировать вручную."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md) §6; [ARCHITECT.md](../../analytics/ARCHITECT.md) §14; [карта экранов v0](ui-screens-v0.md) (PH-S0-U02); [промпты Stage 1 §3](../../analytics/prompt-stage1.md)."
    );
    let _ = writeln!(
        out,
        "> **Honesty:** стек рендеринга не выбран (ADR-PH-0008 отложен, триггер PH-S4B-U11 не закрыт); глоссарий — proposal, т.к. ADR фиксирует только требование en/ru/zh и паритет."
    );
    let _ = writeln!(
        out,
        "> **AI-8:** `unavailable` / `недоступно` / `不可用` — явный локализованный бейдж, без чисел и заглушек; provenance (`txid`, `round`, `anchor_id`, метрики) не переводится и не форматируется."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 1. Единый источник и формат ключей");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Артефакт | Роль | Правило |");
    let _ = writeln!(out, "|---|---|---|");
    let _ = writeln!(
        out,
        "| [`tools/design/i18n/{{en,ru,zh}}/`](../../tools/design/i18n) | 18 плоских TOML-файлов: 4 экрана + `ui.toml` + `network.toml` на локаль | редактируются вручную, единственный источник строк |"
    );
    let _ = writeln!(
        out,
        "| [`crates/ph_i18n`](../../crates/ph_i18n) | парсер, `include_str!`-каталог, валидатор, форматтер, parity-гейт, линт хардкода, генератор | редактируется вручную |"
    );
    let _ = writeln!(
        out,
        "| [`tools/design/i18n/format.js`](../../tools/design/i18n/format.js) | детерминированный JS-форматтер чисел/сумм/дат/байтов | генерируется, `--check` в CI |"
    );
    let _ = writeln!(
        out,
        "| [`ui-i18n-v1.md`](ui-i18n-v1.md) | детерминированная проекция модели | генерируется, ручные правки запрещены; `--check` в CI |"
    );
    let _ = writeln!(
        out,
        "| [`ui-screens-v0.md`](ui-screens-v0.md) | источник идентификаторов экранов и блоков (PH-S0-U02) | редактируется только через `ph_ui_screens` |"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Формат файла — `key = \"value\"`, комментарии `#`, плоские ключи без секций. Float, целые, wall-clock и случайность в модели запрещены."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "**Грамматика ключа** — 4 сегмента, разделённые точкой: `screen.block.element.state` (экраны U04–U07) или `ui.<group>.<element>.default` (общие подписи, состояния, `DataState`, `UiError`, палитра ⌘K, hotkeys, live-слой, a11y)."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Сегмент | Допустимые значения |");
    let _ = writeln!(out, "|---|---|");
    let _ = writeln!(
        out,
        "| `screen` | `explorer`, `agent-console`, `wallet`, `network-health` (ARCHITECT §14) |"
    );
    let _ = writeln!(out, "| `block` | идентификатор блока из `ph_ui_screens` |");
    let _ = writeln!(
        out,
        "| `element` | `title` / `message` для `screen`; имя элемента для `ui` |"
    );
    let _ = writeln!(
        out,
        "| `state` | `default` только для `title` и `ui.*`; для `message` — `empty`, `error`, `loading`, `offline`, `partial`, `unavailable` |"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Примеры: `explorer.witness-rounds.message.unavailable = \"Witness rounds unavailable\"`; `ui.palette.title.default = \"Command palette\"`; `ui.error.TIMEOUT.default = \"Request timed out\"`."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "**Инвентарь ключей** (на локаль):");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Источник | Ключей на локаль |");
    let _ = writeln!(out, "|---|---:|");
    let mut total_blocks = 0;
    for screen in screens() {
        let blocks = screen.blocks.len();
        total_blocks += blocks;
        let _ = writeln!(
            out,
            "| {} (`{}`) | {} |",
            screen.title,
            screen.id,
            blocks * (ELEMENTS.len() + STATE_IDS.len() - 1)
        );
    }
    let screen_count = total_blocks * (ELEMENTS.len() + STATE_IDS.len() - 1);
    let ui_count = UI_LEGACY_KEYS.len() + UI_EXTRA_KEYS.len() + UI_ERROR_CODES.len();
    let network_count = expected_keys().len() - screen_count - ui_count;
    let _ = writeln!(out, "| Общие строки (`ui.toml`) | {ui_count} |");
    let _ = writeln!(
        out,
        "| Статус соединения (`network.toml`) | {network_count} |"
    );
    let _ = writeln!(out, "| **Итого** | **{total}** |");
    let _ = writeln!(out);

    let _ = writeln!(out, "## 2. Локали, глоссарий и ссылки из строк");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Локали: `en`, `ru`, `zh` — из одного источника (ADR-PH-0007 §6). Паритет проверяется по множеству ключей, а не по тексту: переводы обязаны существовать во всех трёх локалях."
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Термин | en | ru | zh |");
    let _ = writeln!(out, "|---|---|---|---|");
    for (term, en, ru, zh) in GLOSSARY {
        let _ = writeln!(out, "| `{term}` | {en} | {ru} | {zh} |");
    }
    let _ = writeln!(out);
    let _ = writeln!(out, "**Ссылки строк на глоссарий** (проверяются `check_i18n_parity` на совпадение термина во всех локалях):");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Ключ | Термин глоссария |");
    let _ = writeln!(out, "|---|---|");
    for (ref_key, term) in GLOSSARY_REFS {
        let _ = writeln!(out, "| `{ref_key}` | `{term}` |");
    }
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Правила: ru использует терминологию ARCHITECT/ADR (свидетель, witness-раунд, якорь, source chain); zh использует устоявшуюся криптотерминологию (见证人, 见证人轮次, 锚点, 源链). Числа и идентификаторы в строках не подставляются — значения приходят из источников PH-S0-U02 (AI-8), строки описывают только состояние."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 3. Запрет хардкода строк");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Ни один компонент не содержит локализуемых текстовых констант: каждая отображаемая строка берётся по ключу `screen.block.element.state` или `ui.<group>.<element>.default` из [`ph_i18n::text`](../../crates/ph_i18n/src/lib.rs) (компиляторно встроенный каталог `include_str!`)."
    );
    let _ = writeln!(
        out,
        "Блокирующий линт `cargo run -p ph_i18n --bin check_i18n_hardcode` сканирует HTML/JS/Rust в `tools/design/` и `crates/ph_ui_*`. Исключения (не переводятся по спеке v0 §3): технические идентификаторы `txid`, `anchor_id`, `dht_key`, `prometheus_metric`, `dht://`/`chain://`/`mock://`, `var(--ph-*)`, CSS-классы/атрибуты, коды локалей/тем/экранов, `PH-S4B-*`, `ERROR_CODES` и имена метрик/команд."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 4. Форматирование значений");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Общий детерминированный форматтер (`ph_i18n::format` и [`format.js`](../../tools/design/i18n/format.js)): только целочисленные входы, без float, wall-clock и `Intl`. Числа: разделитель разрядов `,` (en), U+00A0 (ru), `,` (zh); десятичный разделитель `.` / `,` / `.`. Суммы — из младших единиц (`minor_units`), даты/времена — из UTC ISO-8601 (`YYYY-MM-DD HH:MM:SS` для en/zh, `DD.MM.YYYY HH:MM:SS` для ru), байты — целочисленное деление по 1024 с локализованными единицами. Золотые векторы: [`ui-i18n-format.json`](vectors/ui-i18n-format.json). **Provenance не форматируется и не переводится.**"
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 5. Паритет-гейт и состояния DataState");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Команда | Назначение |");
    let _ = writeln!(out, "|---|---|");
    let _ = writeln!(
        out,
        "| `cargo run -p ph_i18n` | регенерация документа и `format.js` |"
    );
    let _ = writeln!(
        out,
        "| `cargo run -p ph_i18n -- --check` | сверка документа и `format.js` (exit 2 при расхождении) |"
    );
    let _ = writeln!(
        out,
        "| `cargo run -p ph_i18n --bin check_i18n_parity` | паритет всех {total} ключей en/ru/zh, маркеры `unavailable`, термины глоссария (exit 2) |"
    );
    let _ = writeln!(
        out,
        "| `cargo run -p ph_i18n --bin check_i18n_hardcode` | запрет хардкода отображаемых строк (exit 2) |"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Все 7 состояний `DataState` (`loading`, `empty`, `partial`, `error`, `offline`, `unavailable`, `ready`) и 5 кодов `UiError` (`DATA_SOURCE`, `DECODE`, `TIMEOUT`, `TRANSPORT`, `VALIDATION`) локализованы в трёх локалях. Гейт отвергает отсутствующие и лишние ключи, дубликаты, пустые значения, ключи вне грамматики, сообщения `unavailable` без локализованного маркера и с цифрами (фиктивные значения, AI-8 / V-UI-02). Вывод детерминирован: множества проецируются через `BTreeSet`."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 6. Definition of Done и связи");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- [x] 18 файлов локалей, {total} ключей на локаль: {screen_count} экранов + {ui_count} общих + {network_count} статуса соединения."
    );
    let _ = writeln!(
        out,
        "- [x] Паритет en/ru/zh и глоссарий — блокирующий CI-gate."
    );
    let _ = writeln!(
        out,
        "- [x] Линт запрета хардкода строк — блокирующий CI-gate."
    );
    let _ = writeln!(
        out,
        "- [x] Форматтер чисел/сумм/дат/байтов + золотые векторы."
    );
    let _ = writeln!(out, "- [x] Документ генерируется и проверяется `--check`.");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- PH-S0-U01 — токены; PH-S0-U02 — карта экранов; PH-S0-U03 — контур v0; PH-S0-U04/U05 — матрица стека и QA-базлайн; PH-S4B-U01..U08 — компоненты и экраны; PH-S4B-U09 — этот work-item; PH-S4B-S10 — QA-гейты."
    );
    let _ = writeln!(
        out,
        "- PH-S0-O08 / PH-T-OPS03 — CI-джоба `i18n-parity-check` и `generated-files-check`."
    );

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_keys_cover_all_blocks_and_states() {
        let keys = expected_keys();
        assert_eq!(keys.len(), 191);
        assert_eq!(
            keys.iter()
                .filter(|key| {
                    !key.starts_with("ui.")
                        && !key.starts_with("network.")
                        && key.contains(".title.")
                })
                .count(),
            16
        );
        for state in STATE_IDS {
            let expected = if state == UNAVAILABLE_STATE { 17 } else { 16 };
            assert_eq!(
                keys.iter()
                    .filter(|key| key.ends_with(&format!(".message.{state}")))
                    .count(),
                expected
            );
        }
        assert_eq!(keys.iter().filter(|key| key.starts_with("ui.")).count(), 77);
        assert!(keys.iter().all(|key| valid_key(key)));
    }

    #[test]
    fn key_grammar_rejects_bad_shapes() {
        assert!(!valid_key("explorer.dht-map.title.loading"));
        assert!(!valid_key("explorer.dht-map.message.default"));
        assert!(!valid_key("explorer.dht-map.badge.loading"));
        assert!(!valid_key("explorer.dht-map.message.unknown"));
        assert!(!valid_key("explorer.dht-map.message"));
        assert!(!valid_key("ui.palette.title.loading"));
        assert!(!valid_key("other.palette.title.default"));
    }

    #[test]
    fn parser_rejects_duplicates_non_strings_and_unterminated_values() {
        let errors =
            parse("a.b.title.default = \"x\"\na.b.title.default = \"y\"").expect_err("дубликат");
        assert!(errors.iter().any(|error| error.contains("дублирующийся")));
        let errors = parse("a.b.title.default = 1.5").expect_err("float");
        assert!(errors.iter().any(|error| error.contains("строкой")));
        let errors = parse("a.b.title.default = \"x").expect_err("незакрытая строка");
        assert!(errors.iter().any(|error| error.contains("незакрытая")));
        let parsed = parse("# comment\na.b.title.default = \"x # y\"\n").unwrap();
        assert_eq!(parsed["a.b.title.default"], "x # y");
    }

    #[test]
    fn embedded_catalog_matches_expected_keys() {
        let catalog = embedded_catalog();
        assert_eq!(catalog.files.len(), 18);
        assert!(validate(catalog).is_ok(), "{:?}", validate(catalog).err());
        assert_eq!(
            text("en", "ui.palette.title.default"),
            Some("Command palette")
        );
        assert_eq!(ui_text("ru", "common.retry"), Some("Повторить"));
        assert_eq!(ui_text("zh", "state.unavailable"), Some("不可用"));
        assert_eq!(
            text("en", "ui.error.VALIDATION.default"),
            Some("Validation rejected")
        );
    }

    #[test]
    fn generator_is_deterministic_and_covers_sections() {
        let first = format_ui_i18n();
        assert_eq!(first, format_ui_i18n());
        for section in [
            "## 1. Единый источник и формат ключей",
            "## 2. Локали, глоссарий и ссылки из строк",
            "## 3. Запрет хардкода строк",
            "## 4. Форматирование значений",
            "## 5. Паритет-гейт и состояния DataState",
            "## 6. Definition of Done и связи",
        ] {
            assert!(first.contains(section), "нет раздела {section}");
        }
        for screen in screens() {
            assert!(first.contains(screen.id));
        }
        for (_, _, ru, zh) in GLOSSARY {
            assert!(first.contains(ru));
            assert!(first.contains(zh));
        }
    }
}

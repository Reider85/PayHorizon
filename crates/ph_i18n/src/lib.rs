#![forbid(unsafe_code)]

//! # PH-S0-U03 — i18n-контур en/ru/zh и parity-гейт
//!
//! **README / метаданные артефакта.**
//!
//! Промпт (`analytics/prompt-stage0.md`, PH-S0-U03) требует строки для четырёх
//! экранов на трёх языках из одного источника (ADR-PH-0007 §6), паритет ключей —
//! CI-gate. Здесь единый источник — плоские TOML-файлы
//! `tools/design/i18n/{en,ru,zh}/{screen}.toml`; Rust-крейт `ph_i18n` их читает,
//! валидирует, сравнивает множества ключей и детерминированно генерирует
//! `docs/SPEC/ui-i18n-v0.md`. Стек рендеринга не выбирается (ADR-PH-0008 отложен).
//!
//! Запуск: `cargo run -p ph_i18n` (генерация), `cargo run -p ph_i18n -- --check`
//! (сверка документа), `cargo run -p ph_i18n --bin check_i18n_parity` (паритет).
//!
//! Детерминизм: без RNG, wall-clock, float и сортировки по хеш-таблицам — все
//! множества проецируются через `BTreeSet`/`BTreeMap`.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use ph_ui_screens::{screens, STATE_IDS};

/// Директория с исходниками строк.
pub const I18N_DIR: &str = "tools/design/i18n";
/// Генерируемый документ.
pub const OUTPUT_PATH: &str = "docs/SPEC/ui-i18n-v0.md";
/// Версия документа.
pub const DOC_VERSION: &str = "v0";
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
/// Терминологический глоссарий (proposal: точные слова не зафиксированы ADR).
pub const GLOSSARY: [(&str, &str, &str, &str); 10] = [
    ("witness", "witness", "свидетель", "见证人"),
    ("anchor", "anchor", "якорь", "锚点"),
    (
        "source chain",
        "source chain",
        "source chain (исходная цепочка)",
        "源链",
    ),
    ("beacon", "beacon", "маяк", "信标"),
    ("round", "round", "раунд", "轮次"),
    ("fee", "fee", "комиссия", "手续费"),
    ("escrow", "escrow", "escrow", "托管"),
    ("delegation", "delegation", "делегирование", "委托"),
    ("agent", "agent", "агент", "智能体"),
    ("unavailable", "unavailable", "недоступно", "不可用"),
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

/// Ожидаемые ключи в детерминированном порядке: сначала `title.default`,
/// затем сообщения всех шести состояний данных из PH-S0-U02.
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
    keys
}

fn valid_name(part: &str) -> bool {
    !part.is_empty()
        && part
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '_' || ch == '-')
}

/// Ключ обязан иметь ровно четыре сегмента: screen, block, element, state.
pub fn valid_key(key: &str) -> bool {
    let parts: Vec<&str> = key.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    if !valid_name(parts[0]) || !valid_name(parts[1]) {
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

/// Прочитать все 12 файлов локалей.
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
    }
    if errors.is_empty() {
        Ok(Catalog { files })
    } else {
        Err(errors)
    }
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
            let screen = key.split('.').next().unwrap_or_default();
            if screen != file.screen {
                errors.push(format!(
                    "{}: ключ {} относится к экрану {}, а не к {}",
                    file.path, key, screen, file.screen
                ));
            }
            if value.is_empty() {
                errors.push(format!("{}: пустое значение {}", file.path, key));
            }
            if key.ends_with(&format!(".message.{UNAVAILABLE_STATE}")) {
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

/// Детерминированная проекция модели в `docs/SPEC/ui-i18n-v0.md`.
pub fn format_ui_i18n() -> String {
    let mut out = String::new();

    let _ = writeln!(out, "# PayHorizon — i18n-контур {DOC_VERSION} (PH-S0-U03)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "> **Версия:** {DOC_VERSION}. **Статус:** Stage 0 — реализовано (PH-S0-U03)."
    );
    let _ = writeln!(
        out,
        "> **Сгенерировано:** `cargo run -p ph_i18n` из [`crates/ph_i18n`](../../crates/ph_i18n). Не редактировать вручную."
    );
    let _ = writeln!(
        out,
        "> **Основание:** [ADR-PH-0007](../../docs/ADR/ADR-PH-0007-ui-design-system.md) §6; [ARCHITECT.md](../../analytics/ARCHITECT.md) §14; [карта экранов v0](ui-screens-v0.md) (PH-S0-U02); [промпт PH-S0-U03](../../analytics/prompt-stage0.md)."
    );
    let _ = writeln!(
        out,
        "> **Honesty:** стек рендеринга не выбран (ADR-PH-0008 отложен); слова глоссария — proposal, т.к. ADR фиксирует только требование en/ru/zh и паритет."
    );
    let _ = writeln!(
        out,
        "> **AI-8:** `unavailable` — явный локализованный бейдж, без чисел и заглушек; каждое сообщение относится к блоку из карты экранов PH-S0-U02."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 1. Единый источник и формат ключей");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Артефакт | Роль | Правило |");
    let _ = writeln!(out, "|---|---|---|");
    let _ = writeln!(
        out,
        "| [`tools/design/i18n/{{en,ru,zh}}/`](../../tools/design/i18n) | 12 плоских TOML-файлов: по одному на экран и локаль | редактируются вручную |"
    );
    let _ = writeln!(
        out,
        "| [`crates/ph_i18n`](../../crates/ph_i18n) | парсер, валидатор, parity-гейт, генератор | редактируется вручную |"
    );
    let _ = writeln!(
        out,
        "| [`ui-i18n-v0.md`](ui-i18n-v0.md) | детерминированная проекция модели | генерируется, ручные правки запрещены; `--check` в CI |"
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
        "**Грамматика ключа:** `screen.block.element.state` — 4 сегмента, разделённые точкой:"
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
        "| `element` | `title` (статический заголовок) или `message` (сообщение состояния) |"
    );
    let _ = writeln!(
        out,
        "| `state` | `default` только для `title`; для `message` — `empty`, `error`, `loading`, `offline`, `partial`, `unavailable` |"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Пример: `explorer.witness-rounds.message.unavailable = \"Witness proof unavailable\"`."
    );
    let _ = writeln!(out);

    let _ = writeln!(
        out,
        "**Инвентарь ключей** (7 на блок: 1 заголовок + 6 состояний):"
    );
    let _ = writeln!(out);
    let _ = writeln!(out, "| Экран | Блоков | Ключей на локаль |");
    let _ = writeln!(out, "|---|---:|---:|");
    let mut total_blocks = 0;
    for screen in screens() {
        let blocks = screen.blocks.len();
        total_blocks += blocks;
        let _ = writeln!(
            out,
            "| {} (`{}`) | {blocks} | {} |",
            screen.title,
            screen.id,
            blocks * (ELEMENTS.len() + STATE_IDS.len() - 1)
        );
    }
    let _ = writeln!(
        out,
        "| **Итого** | **{total_blocks}** | **{}** |",
        total_blocks * (ELEMENTS.len() + STATE_IDS.len() - 1)
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 2. Локали и терминология");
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
    let _ = writeln!(
        out,
        "Правила: ru использует терминологию ARCHITECT/ADR (свидетель, якорь, source chain); zh использует устоявшуюся криптотерминологию (见证人, 锚点, 源链). Числа и идентификаторы в строках не подставляются — значения приходят из источников PH-S0-U02 (AI-8), строки описывают только состояние."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 3. Запрет хардкода строк (вход в Stage 4B)");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Правило для будущих ревью Stage 4B: ни один компонент не содержит текстовых констант UI; каждая отображаемая строка берётся по ключу `screen.block.element.state`. Исключения — технические идентификаторы (txid, адреса, имена метрик), которые не являются переводами."
    );
    let _ = writeln!(
        out,
        "Honesty: на Stage 0 это правило зафиксировано в спеке; автоматический линт хардкода — вне scope и будет добавлен с выбором стека (ADR-PH-0008 amendment)."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 4. Паритет-гейт");
    let _ = writeln!(out);
    let _ = writeln!(out, "| Команда | Назначение |");
    let _ = writeln!(out, "|---|---|");
    let _ = writeln!(out, "| `cargo run -p ph_i18n` | регенерация документа |");
    let _ = writeln!(
        out,
        "| `cargo run -p ph_i18n -- --check` | сверка документа с генератором (exit 2 при расхождении) |"
    );
    let _ = writeln!(
        out,
        "| `cargo run -p ph_i18n --bin check_i18n_parity` | паритет ключей en/ru/zh (exit 2 при расхождении) |"
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "Гейт отвергает: отсутствующие и лишние ключи в любой локали, дубликаты, пустые значения, ключи вне грамматики, ключи с не тем экраном, сообщения `unavailable` без локализованного маркера и с цифрами (фиктивные значения, V-UI-02). Вывод детерминирован: множества проецируются через `BTreeSet`."
    );
    let _ = writeln!(out);

    let _ = writeln!(out, "## 5. Definition of Done и связи");
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- [x] 12 файлов локалей на 4 экрана, ключи `screen.block.element.state`."
    );
    let _ = writeln!(out, "- [x] Паритет множеств ключей en/ru/zh — CI-gate.");
    let _ = writeln!(out, "- [x] Документ генерируется и проверяется `--check`.");
    let _ = writeln!(
        out,
        "- [ ] Линт запрета хардкода строк — после выбора стека (Stage 4B)."
    );
    let _ = writeln!(out);
    let _ = writeln!(
        out,
        "- PH-S0-U01 — токены; PH-S0-U02 — карта экранов (источник идентификаторов); PH-S0-U03 — этот work-item; PH-S0-U04/U05 — матрица стека и QA-базлайн; PH-S4B-U09 — реализация i18n после выбора стека."
    );
    let _ = writeln!(
        out,
        "- PH-S0-O08 — CI-джобы `generated-files-check` и parity-гейт; PH-T-OPS03 — сопровождение."
    );

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_keys_cover_all_blocks_and_states() {
        let keys = expected_keys();
        assert_eq!(keys.len(), 112);
        assert_eq!(
            keys.iter().filter(|key| key.contains(".title.")).count(),
            16
        );
        for state in STATE_IDS {
            assert_eq!(
                keys.iter()
                    .filter(|key| key.ends_with(&format!(".message.{state}")))
                    .count(),
                16
            );
        }
        assert!(keys.iter().all(|key| valid_key(key)));
    }

    #[test]
    fn key_grammar_rejects_bad_shapes() {
        assert!(!valid_key("explorer.dht-map.title.loading"));
        assert!(!valid_key("explorer.dht-map.message.default"));
        assert!(!valid_key("explorer.dht-map.badge.loading"));
        assert!(!valid_key("explorer.dht-map.message.unknown"));
        assert!(!valid_key("explorer.dht-map.message"));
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
    fn generator_is_deterministic_and_covers_sections() {
        let first = format_ui_i18n();
        assert_eq!(first, format_ui_i18n());
        for section in [
            "## 1. Единый источник и формат ключей",
            "## 2. Локали и терминология",
            "## 3. Запрет хардкода строк (вход в Stage 4B)",
            "## 4. Паритет-гейт",
            "## 5. Definition of Done и связи",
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

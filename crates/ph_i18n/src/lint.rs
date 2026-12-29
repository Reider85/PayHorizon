//! PH-S4B-U09 — линт запрета хардкода отображаемых строк в UI.
//!
//! Отображаемые строки (текст HTML-узлов, `aria-label`, `placeholder`, `title`, `alt`,
//! fallback-подписи JS/Rust) обязаны браться из единственного источника
//! `tools/design/i18n/{en,ru,zh}/*.toml` (`ph_i18n::text`). Технические
//! идентификаторы (provenance, коды, имена файлов, служебные заметки) не переводятся.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use crate::{embedded_catalog, I18N_DIR, LOCALES};

/// Нарушение правила «строки только из i18n-контура».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardcodeViolation {
    pub path: String,
    pub line: usize,
    pub literal: String,
}

/// Точные технические строки, не являющиеся переводами (admins/DEV-метаданные и коды).
pub const TECHNICAL_ALLOWLIST: [&str; 20] = [
    "PayHorizon",
    "lang",
    "dark",
    "light",
    "en",
    "ru",
    "zh",
    "Explorer",
    "Agent console",
    "Wallet",
    "Network health",
    "DataState",
    "ValueWithSource",
    "unavailable",
    "partial",
    "offline",
    "error",
    "loading",
    "ready",
    "empty",
];

/// Каталоги UI, сканируемые линтом.
pub fn hardcode_lint_roots(root: &Path) -> Vec<PathBuf> {
    let mut paths = vec![
        root.join(I18N_DIR),
        root.join("tools/design/states"),
        root.join("tools/design/explorer"),
        root.join("tools/design/agent-console"),
        root.join("tools/design/wallet"),
        root.join("tools/design/network-health"),
        root.join("tools/design/interactivity"),
        root.join("tools/design/theme"),
        root.join("src/ui"),
    ];
    let crates_dir = root.join("crates");
    if let Ok(entries) = fs::read_dir(&crates_dir) {
        let mut ui_crates: Vec<PathBuf> = entries
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|path| {
                path.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.starts_with("ph_ui"))
            })
            .collect();
        ui_crates.sort();
        paths.extend(ui_crates);
    }
    paths
}

fn canonical_values() -> BTreeSet<String> {
    let mut set: BTreeSet<String> = BTreeSet::new();
    for file in &embedded_catalog().files {
        for value in file.entries.values() {
            set.insert(value.clone());
        }
    }
    for locale in LOCALES {
        for marker in crate::UNAVAILABLE_MARKERS {
            if marker.0 == locale {
                set.insert(marker.1.to_owned());
            }
        }
    }
    set
}

fn is_technical(literal: &str) -> bool {
    let trimmed = literal.trim();
    if trimmed.is_empty()
        || TECHNICAL_ALLOWLIST.contains(&trimmed)
        || trimmed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || "-_./:@#{}()+*≡⌘↑↓".contains(ch))
        || trimmed.starts_with("var(--ph-")
        || trimmed.starts_with("PH-S")
        || trimmed.starts_with("mock://")
        || trimmed.starts_with("chain://")
        || trimmed.starts_with("dht://")
    {
        return true;
    }
    // Технические служебные заметки в подвалах/подзаголовках (не продуктовая копия).
    let technical_words = [
        "stack-independent",
        "proposal",
        "Planned",
        "PNG baselines",
        "U11",
        "U12",
        "adapter:",
        "DataState",
        "ValueWithSource",
        "fee-split",
        "SLO",
        "OperatorKeystore",
        "AgentKeystore",
        "ACP",
        "A2A",
        "DAG",
        "MCP",
        "VRF",
        "BLS",
        "manifesto",
        "JSON",
        "docs/",
        "tools/",
    ];
    technical_words.iter().any(|word| trimmed.contains(word))
        && !trimmed
            .chars()
            .any(|ch| ('\u{0400}'..='\u{04FF}').contains(&ch) || ch >= '\u{4E00}')
}

/// Извлечь отображаемые значения из одной строки HTML.
fn html_slots(line: &str) -> Vec<String> {
    // Provenance (не переводится и не форматируется), служебные заметки и
    // документационные витрины состояний не являются локализуемой копией UI.
    let excluded = [
        "<!--",
        "<title",
        "class=\"subtitle\"",
        "<footer",
        "<script",
        "<style",
        "data-technical-note",
        "ph-value-source",
        "ph-source-item",
        "ph-tooltip",
        "data-source-ref",
        "data-source=",
        "title=\"Source:",
        "title=\"Источник:",
        "title=\"来源:",
        "&lt;",
        "<h1",
    ];
    if excluded.iter().any(|marker| line.contains(marker)) {
        return Vec::new();
    }
    let mut slots = Vec::new();
    // Текстовые узлы между > и <
    let mut rest = line;
    while let Some(open) = rest.find('>') {
        let after = &rest[open + 1..];
        let end = after.find('<').unwrap_or(after.len());
        let text = after[..end].trim();
        if !text.is_empty() && !text.contains('<') {
            slots.push(text.to_owned());
        }
        rest = &after[end..];
    }
    for attr in ["aria-label=", "placeholder=", "title=", "alt="] {
        let mut pos = 0;
        while let Some(idx) = line[pos..].find(attr) {
            let start = pos + idx + attr.len();
            let rest = &line[start..];
            let Some(quote) = rest.chars().next() else {
                break;
            };
            if quote != '"' && quote != '\'' {
                pos = start;
                continue;
            }
            let end = rest[1..].find(quote).map(|i| i + 1).unwrap_or(rest.len());
            slots.push(rest[1..1 + end - 1].to_owned());
            pos = start + 1 + end;
        }
    }
    slots
}

/// Извлечь потенциальные хардкод-строки из JS/Rust (fallback-подписи и текстовые слоты).
fn code_slots(line: &str, ext: &str) -> Vec<String> {
    if line.contains("//") && !line.contains("http://") && !line.contains("https://") {
        let cut = line.find("//").unwrap_or(line.len());
        if ext == "rs" || !line[..cut].contains("var ") {
            return Vec::new();
        }
    }
    let mut slots = Vec::new();
    if ext == "rs" {
        let markers = [
            "unwrap_or(\"",
            "aria-label=\\\"",
            "placeholder=\\\"",
            "<span>",
            "<h1",
        ];
        if !markers.iter().any(|marker| line.contains(marker)) {
            return slots;
        }
    }
    for attr in ["aria-label=", "placeholder=", "unwrap_or("] {
        let mut pos = 0;
        while let Some(idx) = line[pos..].find(attr) {
            let start = pos + idx + attr.len();
            let rest = line[start..].trim_start();
            if let Some(quoted) = rest.strip_prefix('"') {
                let end = quoted.find('"').unwrap_or(quoted.len());
                slots.push(quoted[..end].to_owned());
                pos = start + end + 2;
            } else {
                pos = start;
            }
        }
    }
    slots
}

/// Разрешает строки, собранные из канонических значений и технических суффиксов
/// (`"Open palette (Mod+K)"`, `"Last update: unavailable"`, `"Command palette results: ..."`).
fn is_composed(literal: &str, canonical: &BTreeSet<String>) -> bool {
    if let Some(head) = literal.strip_suffix(':') {
        if canonical.contains(head.trim()) || is_technical(head.trim()) {
            return true;
        }
    }
    if let Some((head, tail)) = literal.split_once(": ") {
        if (canonical.contains(head) || is_technical(head))
            && (canonical.contains(tail) || is_technical(tail))
        {
            return true;
        }
    }
    if let Some((head, tail)) = literal.split_once(" (") {
        if tail.ends_with(')')
            && (canonical.contains(head) || is_technical(head))
            && is_technical(&tail[..tail.len() - 1])
        {
            return true;
        }
    }
    false
}

/// Проверка одного файла на хардкод отображаемых строк.
pub fn scan_hardcoded_strings_text(relative: &str, content: &str) -> Vec<HardcodeViolation> {
    let normalized = relative.replace('\\', "/");
    // Документационные витрины состояний/тем и спецификации не являются продуктовым UI.
    let documentation_fixture = normalized.ends_with("-states.html")
        || normalized.ends_with("states-catalog.html")
        || normalized.ends_with("theme-fixtures.html");
    if normalized.starts_with("tools/design/i18n/")
        || normalized.ends_with("/format.js")
        || normalized.contains("/tests/")
        || normalized.ends_with("spec.rs")
        || normalized.contains("spec/")
        || documentation_fixture
    {
        return Vec::new();
    }
    let ext = normalized.rsplit('.').next().unwrap_or_default();
    if !matches!(ext, "html" | "js" | "rs") {
        return Vec::new();
    }
    let canonical = canonical_values();
    let mut violations = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let slots = if ext == "html" {
            html_slots(line)
        } else {
            code_slots(line, ext)
        };
        for literal in slots {
            let trimmed = literal.trim();
            if canonical.contains(trimmed)
                || is_technical(trimmed)
                || is_composed(trimmed, &canonical)
            {
                continue;
            }
            violations.push(HardcodeViolation {
                path: normalized.clone(),
                line: index + 1,
                literal: trimmed.to_owned(),
            });
        }
    }
    violations
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    paths.sort();
    for path in paths {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name == "target" || name == ".git" || name == "node_modules" {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, out);
        } else if path.is_file()
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| matches!(ext, "html" | "js" | "rs"))
        {
            out.push(path);
        }
    }
}

/// Сканирует исходники UI на хардкод отображаемых строк; результат детерминирован.
pub fn scan_hardcoded_strings(root: &Path) -> Result<Vec<HardcodeViolation>, String> {
    let mut files = Vec::new();
    for dir in hardcode_lint_roots(root) {
        collect_files(&dir, &mut files);
    }
    files.sort();
    let mut violations = Vec::new();
    for path in files {
        let relative = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        let content =
            fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        violations.extend(scan_hardcoded_strings_text(&relative, &content));
    }
    Ok(violations)
}

/// Детерминированное JSON-экранирование строки (без внешних зависимостей).
pub fn json_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 32 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_slots_pass_and_hardcoded_strings_fail() {
        let clean = "<span>Command palette</span><button aria-label=\"Retry\">Повторить</button>";
        assert!(
            scan_hardcoded_strings_text("tools/design/explorer/explorer.html", clean).is_empty()
        );
        let dirty =
            "<span>Непереведённая подпись</span><button aria-label=\"Custom label\">x</button>";
        let violations = scan_hardcoded_strings_text("tools/design/explorer/explorer.html", dirty);
        assert_eq!(violations.len(), 2);
        assert_eq!(violations[0].literal, "Непереведённая подпись");
        assert_eq!(violations[1].literal, "Custom label");
    }

    #[test]
    fn technical_identifiers_and_metadata_are_excluded() {
        let html = "<title>PayHorizon - Explorer (PH-S4B-U04)</title>\n\
                    <p class=\"subtitle\">PH-S4B-U04 · DataState · U11 pending</p>\n\
                    <footer>PNG baselines: Planned</footer>\n\
                    <a href=\"#/explorer\" data-route-link=\"explorer\">explorer</a>";
        assert!(
            scan_hardcoded_strings_text("tools/design/explorer/explorer.html", html).is_empty()
        );
    }

    #[test]
    fn catalog_compositions_are_allowed() {
        let html = "<button>Open palette (Mod+K)</button>\
                    <span>Last update: unavailable</span>\
                    <span>Command palette results: 0</span>";
        assert!(
            scan_hardcoded_strings_text("tools/design/interactivity/interactivity.html", html)
                .is_empty()
        );
    }

    #[test]
    fn rust_fallback_literals_are_caught() {
        let rs = "let x = crate::i18n::text(\"en\", key).unwrap_or(\"Hardcoded fallback\");\n";
        let violations = scan_hardcoded_strings_text("crates/ph_ui_explorer/src/generator.rs", rs);
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].literal, "Hardcoded fallback");
    }
}

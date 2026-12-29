//! Детерминированные генераторы палитры, hotkey-слоя, live-подписок, спеки и манифеста.

use std::fmt::Write as _;

use ph_i18n::Catalog;
use ph_ui_states::labels;

use crate::{
    FIXTURES_MANIFEST_PATH, INTERACTIVITY_HTML_PATH, INTERACTIVITY_STATES_HTML_PATH, LIVE_JS_PATH,
    LOCALES, PALETTE_CSS_PATH, PALETTE_JS_PATH, SPEC_PATH,
};

mod live;
mod palette;
mod spec;

pub use live::live_js;
pub use palette::{interactivity_html, interactivity_states_html, palette_css, palette_js};
pub use spec::{fixtures_manifest, spec_markdown};

/// Проверка согласованности модели с `ph_i18n`, `ph_ui_screens` и `ph_ui_adapter`.
pub fn validate_model(catalog: &Catalog) -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    for result in [
        ph_i18n::validate(catalog),
        crate::i18n::validate(),
        crate::hotkeys::validate(),
        crate::palette::validate(),
        crate::focus::FocusManager::validate(),
    ] {
        if let Err(mut item_errors) = result {
            errors.append(&mut item_errors);
        }
    }
    if crate::live::allowed_events() != ph_ui_screens::ALLOWED_EVENTS.to_vec() {
        errors.push("события live-слоя расходятся с ph_ui_screens::ALLOWED_EVENTS".to_owned());
    }
    let blocks = ph_ui_adapter::all_block_ids();
    for screen in ph_ui_screens::SCREENS {
        for block in screen.blocks {
            let id = format!("{}.{}", screen.id, block.id);
            if !blocks.iter().any(|item| item.as_str() == id) {
                errors.push(format!("блока {id} нет в ph_ui_adapter::all_block_ids"));
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Полный набор генерируемых файлов слоя интерактивности.
pub fn artifacts(catalog: &Catalog) -> Result<Vec<(&'static str, String)>, Vec<String>> {
    validate_model(catalog)?;
    Ok(vec![
        (PALETTE_CSS_PATH, palette_css()),
        (PALETTE_JS_PATH, palette_js()),
        (LIVE_JS_PATH, live_js()),
        (INTERACTIVITY_HTML_PATH, interactivity_html(catalog)?),
        (
            INTERACTIVITY_STATES_HTML_PATH,
            interactivity_states_html(catalog)?,
        ),
        (SPEC_PATH, spec_markdown()),
        (FIXTURES_MANIFEST_PATH, fixtures_manifest()),
    ])
}

/// детерминированное JSON-экранирование строк.
pub(crate) fn json_string(value: &str) -> String {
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

/// Встроенный каталог строк всех локалей + контракты маршрутов/поиска/live.
pub(crate) fn embedded_catalog() -> String {
    let mut out = String::from("{");
    for (index, locale) in LOCALES.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}:{{", json_string(locale));
        for (entry_index, legacy) in ph_i18n::UI_LEGACY_KEYS.iter().enumerate() {
            if entry_index > 0 {
                out.push(',');
            }
            let value = crate::i18n::text(locale, legacy).unwrap_or(legacy);
            let _ = write!(out, "{}:{}", json_string(legacy), json_string(value));
        }
        let comp = labels(locale).expect("локаль из ADR-PH-0007");
        let _ = write!(
            out,
            ",\"__unavailable\":{},\"__source\":{},\"__retry\":{},\"__refresh\":{},\"__partial\":{},\"__offline\":{}}}",
            json_string(ph_i18n::UNAVAILABLE_MARKERS[index].1),
            json_string(comp.source_prefix),
            json_string(comp.retry),
            json_string(comp.refresh),
            json_string(comp.partial_marker),
            json_string(comp.offline_marker),
        );
    }
    let _ = write!(
        out,
        ",\"__meta\":{{\"palette_shortcut\":{},\"help_shortcut\":{},\"max_patches_per_flush\":{},\"initial_backoff_ms\":{},\"max_backoff_ms\":{},\"max_backoff_attempts\":{},",
        json_string(crate::PALETTE_SHORTCUT),
        json_string(crate::HELP_SHORTCUT),
        crate::MAX_PATCHES_PER_FLUSH,
        ph_ui_adapter::INITIAL_RECONNECT_BACKOFF_MS,
        ph_ui_adapter::MAX_RECONNECT_BACKOFF_MS,
        ph_ui_adapter::MAX_BACKOFF_ATTEMPTS,
    );
    let _ = write!(out, "\"skip_links\":{{");
    for (index, (screen, anchor)) in crate::focus::FocusManager::all_skip_links()
        .iter()
        .enumerate()
    {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}:{}", json_string(screen), json_string(anchor));
    }
    let _ = write!(out, "}},\"entries\":[");
    for (index, entry) in crate::palette::all_entries().iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let action = match entry.action {
            crate::palette::PaletteAction::Navigate(screen) => format!("navigate:{}", screen),
            crate::palette::PaletteAction::Command(command) => format!("command:{}", command),
            crate::palette::PaletteAction::Search(kind) => format!("search:{}", kind.as_str()),
            crate::palette::PaletteAction::ToggleTheme => "action:theme".to_owned(),
            crate::palette::PaletteAction::SwitchLocale => "action:locale".to_owned(),
            crate::palette::PaletteAction::RepeatLast => "action:repeat".to_owned(),
            crate::palette::PaletteAction::ToggleHelp => "action:help".to_owned(),
            crate::palette::PaletteAction::Close => "action:close".to_owned(),
        };
        let _ = write!(
            out,
            "{{\"id\":{},\"title_key\":{},\"group\":{},\"target\":{},\"shortcut\":{},\"action\":{}}}",
            json_string(entry.id),
            json_string(entry.title_key),
            json_string(entry.group.title_key()),
            json_string(entry.target),
            json_string(entry.shortcut),
            json_string(&action),
        );
    }
    let _ = write!(out, "],\"hotkeys\":[");
    for (index, hotkey) in crate::hotkeys::HOTKEYS.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{{\"combo\":{},\"key\":{}}}",
            json_string(hotkey.combo),
            json_string(hotkey.i18n_key),
        );
    }
    let _ = write!(out, "],\"search\":{{");
    for (index, (name, block, kind)) in crate::SEARCH_TARGETS.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(
            out,
            "{}:{{\"block\":{},\"kind\":{},\"pattern\":{}}}",
            json_string(name),
            json_string(block),
            json_string(kind),
            json_string(
                ph_ui_adapter::block_spec(ph_ui_adapter::DataSourceId::new(block))
                    .expect("поисковый блок есть в адаптере")
                    .primary_pattern()
            )
        );
    }
    let _ = write!(out, "}},\"live_routes\":{{");
    let mut routes: std::collections::BTreeMap<&'static str, Vec<String>> =
        std::collections::BTreeMap::new();
    for screen in ph_ui_screens::SCREENS {
        for block in screen.blocks {
            for event in block.live.events {
                routes
                    .entry(*event)
                    .or_default()
                    .push(format!("{}.{}", screen.id, block.id));
            }
        }
    }
    for (index, (event, blocks)) in routes.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}:[", json_string(event));
        for (block_index, block) in blocks.iter().enumerate() {
            if block_index > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}", json_string(block));
        }
        out.push(']');
    }
    out.push_str("}}}");
    out
}

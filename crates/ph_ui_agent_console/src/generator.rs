//! Детерминированные генераторы HTML/CSS/JS, переиспользуемого DAG, витрины,
//! спеки и манифеста фикстур.

use std::fmt::Write as _;

use ph_i18n::{Catalog, UNAVAILABLE_MARKERS};
use ph_ui_states::labels;

use crate::fixtures::{agent_console_blocks, block_unavailable_sources, validate_model};
use crate::{
    AGENT_CONSOLE_CSS_PATH, AGENT_CONSOLE_HTML_PATH, AGENT_CONSOLE_JS_PATH,
    AGENT_CONSOLE_STATES_HTML_PATH, DAG_CSS_PATH, DAG_JS_PATH, FIXTURES_MANIFEST_PATH,
    GENERATED_NOTICE, LOCALES, SCREEN_ID, SPEC_PATH,
};

mod dag;
mod screen;
mod spec;

pub use dag::{dag_css, dag_js};
pub use screen::{agent_console_css, agent_console_js, overview_html, screen_html};
pub use spec::{fixtures_manifest, spec_markdown};

/// Полный набор генерируемых файлов экрана Agent console.
pub fn artifacts(catalog: &Catalog) -> Result<Vec<(&'static str, String)>, Vec<String>> {
    validate_model(catalog)?;
    Ok(vec![
        (DAG_CSS_PATH, dag_css()),
        (DAG_JS_PATH, dag_js()),
        (AGENT_CONSOLE_CSS_PATH, agent_console_css()),
        (AGENT_CONSOLE_JS_PATH, agent_console_js()),
        (AGENT_CONSOLE_HTML_PATH, screen_html(catalog)?),
        (AGENT_CONSOLE_STATES_HTML_PATH, overview_html(catalog)?),
        (SPEC_PATH, spec_markdown()),
        (FIXTURES_MANIFEST_PATH, fixtures_manifest()),
    ])
}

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

/// Встроенный i18n-контур: только ключи экрана `agent-console` из `ph_i18n`.
pub(crate) fn embedded_catalog(catalog: &Catalog) -> String {
    let mut out = String::from("{");
    for (index, locale) in LOCALES.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        let _ = write!(out, "{}:{{", json_string(locale));
        let entries: Vec<_> = catalog
            .files
            .iter()
            .filter(|file| file.locale == *locale && file.screen == SCREEN_ID)
            .flat_map(|file| file.entries.iter())
            .collect();
        for (entry_index, (key, value)) in entries.iter().enumerate() {
            if entry_index > 0 {
                out.push(',');
            }
            let _ = write!(out, "{}:{}", json_string(key), json_string(value));
        }
        let marker = UNAVAILABLE_MARKERS
            .iter()
            .find(|(code, _)| code == locale)
            .map(|(_, marker)| *marker)
            .unwrap_or("");
        let comp = labels(locale).expect("локаль из ADR-PH-0007");
        let _ = write!(
            out,
            ",\"__unavailable\":{},\"__retry\":{},\"__refresh\":{},\"__partial\":{},\"__offline\":{},\"__source\":{}}}",
            json_string(marker),
            json_string(comp.retry),
            json_string(comp.refresh),
            json_string(comp.partial_marker),
            json_string(comp.offline_marker),
            json_string(comp.source_prefix),
        );
    }
    out.push('}');
    out
}

/// Фикстурные данные для URL `?state=<block>:<state>`: плейсхолдер источника + provenance.
/// Без числовых значений (AI-8, V-UI-02); источник берётся из `ph_ui_screens`.
pub(crate) fn embedded_fixtures() -> Result<String, Vec<String>> {
    let mut out = String::from("{");
    let mut first = true;
    for block in agent_console_blocks() {
        let sources = block_unavailable_sources(block)?;
        let primary = &sources[0];
        let source_json = format!(
            "{{\"kind\":{},\"ref\":{},\"proposal\":{}}}",
            json_string(primary.kind().as_str()),
            json_string(&primary.tooltip_text()),
            if block.sources[0].proposal {
                "true"
            } else {
                "false"
            }
        );
        for state in crate::STATE_IDS {
            if !first {
                out.push(',');
            }
            first = false;
            let values = if state == "ready" || state == "partial" || state == "offline" {
                let placeholder = if state == "offline" {
                    "<last known value>"
                } else if state == "partial" {
                    "<available source value>"
                } else {
                    "<source value>"
                };
                format!(
                    "[{{\"value\":{},\"source\":{source_json}}}]",
                    json_string(placeholder)
                )
            } else {
                "[]".to_owned()
            };
            let unavailable = sources
                .iter()
                .map(|item| json_string(&item.tooltip_text()))
                .collect::<Vec<_>>()
                .join(",");
            let _ = write!(
                out,
                "{}:{{\"state\":{},\"values\":{values},\"unavailable\":[{unavailable}]}}",
                json_string(&format!("{}:{state}", block.id)),
                json_string(state),
            );
        }
    }
    out.push('}');
    Ok(out)
}

/// Общий заголовок сгенерированных HTML-страниц экрана.
pub(crate) fn html_head(title: &str, theme_script: &str, extra_css: &str) -> String {
    format!(
        "<!doctype html>\n<!-- {GENERATED_NOTICE} — PH-S4B-U05: стек-независимый экран Agent console.\n\
         Цвета ТОЛЬКО через токены из tools/design/tokens.css.\n\
         Honesty (AI-8, V-UI-02): без адаптера все блоки unavailable, ни одного фиктивного значения. -->\n\
         <html lang=\"en\" data-theme=\"dark\">\n\
         <head>\n\
         \x20 <meta charset=\"utf-8\" />\n\
         \x20 <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\" />\n\
         \x20 <title>{title}</title>\n\
         \x20 <script src=\"../theme/bootstrap.js\"></script>\n\
         \x20 <script>\n\
         \x20   {theme_script}\n\
         \x20 </script>\n\
         \x20 <link rel=\"stylesheet\" href=\"../tokens.css\" />\n\
         \x20 <link rel=\"stylesheet\" href=\"../states/states.css\" />\n\
         \x20 <link rel=\"stylesheet\" href=\"agent-console.css\" />\n\
         \x20 <link rel=\"stylesheet\" href=\"dag.css\" />{extra_css}\n\
         </head>\n"
    )
}

//! Единый источник строк слоя интерактивности — `tools/design/i18n/{en,ru,zh}/ui.toml`
//! через [`ph_i18n`] (PH-S4B-U09). Локальная копия каталога удалена: 68 ключей U08
//! перенесены в общий контур с паритет-гейтом `check_i18n_parity`.
//!
//! Технические идентификаторы (`⌘K`, `txid`, `SSE`) не переводятся.

use std::collections::BTreeMap;

use crate::LOCALES;

/// Ключи, которые обязаны нести локализованный маркер `unavailable` и не содержать цифр.
pub const UNAVAILABLE_KEYS: [&str; 3] = [
    "palette.unavailable",
    "live.unavailable",
    "state.unavailable",
];

/// Текст по короткому ключу U08 из единственного источника `ph_i18n`.
pub fn text(locale: &str, legacy_key: &str) -> Option<&'static str> {
    ph_i18n::ui_text(locale, legacy_key)
}

/// Полный каталог слоя интерактивности для локали (короткие ключи → текст).
pub fn catalog_for(locale: &str) -> BTreeMap<&'static str, &'static str> {
    ph_i18n::UI_LEGACY_KEYS
        .iter()
        .filter_map(|legacy| text(locale, legacy).map(|value| (*legacy, value)))
        .collect()
}

/// Паритет и инварианты честности (AI-8) всех 68 ключей U08 в трёх локалях.
pub fn validate() -> Result<(), Vec<String>> {
    let mut errors = Vec::new();
    for locale in LOCALES {
        let catalog = catalog_for(locale);
        if catalog.len() != ph_i18n::UI_LEGACY_KEYS.len() {
            errors.push(format!("паритет ключей U08 нарушен для {locale}"));
        }
        for (locale_id, marker) in ph_i18n::UNAVAILABLE_MARKERS {
            if locale_id != locale {
                continue;
            }
            for key in UNAVAILABLE_KEYS {
                match catalog.get(key) {
                    Some(value) => {
                        if !value.to_lowercase().contains(marker) {
                            errors.push(format!("{key}: нет маркера \"{marker}\" (AI-8)"));
                        }
                        if value.chars().any(|ch| ch.is_ascii_digit()) {
                            errors.push(format!("{key}: цифра в сообщении unavailable (AI-8)"));
                        }
                    }
                    None => errors.push(format!("{key}: нет ключа для {locale}")),
                }
            }
        }
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalog_comes_from_single_source_with_full_parity() {
        assert_eq!(ph_i18n::UI_LEGACY_KEYS.len(), 68);
        assert!(validate().is_ok(), "{:?}", validate());
        for locale in LOCALES {
            assert_eq!(catalog_for(locale).len(), 68);
        }
        assert_eq!(text("en", "palette.title"), Some("Command palette"));
        assert_eq!(text("ru", "common.retry"), Some("Повторить"));
        assert_eq!(text("zh", "state.unavailable"), Some("不可用"));
    }
}

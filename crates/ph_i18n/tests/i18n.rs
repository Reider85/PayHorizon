use std::fs;
use std::path::Path;

use ph_i18n::format::{format_js, format_vectors, JS_PATH, VECTORS_FORMAT};
use ph_i18n::lint::scan_hardcoded_strings_text;
use ph_i18n::{
    expected_keys, format_ui_i18n, load, validate, DOC_VERSION, FORMAT_VECTORS_PATH, LOCALES,
    OUTPUT_PATH,
};

fn root() -> &'static Path {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().unwrap().parent().unwrap()
}

fn real_catalog() -> ph_i18n::Catalog {
    load(root()).expect("локали должны читаться")
}

fn change_entry(catalog: &mut ph_i18n::Catalog, locale: &str, suffix: &str, value: &str) {
    let file = catalog
        .files
        .iter_mut()
        .find(|file| file.locale == locale && file.entries.keys().any(|key| key.ends_with(suffix)))
        .expect("ключ должен существовать");
    let key = file
        .entries
        .keys()
        .find(|key| key.ends_with(suffix))
        .unwrap()
        .clone();
    file.entries.insert(key, value.to_owned());
}

#[test]
fn real_catalog_validates() {
    assert!(
        validate(&real_catalog()).is_ok(),
        "{:?}",
        validate(&real_catalog()).err()
    );
}

#[test]
fn every_locale_has_the_full_key_set() {
    let catalog = real_catalog();
    let expected = expected_keys();
    assert_eq!(expected.len(), 191);
    for locale in LOCALES {
        let count: usize = catalog
            .files
            .iter()
            .filter(|file| file.locale == locale)
            .map(|file| file.entries.len())
            .sum();
        assert_eq!(count, expected.len(), "локаль {locale}");
    }
}

#[test]
fn generated_artifacts_match_the_model() {
    let generated = fs::read_to_string(root().join(OUTPUT_PATH)).expect("артефакт сгенерирован");
    assert_eq!(generated, format_ui_i18n());
    assert!(generated.contains(&format!("i18n-контур {DOC_VERSION}")));
    assert!(generated.contains("Не редактировать вручную"));
    assert_eq!(
        fs::read_to_string(root().join(JS_PATH)).expect("format.js сгенерирован"),
        format_js()
    );
    assert_eq!(
        fs::read_to_string(root().join(FORMAT_VECTORS_PATH)).expect("векторы сгенерированы"),
        format_vectors()
    );
    assert!(format_vectors().contains(VECTORS_FORMAT));
}

#[test]
fn parity_rejects_missing_key() {
    let mut catalog = real_catalog();
    let file = catalog
        .files
        .iter_mut()
        .find(|file| file.locale == "ru")
        .unwrap();
    let key = file.entries.keys().next().unwrap().clone();
    file.entries.remove(&key);
    let errors = validate(&catalog).expect_err("не хватает ключа");
    assert!(errors
        .iter()
        .any(|error| error.contains("отсутствует ключ")));
    assert!(errors.iter().any(|error| error.contains("паритет")));
}

#[test]
fn validation_rejects_extra_and_empty_keys() {
    let mut catalog = real_catalog();
    let file = catalog
        .files
        .iter_mut()
        .find(|file| file.locale == "en")
        .unwrap();
    file.entries
        .insert("explorer.dht-map.extra.default".to_owned(), "x".to_owned());
    let errors = validate(&catalog).expect_err("лишний ключ");
    assert!(errors.iter().any(|error| error.contains("лишний ключ")));

    let mut catalog = real_catalog();
    change_entry(&mut catalog, "en", ".message.loading", "");
    let errors = validate(&catalog).expect_err("пустое значение");
    assert!(errors.iter().any(|error| error.contains("пустое значение")));
}

#[test]
fn unavailable_messages_are_explicit_and_have_no_fake_numbers() {
    let mut catalog = real_catalog();
    change_entry(&mut catalog, "en", ".message.unavailable", "No data");
    let errors = validate(&catalog).expect_err("нет маркера");
    assert!(errors.iter().any(|error| error.contains("без маркера")));

    let mut catalog = real_catalog();
    change_entry(
        &mut catalog,
        "ru",
        ".message.unavailable",
        "Недоступно 0 записей",
    );
    let errors = validate(&catalog).expect_err("фиктивное число");
    assert!(errors.iter().any(|error| error.contains("цифру")));
}

#[test]
fn glossary_ru_and_zh_terms_are_present_in_generated_spec() {
    let generated = format_ui_i18n();
    for term in [
        "见证人",
        "见证人轮次",
        "锚点",
        "源链",
        "свидетель",
        "якор",
        "недоступно",
    ] {
        assert!(generated.contains(term), "нет термина {term}");
    }
}

#[test]
fn glossary_refs_are_enforced_by_parity_gate() {
    let mut catalog = real_catalog();
    let file = catalog
        .files
        .iter_mut()
        .find(|file| file.locale == "zh" && file.screen == "explorer")
        .unwrap();
    file.entries.insert(
        "explorer.anchors.title.default".to_owned(),
        "BTC/ETH".to_owned(),
    );
    let errors = validate(&catalog).expect_err("нет термина глоссария");
    assert!(errors.iter().any(|error| error.contains("глоссария")));
}

#[test]
fn hardcode_lint_rejects_untranslated_ui_copy() {
    assert!(
        scan_hardcoded_strings_text(
            "tools/design/explorer/explorer.html",
            "<span>Строка без ключа</span>"
        )
        .len()
            == 1
    );
}

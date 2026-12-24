use ph_design::{
    contrast_report, failing_contrast, parse, render_css, render_rs, Value,
    DEFAULT_MIN_CONTRAST_CENTI, TOKENS_VERSION,
};

const SOURCE: &str = include_str!("../../../tools/design/tokens.toml");

fn tokens() -> ph_design::Tokens {
    parse(SOURCE).expect("рабочий tokens.toml должен парситься")
}

#[test]
fn real_tokens_are_valid() {
    let tokens = tokens();
    assert_eq!(TOKENS_VERSION, "1");
    assert_eq!(
        tokens.get("meta", "version").and_then(Value::as_str),
        Some("1")
    );
    assert!(tokens.validate().is_ok(), "{:?}", tokens.validate());
    assert_eq!(tokens.pairs.len(), 76);
}

#[test]
fn render_is_deterministic_and_idempotent() {
    let tokens = tokens();
    let css = render_css(&tokens).expect("css");
    let rs = render_rs(&tokens).expect("rs");
    assert_eq!(css, render_css(&tokens).expect("css"));
    assert_eq!(rs, render_rs(&tokens).expect("rs"));
    assert_eq!(css, render_css(&tokens).expect("css"));
}

#[test]
fn css_has_both_themes_and_data_states() {
    let css = render_css(&tokens()).expect("css");
    for needle in [
        ":root,",
        "[data-theme=\"dark\"]",
        "[data-theme=\"light\"]",
        "--ph-color-text",
        "--ph-color-state-unavailable",
        "--ph-color-state-skeleton",
        "--ph-color-state-surface-offline",
        "--ph-color-component-button-bg: #5B8CFF;",
        "--ph-component-command-palette-width: 640px;",
        "--ph-duration-skeleton: 1400ms;",
        "--ph-easing-dag: cubic-bezier(0.2, 0, 0, 1);",
        "--ph-space-4",
        "--ph-breakpoint-xl",
    ] {
        assert!(css.contains(needle), "в CSS нет {needle}");
    }
}

#[test]
fn rs_exposes_plain_constants() {
    let rs = render_rs(&tokens()).expect("rs");
    for needle in [
        "pub const ",
        "COLOR_DARK_BG",
        "COLOR_LIGHT_STATE_UNAVAILABLE",
        "COLOR_DARK_STATE_SURFACE_UNAVAILABLE",
        "COLOR_LIGHT_COMPONENT_COMMAND_PALETTE_SELECTED_BG",
        "COMPONENT_BUTTON_HEIGHT",
        "COMPONENT_CHART_EDGE_WIDTH",
        "MOTION_DURATION_DAG_EXPAND",
        "TYPOGRAPHY_FONT_FAMILY",
        "BREAKPOINTS_BP_XL",
    ] {
        assert!(rs.contains(needle), "в tokens.rs нет {needle}");
    }
}

#[test]
fn all_real_contrast_pairs_pass() {
    let report = contrast_report(&tokens()).expect("report");
    assert_eq!(report.len(), 76);
    assert!(report.iter().all(|result| result.passed));
    assert!(failing_contrast(&tokens()).expect("failing").is_empty());
}

#[test]
fn v1_covers_all_required_groups_in_both_themes() {
    let tokens = tokens();
    for theme in ["dark", "light"] {
        for key in [
            "loading",
            "empty",
            "partial",
            "error",
            "offline",
            "unavailable",
            "skeleton",
            "skeleton_highlight",
            "surface_loading",
            "surface_empty",
            "surface_partial",
            "surface_error",
            "surface_offline",
            "surface_unavailable",
        ] {
            assert!(
                tokens.state_color(theme, key).is_some(),
                "нет {theme}.data_state.{key}"
            );
        }
        for section in [
            "button",
            "input",
            "table",
            "badge",
            "tooltip",
            "chart",
            "command_palette",
        ] {
            assert!(
                tokens
                    .sections
                    .contains_key(&format!("color.{theme}.component.{section}")),
                "нет color.{theme}.component.{section}"
            );
            assert!(
                tokens
                    .sections
                    .contains_key(&format!("component.{section}")),
                "нет component.{section}"
            );
        }
    }
    for key in [
        "duration_skeleton",
        "duration_dag_expand",
        "duration_palette",
        "duration_tooltip",
        "easing_skeleton",
        "easing_dag",
        "easing_palette",
    ] {
        assert!(tokens.get("motion", key).is_some(), "нет motion.{key}");
    }
}

#[test]
fn color_references_resolve_and_cycles_are_rejected() {
    let mut tokens = tokens();
    let button = tokens
        .sections
        .get_mut("color.dark.component.button")
        .expect("button");
    button.insert("bg".to_owned(), Value::Str("accent_text".to_owned()));
    button.insert("text".to_owned(), Value::Str("bg".to_owned()));
    let css = render_css(&tokens).expect("aliases resolve");
    assert!(css.contains("--ph-color-component-button-bg: #081128;"));
    assert!(css.contains("--ph-color-component-button-text: #0B1020;"));

    let mut cyclic = tokens.clone();
    let button = cyclic
        .sections
        .get_mut("color.dark.component.button")
        .expect("button");
    button.insert(
        "bg".to_owned(),
        Value::Str("component.button.text".to_owned()),
    );
    button.insert(
        "text".to_owned(),
        Value::Str("component.button.bg".to_owned()),
    );
    let errors = cyclic.validate().expect_err("цикл должен отклоняться");
    assert!(errors.iter().any(|e| e.contains("цикл")));

    let mut unknown = tokens;
    unknown
        .sections
        .get_mut("color.dark.component.button")
        .expect("button")
        .insert("bg".to_owned(), Value::Str("nonexistent".to_owned()));
    let errors = unknown
        .validate()
        .expect_err("неизвестный токен должен отклоняться");
    assert!(errors
        .iter()
        .any(|e| e.contains("неизвестный цветовой токен")));
}

#[test]
fn raising_the_minimum_rejects_the_pair() {
    let mut tokens = tokens();
    tokens.pairs[0].min_centi = 2000;
    let failures = failing_contrast(&tokens).expect("failing");
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].name, tokens.pairs[0].name);
    assert!(!failures[0].passed);
}

#[test]
fn parser_rejects_floats_and_duplicate_keys() {
    let errors = parse("[motion]\nduration_fast = 1.5\n").expect_err("float должен отклоняться");
    assert!(errors
        .iter()
        .any(|error| error.contains("unsupported TOML value")));

    let errors = parse("[motion]\nduration_fast = \"1ms\"\nduration_fast = \"2ms\"\n")
        .expect_err("дубликат должен отклоняться");
    assert!(errors.iter().any(|error| error.contains("duplicate key")));
}

#[test]
fn comment_marker_inside_string_is_not_stripped() {
    let tokens = parse("[meta]\npalette_note = \"hash # inside\"\n").expect("parse");
    assert_eq!(
        tokens.get("meta", "palette_note").and_then(Value::as_str),
        Some("hash # inside")
    );
}

#[test]
fn pair_minimum_defaults_to_wcag_aa() {
    let tokens = parse(
        "[[contrast.pairs]]\ntheme = \"dark\"\nname = \"x\"\nforeground = \"text\"\nbackground = \"bg\"\n",
    )
    .expect("parse");
    assert_eq!(tokens.pairs[0].min_centi, DEFAULT_MIN_CONTRAST_CENTI);
}

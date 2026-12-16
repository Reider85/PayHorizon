use ph_design::{
    contrast_report, failing_contrast, parse, render_css, render_rs, Value,
    DEFAULT_MIN_CONTRAST_CENTI,
};

const SOURCE: &str = include_str!("../../../tools/design/tokens.toml");

fn tokens() -> ph_design::Tokens {
    parse(SOURCE).expect("рабочий tokens.toml должен парситься")
}

#[test]
fn real_tokens_are_valid() {
    let tokens = tokens();
    assert!(tokens.validate().is_ok(), "{:?}", tokens.validate());
    assert_eq!(tokens.pairs.len(), 30);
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
        "TYPOGRAPHY_FONT_FAMILY",
        "BREAKPOINTS_BP_XL",
    ] {
        assert!(rs.contains(needle), "в tokens.rs нет {needle}");
    }
}

#[test]
fn all_real_contrast_pairs_pass() {
    let report = contrast_report(&tokens()).expect("report");
    assert_eq!(report.len(), 30);
    assert!(report.iter().all(|result| result.passed));
    assert!(failing_contrast(&tokens()).expect("failing").is_empty());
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

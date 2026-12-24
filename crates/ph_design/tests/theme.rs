use ph_design::{
    contrast_report_markdown, find_color_literal, is_allowed_color_literal_path, load,
    scan_color_literals, scan_color_literals_text, theme_fixtures_manifest, workspace_root,
    ALLOWED_COLOR_LITERAL_PATHS, STATE_PAIR_NAMES,
};

fn tokens() -> ph_design::Tokens {
    load(&workspace_root()).expect("tokens.toml")
}

#[test]
fn contrast_report_covers_all_pairs_and_states() {
    let report = contrast_report_markdown(&tokens()).expect("report");
    assert!(report.contains("76 из 76 пар прошли"));
    assert!(report.contains("## 1. Состояния (п.3 PH-S4B-U02)"));
    assert!(report.contains("## 2. Правило WCAG для disabled-контролов"));
    assert!(report.contains("## 3. Декоративные элементы (skeleton)"));
    assert!(report.contains("## 4. Все текстовые пары"));
    for name in STATE_PAIR_NAMES {
        assert!(report.contains(name), "в отчёте нет пары {name}");
    }
    assert!(report.contains("| dark | `skeleton` / `bg` | 1.48:1 | декоративный (без текста) |"));
    assert!(report.contains("| light | `skeleton` / `bg` | 1.21:1 | декоративный (без текста) |"));
    assert!(!report.contains("1.48:1 | 4.50:1 | OK"));
}

#[test]
fn fixtures_manifest_is_deterministic_and_covers_both_themes() {
    let tokens = tokens();
    let manifest = theme_fixtures_manifest(&tokens).expect("manifest");
    assert_eq!(
        manifest,
        theme_fixtures_manifest(&tokens).expect("manifest")
    );
    assert!(manifest.contains("\"work_item\": \"PH-S4B-U02\""));
    assert!(manifest.contains("\"id\": \"theme-dark\""));
    assert!(manifest.contains("\"id\": \"theme-light\""));
    assert!(manifest.contains("\"storage_key\": \"ph-theme\""));
    assert!(manifest.contains("\"png_baselines\": \"Planned"));
    for state in [
        "base",
        "error-banner",
        "unavailable-badge",
        "disabled-button",
        "disabled-input",
        "skeleton",
    ] {
        assert!(
            manifest.contains(&format!("\"state\": \"{state}\"")),
            "нет {state}"
        );
    }
}

#[test]
fn color_literal_detector_covers_hex_functions_and_named_colors() {
    assert_eq!(
        find_color_literal("  color: #5B8CFF;"),
        Some("#5B8CFF".to_owned())
    );
    assert_eq!(
        find_color_literal("  color: #fff;"),
        Some("#fff".to_owned())
    );
    assert_eq!(
        find_color_literal("  background: rgb(10, 20, 30);"),
        Some("rgb(10, 20, 30)".to_owned())
    );
    assert_eq!(
        find_color_literal("  color: hsl(120, 50%, 50%);"),
        Some("hsl(120, 50%, 50%)".to_owned())
    );
    assert_eq!(find_color_literal("  color: red;"), Some("red".to_owned()));
    assert_eq!(
        find_color_literal("  background: var(--ph-color-bg);"),
        None
    );
    assert_eq!(find_color_literal("  color-scheme: dark;"), None);
    assert_eq!(find_color_literal("  background: #12345;"), None);
    assert_eq!(find_color_literal("  content: \"#app\";"), None);
}

#[test]
fn color_lint_ignores_comments_and_respects_allowlist() {
    let source = "/* #5B8CFF */\n// color: rgb(1, 2, 3);\n  color: var(--ph-color-text);\n";
    assert!(scan_color_literals_text("tools/design/theme/t.css", source).is_empty());
    let bad = "/* comment */\n  color: #abc123;\n";
    let violations = scan_color_literals_text("tools/design/theme/t.css", bad);
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].line, 2);
    assert_eq!(violations[0].literal, "#abc123");
    for path in ALLOWED_COLOR_LITERAL_PATHS {
        assert!(is_allowed_color_literal_path(path));
        assert!(scan_color_literals_text(path, "color: #5B8CFF;").is_empty());
    }
}

#[test]
fn real_ui_sources_have_no_hardcoded_colors() {
    let violations = scan_color_literals(&workspace_root()).expect("scan");
    assert!(
        violations.is_empty(),
        "найдены литеральные цвета: {violations:?}"
    );
}

use std::fs;

use ph_design::{scan_color_literals, scan_color_literals_text, workspace_root as design_root};
use ph_i18n::{load, validate as validate_i18n, LOCALES, UNAVAILABLE_MARKERS};
use ph_ui_screens::{screens, SOURCE_KINDS, STATE_IDS};
use ph_ui_states::{
    catalog_css, catalog_html, fixtures_manifest, generate, labels, render_block, spec_markdown,
    unavailable_marker, validate_catalog_coverage, validate_state, DataState, Provenance,
    SourceKind, UiError, UnavailableSource, ValueWithSource, CATALOG_CSS_PATH, COMPONENTS,
    ERROR_CODES, FIXTURES_MANIFEST_PATH, READY_STATE, THEMES,
};

fn catalog() -> ph_i18n::Catalog {
    load(&design_root()).expect("i18n catalog")
}

fn fixture_state(screen_id: &str, block_id: &str, state: &str) -> DataState<String> {
    let block = screens()
        .iter()
        .flat_map(|screen| screen.blocks)
        .find(|block| block.id == block_id)
        .unwrap_or_else(|| panic!("нет блока {block_id}"));
    let source = block.sources.first().expect("источник блока");
    let kind = SourceKind::parse(source.kind).expect("тип источника");
    let key = |state: &str| format!("{screen_id}.{block_id}.message.{state}");
    let provenance =
        || Provenance::new(kind, source.pattern.to_owned(), source.proposal).expect("provenance");
    let unavailable = || {
        UnavailableSource::new(source.pattern, kind, None, key("unavailable"))
            .expect("unavailable source")
    };
    match state {
        "loading" => DataState::Loading {
            geometry: ph_ui_states::skeleton_geometry(block),
        },
        "empty" => DataState::Empty {
            explanation_key: key("empty"),
            action_key: None,
        },
        "partial" => DataState::Partial {
            values: vec![ValueWithSource::new("<available>".to_owned(), provenance())],
            unavailable: vec![unavailable()],
        },
        "error" => DataState::Error {
            error: UiError::new("DATA_SOURCE", None, true, key("error")).expect("ui error"),
        },
        "offline" => DataState::Offline {
            last: Some(ValueWithSource::new("<last>".to_owned(), provenance())),
            source: unavailable(),
        },
        "unavailable" => DataState::Unavailable {
            source: unavailable(),
        },
        READY_STATE => DataState::Ready(ValueWithSource::new("<value>".to_owned(), provenance())),
        other => panic!("неизвестное состояние {other}"),
    }
}

#[test]
fn source_kinds_match_screen_map() {
    for kind in SourceKind::ALL {
        assert!(SOURCE_KINDS.contains(&kind.as_str()));
        assert_eq!(SourceKind::parse(kind.as_str()).unwrap(), kind);
    }
    assert!(SourceKind::parse("unknown").is_err());
    assert!(validate_catalog_coverage().is_ok());
}

#[test]
fn provenance_and_value_with_source_reject_missing_source() {
    assert!(Provenance::new(SourceKind::Txid, "", false).is_err());
    assert!(Provenance::new(SourceKind::Txid, "   ", false).is_err());
    assert!(Provenance::new(SourceKind::Txid, "x".repeat(257), false).is_err());
    let source = Provenance::new(SourceKind::Txid, "<txid>", false).unwrap();
    assert_eq!(source.kind(), SourceKind::Txid);
    assert_eq!(source.reference(), "<txid>");
    assert!(!source.proposal());
    let value = ValueWithSource::new("<value>", source);
    assert_eq!(value.value(), &"<value>");
}

#[test]
fn unavailable_source_requires_unavailable_i18n_key() {
    assert!(UnavailableSource::new(
        "",
        SourceKind::Txid,
        None,
        "explorer.dht-map.message.unavailable"
    )
    .is_err());
    assert!(UnavailableSource::new(
        "get_tx",
        SourceKind::Txid,
        None,
        "explorer.dht-map.message.error"
    )
    .is_err());
    assert!(UnavailableSource::new("get_tx", SourceKind::Txid, None, "bad.key").is_err());
    let source = UnavailableSource::new(
        "get_tx",
        SourceKind::Txid,
        None,
        "explorer.dht-map.message.unavailable",
    )
    .unwrap();
    assert_eq!(source.tooltip_text(), "get_tx (txid)");
    let metric = UnavailableSource::new(
        "prometheus",
        SourceKind::PrometheusMetric,
        Some("ph_anchor_lag_seconds".to_owned()),
        "network-health.anchor-lag.message.unavailable",
    )
    .unwrap();
    assert!(metric.tooltip_text().contains("ph_anchor_lag_seconds"));
}

#[test]
fn ui_error_is_typed_and_requires_error_i18n_key() {
    assert!(UiError::new("UNKNOWN", None, true, "explorer.dht-map.message.error").is_err());
    assert!(UiError::new(
        "DATA_SOURCE",
        None,
        true,
        "explorer.dht-map.message.unavailable"
    )
    .is_err());
    for code in ERROR_CODES {
        assert!(
            UiError::new(code, None, true, "explorer.dht-map.message.error").is_ok(),
            "код {code}"
        );
    }
}

#[test]
fn unavailable_never_renders_a_value_and_has_localized_marker_and_tooltip() {
    let catalog = catalog();
    for locale in LOCALES {
        let marker = unavailable_marker(locale).unwrap();
        assert_eq!(
            UNAVAILABLE_MARKERS
                .iter()
                .find(|(code, _)| *code == locale)
                .unwrap()
                .1,
            marker
        );
        for screen in screens() {
            for block in screen.blocks {
                let state = fixture_state(screen.id, block.id, "unavailable");
                assert!(state.values().is_empty());
                assert_eq!(state.unavailable_sources().len(), 1);
                assert!(validate_state(&state).is_ok());
                let html = render_block(screen.id, block, &state, locale, &catalog).unwrap();
                assert!(html.contains("data-component=\"UnavailableBadge\""));
                assert!(html.contains(marker));
                assert!(html.contains("role=\"tooltip\""));
                assert!(html.contains("data-state=\"unavailable\""));
                assert!(!html.contains("ph-value-text"));
            }
        }
    }
}

#[test]
fn every_block_supports_six_states_and_ready_in_every_theme_and_locale() {
    let catalog = catalog();
    assert!(validate_i18n(&catalog).is_ok());
    let states = [
        "loading",
        "empty",
        "partial",
        "error",
        "offline",
        "unavailable",
        READY_STATE,
    ];
    for _theme in THEMES {
        for locale in LOCALES {
            for screen in screens() {
                for block in screen.blocks {
                    for state in states {
                        let fixture = fixture_state(screen.id, block.id, state);
                        assert_eq!(fixture.state_id(), state);
                        assert!(validate_state(&fixture).is_ok());
                        let html = render_block(screen.id, block, &fixture, locale, &catalog)
                            .unwrap_or_else(|errors| {
                                panic!("{}.{} {state} {locale}: {errors:?}", screen.id, block.id)
                            });
                        assert!(html.contains("data-block="));
                        assert!(html.contains(&format!("data-state=\"{state}\"")));
                        assert!(!html.contains('#'));
                    }
                }
            }
        }
    }
    assert_eq!(STATE_IDS.len(), 6);
}

#[test]
fn partial_lists_unavailable_sources_and_offline_marks_last_value_stale() {
    let catalog = catalog();
    let screen = &screens()[0];
    let block = &screen.blocks[0];
    let partial = fixture_state(screen.id, block.id, "partial");
    assert_eq!(partial.unavailable_sources().len(), 1);
    let html = render_block(screen.id, block, &partial, "en", &catalog).unwrap();
    assert!(html.contains("data-component=\"PartialBadge\""));
    assert!(html.contains("ph-source-list"));
    assert!(html.contains("data-component=\"ValueWithSource\""));

    let offline = fixture_state(screen.id, block.id, "offline");
    let html = render_block(screen.id, block, &offline, "en", &catalog).unwrap();
    assert!(html.contains("data-component=\"OfflineBanner\""));
    assert!(html.contains("data-stale=\"true\""));
    assert!(html.contains("data-source-ref="));
}

#[test]
fn partial_and_error_validation_rejects_broken_invariants() {
    let catalog = catalog();
    let screen = &screens()[0];
    let block = screen.blocks[0];
    let bad_partial: DataState<String> = DataState::Partial {
        values: vec![],
        unavailable: vec![],
    };
    assert!(validate_state(&bad_partial).is_err());
    assert!(render_block(screen.id, &block, &bad_partial, "en", &catalog).is_err());

    let source = UnavailableSource::new(
        "get_tx",
        SourceKind::Txid,
        None,
        format!("{}.{}.message.unavailable", screen.id, block.id),
    )
    .unwrap();
    let bad_empty = DataState::<String>::Empty {
        explanation_key: "not.a.valid.key".to_owned(),
        action_key: None,
    };
    assert!(validate_state(&bad_empty).is_err());

    let bad_loading = DataState::<String>::Loading {
        geometry: ph_ui_states::SkeletonGeometry {
            variant: ph_ui_states::SkeletonVariant::Cards,
            rows: 0,
            columns: 1,
        },
    };
    assert!(validate_state(&bad_loading).is_err());
    assert!(validate_state(&DataState::<String>::Unavailable { source }).is_ok());
}

#[test]
fn catalog_css_and_html_use_only_tokens_and_pass_color_lint() {
    let css = catalog_css();
    assert!(css.contains("var(--ph-duration-skeleton)"));
    assert!(css.contains("var(--ph-easing-skeleton)"));
    assert!(css.contains("prefers-reduced-motion"));
    assert!(scan_color_literals_text(CATALOG_CSS_PATH, &css).is_empty());

    let catalog = catalog();
    let html = catalog_html(&catalog).unwrap();
    assert!(html.contains("bootstrap.js"));
    assert!(html.contains("theme-provider.js"));
    assert!(html.contains("var(--ph-color-bg)"));
    assert!(scan_color_literals_text("tools/design/states/states-catalog.html", &html).is_empty());
    assert!(scan_color_literals(&design_root()).unwrap().is_empty());
}

#[test]
fn catalog_references_only_defined_tokens() {
    let tokens_css =
        fs::read_to_string(design_root().join("tools/design/tokens.css")).expect("tokens.css");
    let content = format!("{}{}", catalog_css(), catalog_html(&catalog()).unwrap());
    let mut rest = content.as_str();
    let mut checked = 0;
    while let Some(pos) = rest.find("var(--ph-") {
        let after_var = &rest[pos + 4..];
        let end = after_var.find(')').expect("закрывающая скобка var()");
        let name = &after_var[..end];
        assert!(
            tokens_css.contains(&format!("{name}:")),
            "неопределённый токен {name}"
        );
        checked += 1;
        rest = &after_var[end..];
    }
    assert!(checked > 30, "слишком мало проверенных ссылок на токены");
}

#[test]
fn generated_artifacts_are_idempotent_and_complete() {
    let root = design_root();
    assert!(
        generate(&root, true).is_ok(),
        "сгенерированные файлы расходятся"
    );
    assert!(generate(&root, false).is_ok());
    assert!(generate(&root, true).is_ok());

    let manifest = fixtures_manifest();
    let expected_fixtures = screens()
        .iter()
        .map(|screen| screen.blocks.len())
        .sum::<usize>()
        * (STATE_IDS.len() + 1);
    assert_eq!(
        manifest.matches("\"skeleton_variant\"").count(),
        expected_fixtures
    );
    for component in COMPONENTS {
        assert!(manifest.contains(component), "в манифесте нет {component}");
    }
    assert!(manifest.contains("\"themes\": [\"dark\", \"light\"]"));
    assert!(manifest.contains("?theme={theme}"));
    assert_eq!(THEMES, ["dark", "light"]);
    assert!(manifest.contains("\"png_baselines\": \"Planned (PH-S4B-S10)\""));

    let spec = spec_markdown();
    assert!(spec.contains(PH_S4B_U03_CONST));
    assert!(spec.contains(FIXTURES_MANIFEST_PATH));
    for component in COMPONENTS {
        assert!(spec.contains(component), "в спеке нет {component}");
    }
    for locale in LOCALES {
        assert!(labels(locale).is_ok());
    }
    assert!(labels("unknown").is_err());
}

const PH_S4B_U03_CONST: &str = "PH-S4B-U03";

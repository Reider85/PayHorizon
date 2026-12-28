use std::path::Path;

use ph_i18n::Catalog;
use ph_ui_adapter::network_health::{
    AnchorLag, FirstAttemptThreshold, NetworkHealthAdapter, SlotConcentration16, VrfHistograms,
};
use ph_ui_network_health::fixtures::{
    disconnected_state, fixture_state, network_health_blocks, validate_model,
};
use ph_ui_network_health::generator::{
    artifacts, fixtures_manifest, network_health_css, network_health_js, screen_html,
};
use ph_ui_network_health::{
    anchor_lag_alert, first_attempt_alert, generate, sort_slot_concentration_16, vrf_alert,
    workspace_root, AlertLevel, AnchorLagSample, FirstAttemptSample, SlotConcentration16Row,
    VrfNodeBin, BLOCK_IDS, LOCALES, METRIC_ANCHOR_LAG, METRIC_FIRST_ATTEMPT_RATIO,
    METRIC_SLOT_CONCENTRATION_16, METRIC_VRF_HISTOGRAM, NETWORK_HEALTH_CSS_PATH,
    NETWORK_HEALTH_HTML_PATH, NETWORK_HEALTH_JS_PATH, NETWORK_HEALTH_STATES_HTML_PATH, SCREEN_ID,
    SPEC_PATH, STATE_IDS,
};
use ph_ui_states::{
    render_block, DataState, Provenance, SourceKind, UnavailableSource, ValueWithSource,
    READY_STATE,
};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
}

fn catalog() -> Catalog {
    ph_i18n::load(root()).expect("i18n контур должен читаться")
}

fn provenance(reference: &str) -> Provenance {
    Provenance::new(SourceKind::PrometheusMetric, reference.to_owned(), true)
        .expect("валидный proposal-источник Prometheus")
}

fn unavailable(metric: &'static str, key: &'static str) -> UnavailableSource {
    UnavailableSource::new(
        metric,
        SourceKind::PrometheusMetric,
        Some(metric.to_owned()),
        key,
    )
    .expect("валидный источник")
}

/// Честный адаптер «мониторинг не подключён»: только Unavailable, без данных.
struct DisconnectedAdapter;

impl NetworkHealthAdapter for DisconnectedAdapter {
    fn vrf_histograms(&self, _epoch: &str) -> DataState<VrfHistograms> {
        DataState::Unavailable {
            source: unavailable(
                METRIC_VRF_HISTOGRAM,
                "network-health.vrf-histograms.message.unavailable",
            ),
        }
    }

    fn first_attempt_threshold(&self, _epoch: &str) -> DataState<FirstAttemptThreshold> {
        DataState::Unavailable {
            source: unavailable(
                METRIC_FIRST_ATTEMPT_RATIO,
                "network-health.first-attempt-threshold.message.unavailable",
            ),
        }
    }

    fn anchor_lag(&self, _network: &str) -> DataState<AnchorLag> {
        DataState::Unavailable {
            source: unavailable(
                METRIC_ANCHOR_LAG,
                "network-health.anchor-lag.message.unavailable",
            ),
        }
    }

    fn slot_concentration_16(&self, _prefix16: &str) -> DataState<SlotConcentration16> {
        DataState::Unavailable {
            source: unavailable(
                METRIC_SLOT_CONCENTRATION_16,
                "network-health.slot-concentration-16.message.unavailable",
            ),
        }
    }

    fn network_status(&self) -> DataState<ph_ui_network_health::NetworkStatus> {
        DataState::Unavailable {
            source: unavailable(
                METRIC_ANCHOR_LAG,
                "network-health.anchor-lag.message.unavailable",
            ),
        }
    }
}

#[test]
fn model_covers_all_network_health_blocks_states_and_locales() {
    let catalog = catalog();
    assert_eq!(network_health_blocks().len(), BLOCK_IDS.len());
    assert!(
        validate_model(&catalog).is_ok(),
        "{:?}",
        validate_model(&catalog)
    );
}

#[test]
fn fixtures_have_no_fake_values_and_unavailable_has_no_value_field() {
    let catalog = catalog();
    for block in network_health_blocks() {
        for state in STATE_IDS {
            let fixture = fixture_state(block, state).expect("фикстура валидна");
            for locale in LOCALES {
                let html = render_block(SCREEN_ID, block, &fixture, locale, &catalog)
                    .expect("блок рендерится");
                if state == "unavailable" {
                    assert!(
                        !html.contains("data-component=\"ValueWithSource\""),
                        "unavailable не должен содержать значение: {}",
                        block.id
                    );
                    assert!(html.contains("data-component=\"UnavailableBadge\""));
                    assert!(html.contains("aria-describedby="));
                }
                for part in html.split("class=\"ph-value-text\"").skip(1) {
                    let text = part.split('<').next().unwrap_or("");
                    assert!(
                        !text.chars().any(|ch| ch.is_ascii_digit()),
                        "фикстура содержит число: {text}"
                    );
                }
            }
        }
        let disconnected = disconnected_state(block).expect("автономное состояние");
        assert_eq!(disconnected.state_id(), "unavailable");
        assert!(disconnected.values().is_empty());
    }
}

#[test]
fn screen_contains_all_blocks_templates_i18n_catalog_and_chart_alternatives() {
    let html = screen_html(&catalog()).expect("экран генерируется");
    for block in BLOCK_IDS {
        assert!(html.contains(&format!("data-block-slot=\"{block}\"")));
        for locale in LOCALES {
            for state in STATE_IDS {
                assert!(html.contains(&format!("id=\"ph-tpl-{locale}-{block}-{state}\"")));
            }
        }
    }
    assert!(html.contains("window.PH_NETWORK_HEALTH_CATALOG"));
    assert!(html.contains("window.PH_NETWORK_HEALTH_FIXTURES"));
    assert!(html.contains("network-health.js"));
    assert!(html.contains("ph-skip-link"));
    assert!(html.contains("data-route-link=\"network-health\""));
    assert!(html.contains("prometheus_metric (proposal)"));

    let js = network_health_js();
    assert!(js.contains("table-alternative"));
    assert!(js.contains("scope', 'col'"));
    assert!(js.contains("aria-describedby"));
    assert!(js.contains("provenanceValid"));
    assert!(js.contains("prometheus_metric"));
    assert!(js.contains("proposal"));
    assert!(js.contains("hostile_percent: 25"));
    assert!(js.contains("first_attempt_target_percent: 99"));
    assert!(js.contains("anchor_lag_seconds: 600"));
    assert!(js.contains("anchor_skip_alert: 2"));
    assert!(js.contains("vrf-histograms"));
    assert!(js.contains("first-attempt-threshold"));
    assert!(js.contains("anchor-lag"));
    assert!(js.contains("slot-concentration-16"));

    let css = network_health_css();
    assert!(css.contains("var(--ph-color-component-chart-bar)"));
    assert!(css.contains("var(--ph-color-component-chart-bar-threshold)"));
    assert!(css.contains("var(--ph-duration-normal)"));
    assert!(css.contains("var(--ph-easing-dag)"));
    assert!(css.contains("prefers-reduced-motion"));
    assert!(!css.contains('#'));
}

#[test]
fn generated_artifacts_match_repository_and_manifest_has_168_fixtures() {
    assert!(generate(root(), true).is_ok());
    let expected = artifacts(&catalog()).expect("артефакты генерируются");
    assert_eq!(expected.len(), 6);
    assert_eq!(expected[0].0, NETWORK_HEALTH_CSS_PATH);
    assert_eq!(expected[1].0, NETWORK_HEALTH_JS_PATH);
    assert_eq!(expected[2].0, NETWORK_HEALTH_HTML_PATH);
    assert_eq!(expected[3].0, NETWORK_HEALTH_STATES_HTML_PATH);
    assert_eq!(expected[4].0, SPEC_PATH);

    let manifest = fixtures_manifest();
    assert!(
        !manifest.contains("\"\""),
        "манифест содержит пустую строку/двойные кавычки"
    );
    assert!(manifest.contains("\"notice\": \"Generated by ph_ui_network_health"));
    assert_eq!(
        manifest.matches("\"url\":").count(),
        BLOCK_IDS.len() * STATE_IDS.len() * 2 * 3
    );
    assert_eq!(
        manifest
            .matches(&format!("\"state\": \"{READY_STATE}\""))
            .count(),
        BLOCK_IDS.len() * 2 * 3
    );
}

#[test]
fn honest_disconnected_adapter_returns_only_unavailable() {
    let adapter = DisconnectedAdapter;
    assert_eq!(adapter.vrf_histograms("epoch").state_id(), "unavailable");
    assert_eq!(
        adapter.first_attempt_threshold("epoch").state_id(),
        "unavailable"
    );
    assert_eq!(adapter.anchor_lag("BTC").state_id(), "unavailable");
    assert_eq!(
        adapter.slot_concentration_16("10.0").state_id(),
        "unavailable"
    );
    assert_eq!(adapter.network_status().state_id(), "unavailable");
}

#[test]
fn alert_thresholds_follow_architect_slo_and_kpi() {
    assert_eq!(ph_ui_network_health::HOSTILE_SLOT_ALERT_PERCENT, 25);
    assert_eq!(ph_ui_network_health::FIRST_ATTEMPT_TARGET_PERCENT, 99);
    assert_eq!(ph_ui_network_health::ANCHOR_LAG_TARGET_SECONDS, 600);
    assert_eq!(ph_ui_network_health::ANCHOR_SKIP_ALERT_COUNT, 2);

    assert_eq!(vrf_alert(25), AlertLevel::Normal);
    assert_eq!(vrf_alert(26), AlertLevel::Alert);
    assert_eq!(first_attempt_alert(99), AlertLevel::Alert);
    assert_eq!(first_attempt_alert(100), AlertLevel::Normal);
    assert_eq!(anchor_lag_alert(600, 0), AlertLevel::Normal);
    assert_eq!(anchor_lag_alert(601, 0), AlertLevel::Alert);
    assert_eq!(anchor_lag_alert(0, 2), AlertLevel::Alert);

    let source = provenance(METRIC_VRF_HISTOGRAM);
    let _bin = VrfNodeBin {
        node: ValueWithSource::new("node-a".to_owned(), source.clone()),
        hostile_percent: ValueWithSource::new(26_u16, source.clone()),
    };
    let _first = FirstAttemptSample {
        epoch: ValueWithSource::new("epoch-1".to_owned(), source.clone()),
        ratio_percent: ValueWithSource::new(99_u16, source.clone()),
    };
    let _anchor = AnchorLagSample {
        network: ValueWithSource::new("BTC".to_owned(), source.clone()),
        lag_seconds: ValueWithSource::new(601_u32, source.clone()),
        consecutive_skips: ValueWithSource::new(2_u8, source.clone()),
    };
    let mut rows = vec![
        SlotConcentration16Row {
            prefix16: ValueWithSource::new("10.0".to_owned(), source.clone()),
            share_percent: ValueWithSource::new(12_u16, source.clone()),
            nodes: ValueWithSource::new("node-a".to_owned(), source.clone()),
        },
        SlotConcentration16Row {
            prefix16: ValueWithSource::new("10.1".to_owned(), source.clone()),
            share_percent: ValueWithSource::new(30_u16, source.clone()),
            nodes: ValueWithSource::new("node-b".to_owned(), source),
        },
    ];
    sort_slot_concentration_16(&mut rows);
    assert_eq!(rows[0].prefix16.value(), "10.1");
    assert_eq!(rows[1].prefix16.value(), "10.0");
}

#[test]
fn workspace_root_points_to_repository() {
    assert!(workspace_root().join("analytics/BACKLOG.md").is_file());
}

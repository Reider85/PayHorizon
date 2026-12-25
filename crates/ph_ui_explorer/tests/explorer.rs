use std::path::Path;

use ph_i18n::Catalog;
use ph_ui_explorer::fixtures::{
    disconnected_state, explorer_blocks, fixture_state, validate_model,
};
use ph_ui_explorer::generator::{artifacts, fixtures_manifest, screen_html};
use ph_ui_explorer::{
    workspace_root, AgentDetail, Anchor, DhtTopology, ExplorerAdapter, ExplorerEvent,
    ExplorerEventKind, SourceChain, Subscription, TxDetail, WitnessRound, BLOCK_IDS, LOCALES,
    SCREEN_ID, STATE_IDS,
};
use ph_ui_states::{render_block, DataState, UiError, UnavailableSource, READY_STATE};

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

/// Честный адаптер «источник не подключён»: только Unavailable и Offline, без данных.
struct DisconnectedAdapter;

impl ExplorerAdapter for DisconnectedAdapter {
    fn dht_map(&self, _prefix16: &str) -> DataState<DhtTopology> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "dht://buckets/{prefix}/peers",
                ph_ui_states::SourceKind::DhtKey,
                None,
                "explorer.dht-map.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn source_chain(&self, _agent: &str) -> DataState<SourceChain> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "chain://agent/{addr}",
                ph_ui_states::SourceKind::DhtKey,
                None,
                "explorer.source-chain-browser.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn witness_rounds(&self, _committee: &str) -> DataState<Vec<WitnessRound>> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "round + get_witness_proof(txid)",
                ph_ui_states::SourceKind::Round,
                None,
                "explorer.witness-rounds.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn anchors(&self, _network: &str) -> DataState<Vec<Anchor>> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "anchor_id (BTC OP_RETURN / ETH calldata)",
                ph_ui_states::SourceKind::AnchorId,
                None,
                "explorer.anchors.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn tx_detail(&self, _txid: &str) -> DataState<TxDetail> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "get_tx(txid)",
                ph_ui_states::SourceKind::Txid,
                None,
                "explorer.tx-agent-detail.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn agent_detail(&self, _agent: &str) -> DataState<AgentDetail> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "chain://agent/{addr}",
                ph_ui_states::SourceKind::DhtKey,
                None,
                "explorer.tx-agent-detail.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn subscribe(
        &self,
        _events: &[ExplorerEventKind],
        _on_event: Box<dyn Fn(ExplorerEvent)>,
    ) -> Result<Subscription, UiError> {
        Err(
            UiError::new("TRANSPORT", None, true, "explorer.dht-map.message.error")
                .expect("валидная ошибка"),
        )
    }
}

#[test]
fn model_covers_all_explorer_blocks_states_and_locales() {
    let catalog = catalog();
    assert_eq!(explorer_blocks().len(), BLOCK_IDS.len());
    assert!(
        validate_model(&catalog).is_ok(),
        "{:?}",
        validate_model(&catalog)
    );
}

#[test]
fn fixtures_have_no_fake_values_and_unavailable_has_no_value_field() {
    let catalog = catalog();
    for block in explorer_blocks() {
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
fn screen_contains_all_blocks_templates_and_i18n_catalog() {
    let html = screen_html(&catalog()).expect("экран генерируется");
    for block in BLOCK_IDS {
        assert!(html.contains(&format!("data-block-slot=\"{block}\"")));
        for locale in LOCALES {
            for state in STATE_IDS {
                assert!(html.contains(&format!("id=\"ph-tpl-{locale}-{block}-{state}\"")));
            }
        }
    }
    assert!(html.contains("window.PH_EXPLORER_CATALOG"));
    assert!(html.contains("window.PH_EXPLORER_FIXTURES"));
    assert!(html.contains("explorer.js"));
    assert!(html.contains("ph-skip-link"));
    assert!(html.contains("data-route-link=\"explorer\""));
}

#[test]
fn generated_artifacts_match_repository_and_manifest_has_210_fixtures() {
    assert!(ph_ui_explorer::generate(root(), true).is_ok());
    let expected = artifacts(&catalog()).expect("артефакты генерируются");
    assert_eq!(expected.len(), 6);
    let manifest = fixtures_manifest();
    assert!(
        !manifest.contains("\"\""),
        "манифест содержит пустую строку/двойные кавычки"
    );
    assert!(manifest.contains("\"notice\": \"Generated by ph_ui_explorer"));
    assert_eq!(
        manifest.matches("\"url\":").count(),
        5 * STATE_IDS.len() * 2 * 3
    );
    assert_eq!(
        manifest
            .matches(&format!("\"state\": \"{READY_STATE}\""))
            .count(),
        5 * 2 * 3
    );
}

#[test]
fn honest_disconnected_adapter_returns_only_unavailable() {
    let adapter = DisconnectedAdapter;
    assert_eq!(adapter.dht_map("all").state_id(), "unavailable");
    assert_eq!(adapter.source_chain("agent").state_id(), "unavailable");
    assert_eq!(adapter.witness_rounds("all").state_id(), "unavailable");
    assert_eq!(adapter.anchors("all").state_id(), "unavailable");
    assert_eq!(adapter.tx_detail("tx").state_id(), "unavailable");
    assert_eq!(adapter.agent_detail("agent").state_id(), "unavailable");
    assert!(adapter
        .subscribe(&[ExplorerEventKind::Finalized], Box::new(|_| {}))
        .is_err());
}

#[test]
fn workspace_root_points_to_repository() {
    assert!(workspace_root().join("analytics/BACKLOG.md").is_file());
}

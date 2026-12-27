#![forbid(unsafe_code)]

use std::sync::Arc;

use ph_ui_agent_console::AgentConsoleAdapter;
#[cfg(feature = "dev-mock")]
use ph_ui_agent_console::{validate_delegation_graph, verify_mcp_response, McpTool};
use ph_ui_explorer::ExplorerAdapter;
use ph_ui_screens::SCREENS;
#[cfg(feature = "dev-mock")]
use ph_ui_states::ValueWithSource;
use ph_ui_states::{DataState, SourceKind};

use ph_ui_adapter::network_health::NetworkHealthAdapter;
use ph_ui_adapter::wallet::WalletAdapter;
use ph_ui_adapter::{
    all_block_ids, all_block_specs, block_spec, connection_unavailable_source, is_mock_reference,
    real_provenance, unavailable_state, validate_adapter_state, validate_network_status,
    AdapterEvent, AdapterMode, DataSource, DataSourceId, EventKind, PayHorizonAdapter,
    RealDataSource, SubscriptionManager, Transport, TransportError, HEADER_STATUS_ID,
};

#[test]
fn all_sixteen_blocks_match_screens_model() {
    let from_screens: Vec<String> = SCREENS
        .iter()
        .flat_map(|screen| {
            screen
                .blocks
                .iter()
                .map(|block| format!("{}.{}", screen.id, block.id))
        })
        .collect();
    let ids: Vec<String> = all_block_ids()
        .iter()
        .map(|id| id.as_str().to_owned())
        .collect();
    assert_eq!(ids, from_screens);
    assert_eq!(ids.len(), 16);
    for spec in all_block_specs() {
        assert_eq!(spec.id.screen(), spec.screen);
        assert!(spec.id.as_str().starts_with(&format!("{}.", spec.screen)));
        assert!(spec.geometry.rows > 0);
        assert!(!spec.allowed_kinds().is_empty());
        assert!(block_spec(spec.id).is_some());
    }
}

#[test]
fn prod_adapter_without_transport_returns_unavailable_for_every_block() {
    let adapter = PayHorizonAdapter::prod(None);
    assert_eq!(adapter.mode(), AdapterMode::Prod);
    for id in all_block_ids() {
        let state: DataState<String> = unavailable_state(id);
        assert_eq!(state.state_id(), "unavailable");
        assert!(state.values().is_empty());
        assert_eq!(adapter.fetch_string(id, "query"), state);
        assert!(validate_adapter_state(id, &state, false).is_ok());
        let source = state.unavailable_sources()[0].clone();
        assert_eq!(source.data_source(), id.as_str());
        assert!(source.i18n_key().ends_with(".message.unavailable"));
    }
    let header: DataState<String> = ph_ui_adapter::unavailable_header_status();
    assert_eq!(header.state_id(), "unavailable");
    assert!(validate_network_status(&header, false).is_ok());
    assert!(adapter
        .subscribe(&[EventKind::Finalized], Box::new(|_| {}))
        .is_err());
}

#[test]
fn header_unavailable_source_has_mandatory_provenance() {
    let source = connection_unavailable_source(HEADER_STATUS_ID.as_str());
    assert_eq!(source.data_source(), HEADER_STATUS_ID.as_str());
    assert_eq!(source.kind(), SourceKind::DhtKey);
    assert_eq!(source.i18n_key(), "network.connection.message.unavailable");
    assert!(source.tooltip_text().contains(HEADER_STATUS_ID.as_str()));
}

struct StubTransport {
    fail: bool,
}

impl Transport for StubTransport {
    fn fetch(&self, source: DataSourceId, query: &str) -> Result<String, TransportError> {
        if self.fail {
            Err(TransportError::new("TRANSPORT", "stub failure"))
        } else {
            Ok(format!("real-response:{source}:{query}"))
        }
    }

    fn subscribe(
        &self,
        _events: &[EventKind],
        _on_event: Box<dyn Fn(AdapterEvent)>,
    ) -> Result<Box<dyn FnOnce()>, TransportError> {
        Ok(Box::new(|| {}))
    }
}

#[test]
fn real_transport_ready_and_error_states_preserve_provenance() {
    let real = RealDataSource::new(Some(Arc::new(StubTransport { fail: false })));
    assert!(real.has_transport());
    let id = DataSourceId::new("explorer.tx-agent-detail");
    let state = real.fetch(id, "tx-42");
    assert_eq!(state.state_id(), "ready");
    assert!(validate_adapter_state(id, &state, false).is_ok());
    let value = &state.values()[0];
    assert_eq!(
        value.value(),
        "real-response:explorer.tx-agent-detail:tx-42"
    );
    assert_eq!(value.source().kind(), SourceKind::Txid);
    assert!(value.source().reference().contains("tx-42"));

    let failing = RealDataSource::new(Some(Arc::new(StubTransport { fail: true })));
    let error_state = failing.fetch(id, "tx-42");
    assert_eq!(error_state.state_id(), "error");
    assert_eq!(
        match &error_state {
            DataState::Error { error } => error.code(),
            _ => unreachable!(),
        },
        "TRANSPORT"
    );
    assert!(validate_adapter_state(id, &error_state, false).is_ok());

    let provenance = real_provenance(id, "");
    assert_eq!(provenance.kind(), SourceKind::Txid);
    assert!(!is_mock_reference(provenance.reference()));
}

#[test]
fn subscriptions_route_events_and_transition_to_offline_on_disconnect() {
    let mut manager = SubscriptionManager::from_screens();
    let subscribed = manager.subscribed_blocks();
    // Строго из `ui-screens-v0.md` §3: 8 блоков с live-подписками.
    assert_eq!(subscribed.len(), 8);

    let txid = real_provenance(DataSourceId::new("explorer.source-chain-browser"), "tx-1");
    let transitions = manager.deliver(&AdapterEvent::new(EventKind::Finalized, txid.clone()));
    // Строго по `ui-screens-v0.md` §3: finalized слушают 6 блоков.
    assert_eq!(transitions.len(), 6);
    assert!(transitions.iter().all(|item| item.action == "refresh"));

    let offline = manager.deliver(&AdapterEvent::new(EventKind::Offline, txid.clone()));
    assert_eq!(offline.len(), 8);
    assert!(offline.iter().all(|item| item.action == "offline"));
    assert!(manager
        .deliver(&AdapterEvent::new(EventKind::Finalized, txid.clone()))
        .is_empty());
    assert_eq!(manager.backoff_delay_ms(), 1000);

    let reloaded = manager.deliver(&AdapterEvent::new(EventKind::Reconnected, txid));
    assert_eq!(reloaded.len(), 8);
    assert!(reloaded.iter().all(|item| item.action == "reload"));
    assert_eq!(manager.backoff_delay_ms(), 500);
    assert_eq!(manager.reconnect_attempt(), 0);
}

#[test]
fn backoff_is_deterministic_and_bounded() {
    let mut manager = SubscriptionManager::new();
    let mut expected = vec![500, 1000, 2000, 4000, 8000, 16000, 30000, 30000];
    for delay in expected.drain(..) {
        assert_eq!(manager.backoff_delay_ms(), delay);
        manager.disconnect();
    }
    assert_eq!(manager.backoff_delay_ms(), 30000);
}

#[test]
fn generated_spec_and_no_mock_gate_are_idempotent() {
    let root = ph_ui_adapter::workspace_root();
    assert!(ph_ui_adapter::spec::generate(&root, true).is_ok());
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_check_no_mock_in_prod"))
        .output()
        .expect("запуск гейта no-mock");
    assert!(
        output.status.success(),
        "гейт no-mock должен быть зелёным: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    // Негативный кейс: dev-mock в default features блокируется гейтом.
    let temp = std::env::temp_dir().join(format!("ph-ui-adapter-no-mock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);
    std::fs::create_dir_all(temp.join("crates/ph_ui_adapter/src")).unwrap();
    std::fs::write(
        temp.join("crates/ph_ui_adapter/Cargo.toml"),
        "[features]\ndefault = [\"dev-mock\"]\ndev-mock = []\n",
    )
    .unwrap();
    std::fs::write(temp.join("crates/ph_ui_adapter/src/lib.rs"), "").unwrap();
    let blocked = std::process::Command::new(env!("CARGO_BIN_EXE_check_no_mock_in_prod"))
        .arg("--root")
        .arg(&temp)
        .output()
        .expect("запуск гейта no-mock на негативном кейсе");
    assert!(!blocked.status.success());
    assert!(String::from_utf8_lossy(&blocked.stderr).contains("default features"));
    let _ = std::fs::remove_dir_all(&temp);
}

// ── Контракты экранов в prod ──────────────────────────────────────────────────

#[test]
fn screen_contracts_prod_are_all_unavailable() {
    let adapter = PayHorizonAdapter::prod(None);
    assert_eq!(adapter.dht_map("10.0").state_id(), "unavailable");
    assert_eq!(adapter.source_chain("agent").state_id(), "unavailable");
    assert_eq!(adapter.witness_rounds("standard").state_id(), "unavailable");
    assert_eq!(adapter.anchors("btc").state_id(), "unavailable");
    assert_eq!(adapter.tx_detail("tx").state_id(), "unavailable");
    assert_eq!(adapter.agent_detail("agent").state_id(), "unavailable");
    assert_eq!(adapter.acp_inspector("session").state_id(), "unavailable");
    assert_eq!(adapter.delegation_graph("agent").state_id(), "unavailable");
    assert_eq!(adapter.escrow_timeline("tx").state_id(), "unavailable");
    assert_eq!(
        adapter.mcp_playground("get_tx", "{}").state_id(),
        "unavailable"
    );
    assert_eq!(adapter.balances("agent").state_id(), "unavailable");
    assert_eq!(
        adapter.witness_fee_report("epoch").state_id(),
        "unavailable"
    );
    assert_eq!(adapter.agent_keys("agent").state_id(), "unavailable");
    assert_eq!(adapter.vrf_histograms("epoch").state_id(), "unavailable");
    assert_eq!(
        adapter.first_attempt_threshold("epoch").state_id(),
        "unavailable"
    );
    assert_eq!(adapter.anchor_lag("btc").state_id(), "unavailable");
    assert_eq!(
        adapter.slot_concentration_16("10.0").state_id(),
        "unavailable"
    );
    assert_eq!(adapter.network_status().state_id(), "unavailable");
}

#[cfg(not(feature = "dev-mock"))]
#[test]
fn dev_mock_constructor_rejected_without_feature() {
    let errors = PayHorizonAdapter::dev_mock(None)
        .err()
        .expect("dev-mock выключен");
    assert!(errors[0].contains("dev-mock"));
}

#[cfg(feature = "dev-mock")]
#[test]
fn dev_mock_models_are_structurally_valid_and_explicitly_marked() {
    use ph_ui_adapter::dev_mock::mock_value;

    let adapter = PayHorizonAdapter::dev_mock(None).expect("feature включён");
    assert_eq!(adapter.mode(), AdapterMode::DevMock);

    let dht = adapter.dht_map("10.0");
    assert!(validate_adapter_state(DataSourceId::new("explorer.dht-map"), &dht, true).is_ok());
    let topology = dht.values()[0].value();
    assert!(topology
        .peers
        .iter()
        .all(|peer| is_mock_reference(peer.node_id.source().reference())
            && is_mock_reference(peer.prefix16.source().reference())));

    let chain = adapter.source_chain("agent");
    assert!(validate_adapter_state(
        DataSourceId::new("explorer.source-chain-browser"),
        &chain,
        true
    )
    .is_ok());
    assert!(chain.values()[0]
        .value()
        .records
        .iter()
        .all(|record| is_mock_reference(record.txid.source().reference())));

    let rounds = adapter.witness_rounds("standard");
    assert!(
        validate_adapter_state(DataSourceId::new("explorer.witness-rounds"), &rounds, true).is_ok()
    );
    let anchors = adapter.anchors("btc");
    assert!(validate_adapter_state(DataSourceId::new("explorer.anchors"), &anchors, true).is_ok());
    let tx = adapter.tx_detail("tx");
    assert!(
        validate_adapter_state(DataSourceId::new("explorer.tx-agent-detail"), &tx, true).is_ok()
    );
    let agent = adapter.agent_detail("agent");
    assert!(
        validate_adapter_state(DataSourceId::new("explorer.tx-agent-detail"), &agent, true).is_ok()
    );

    let session = adapter.acp_inspector("session");
    assert!(validate_adapter_state(
        DataSourceId::new("agent-console.acp-inspector"),
        &session,
        true
    )
    .is_ok());
    assert_eq!(
        session.values()[0].value().phase.value().as_str(),
        "NEGOTIATED"
    );

    let graph = adapter.delegation_graph("agent");
    assert!(validate_adapter_state(
        DataSourceId::new("agent-console.delegation-graph"),
        &graph,
        true
    )
    .is_ok());
    assert!(validate_delegation_graph(graph.values()[0].value()).is_ok());
    assert!(graph.values()[0]
        .value()
        .edges
        .iter()
        .all(|edge| is_mock_reference(edge.escrow_txid.source().reference())));

    let escrow = adapter.escrow_timeline("tx");
    assert!(validate_adapter_state(
        DataSourceId::new("agent-console.escrow-timeline"),
        &escrow,
        true
    )
    .is_ok());
    let mcp = adapter.mcp_playground(McpTool::GetTx.as_str(), "{}");
    assert!(validate_adapter_state(
        DataSourceId::new("agent-console.mcp-playground"),
        &mcp,
        true
    )
    .is_ok());
    // Mock не выдает криптографическую верификацию подписи node_id (AI-2).
    assert!(!verify_mcp_response(mcp.values()[0].value()));

    macro_rules! check_ready {
        ($id:expr, $state:expr) => {{
            let id = $id;
            let state = $state;
            assert_eq!(state.state_id(), "ready", "блок {id}");
            assert!(
                validate_adapter_state(id, &state, true).is_ok(),
                "блок {id}"
            );
        }};
    }
    check_ready!(
        DataSourceId::new("wallet.balances"),
        adapter.balances("agent")
    );
    check_ready!(
        DataSourceId::new("wallet.witness-fee-report"),
        adapter.witness_fee_report("epoch")
    );
    check_ready!(
        DataSourceId::new("wallet.agent-keys"),
        adapter.agent_keys("agent")
    );
    check_ready!(
        DataSourceId::new("network-health.vrf-histograms"),
        adapter.vrf_histograms("epoch")
    );
    check_ready!(
        DataSourceId::new("network-health.first-attempt-threshold"),
        adapter.first_attempt_threshold("epoch")
    );
    check_ready!(
        DataSourceId::new("network-health.anchor-lag"),
        adapter.anchor_lag("btc")
    );
    check_ready!(
        DataSourceId::new("network-health.slot-concentration-16"),
        adapter.slot_concentration_16("10.0")
    );

    let header = adapter.network_status();
    assert!(validate_network_status(&header, true).is_ok());
    let status = header.values()[0].value();
    assert_eq!(status.tip_height.source().kind(), SourceKind::Round);
    assert_eq!(
        status.last_anchor_round.source().kind(),
        SourceKind::AnchorId
    );
    assert!(is_mock_reference(status.tip_height.source().reference()));

    let raw = adapter.fetch_string(DataSourceId::new("wallet.balances"), "agent");
    assert!(
        raw.state_id() == "ready"
            && validate_adapter_state(DataSourceId::new("wallet.balances"), &raw, true).is_ok()
    );

    // Проверка type-level: ValueWithSource всегда требует Provenance; mock-значение помечено.
    let sample: ValueWithSource<String> = mock_value(
        "mock://sample".to_owned(),
        DataSourceId::new("wallet.balances"),
        SourceKind::Txid,
        "sample",
        "",
    );
    assert!(is_mock_reference(sample.source().reference()));
}

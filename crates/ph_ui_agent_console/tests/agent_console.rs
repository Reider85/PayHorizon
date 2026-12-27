use std::path::Path;

use ph_i18n::Catalog;
use ph_ui_agent_console::fixtures::{
    agent_console_blocks, disconnected_state, fixture_state, validate_model,
};
use ph_ui_agent_console::generator::{artifacts, dag_js, fixtures_manifest, screen_html};
use ph_ui_agent_console::{
    validate_delegation_graph, verify_mcp_response, workspace_root, AcpPhase, AcpSession,
    AgentConsoleAdapter, AgentConsoleEvent, AgentConsoleEventKind, DelegationEdge, DelegationGraph,
    DelegationNode, DelegationStatus, EscrowTimeline, GraphError, McpResponse, McpSignature,
    McpTool, Subscription, TypedReject, BLOCK_IDS, LOCALES, MAX_DELEGATION_DEPTH, SCREEN_ID,
    STATE_IDS,
};
use ph_ui_states::{
    render_block, DataState, Provenance, SourceKind, UiError, UnavailableSource, ValueWithSource,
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

fn provenance(kind: SourceKind, reference: &str) -> Provenance {
    Provenance::new(kind, reference, false).expect("валидный источник")
}

/// Честный адаптер «источник не подключён»: только Unavailable, без данных.
struct DisconnectedAdapter;

impl AgentConsoleAdapter for DisconnectedAdapter {
    fn acp_inspector(&self, _session_id: &str) -> DataState<AcpSession> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "escrow_txid / settle_txid (ARCHITECT §12)",
                SourceKind::Txid,
                None,
                "agent-console.acp-inspector.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn delegation_graph(&self, _agent: &str) -> DataState<DelegationGraph> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "a2a/card/{agent_id} (ARCHITECT §13)",
                SourceKind::DhtKey,
                None,
                "agent-console.delegation-graph.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn escrow_timeline(&self, _escrow_txid: &str) -> DataState<EscrowTimeline> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "escrow_txid / settle_txid",
                SourceKind::Txid,
                None,
                "agent-console.escrow-timeline.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn mcp_playground(&self, _tool: &str, _args: &str) -> DataState<McpResponse> {
        DataState::Unavailable {
            source: UnavailableSource::new(
                "результаты get_tx / get_witness_proof (ARCHITECT §11)",
                SourceKind::Txid,
                None,
                "agent-console.mcp-playground.message.unavailable",
            )
            .expect("валидный источник"),
        }
    }
    fn subscribe(
        &self,
        _events: &[AgentConsoleEventKind],
        _on_event: Box<dyn Fn(AgentConsoleEvent)>,
    ) -> Result<Subscription, UiError> {
        Err(UiError::new(
            "TRANSPORT",
            None,
            true,
            "agent-console.acp-inspector.message.error",
        )
        .expect("валидная ошибка"))
    }
}

#[test]
fn model_covers_all_agent_console_blocks_states_and_locales() {
    let catalog = catalog();
    assert_eq!(agent_console_blocks().len(), BLOCK_IDS.len());
    assert!(
        validate_model(&catalog).is_ok(),
        "{:?}",
        validate_model(&catalog)
    );
}

#[test]
fn fixtures_have_no_fake_values_and_unavailable_has_no_value_field() {
    let catalog = catalog();
    for block in agent_console_blocks() {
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
fn screen_contains_all_blocks_templates_i18n_catalog_and_dag_component() {
    let html = screen_html(&catalog()).expect("экран генерируется");
    for block in BLOCK_IDS {
        assert!(html.contains(&format!("data-block-slot=\"{block}\"")));
        for locale in LOCALES {
            for state in STATE_IDS {
                assert!(html.contains(&format!("id=\"ph-tpl-{locale}-{block}-{state}\"")));
            }
        }
    }
    assert!(html.contains("window.PH_AGENT_CONSOLE_CATALOG"));
    assert!(html.contains("window.PH_AGENT_CONSOLE_FIXTURES"));
    assert!(html.contains("dag.js"));
    assert!(html.contains("agent-console.js"));
    assert!(html.contains("ph-skip-link"));
    assert!(html.contains("data-route-link=\"agent-console\""));

    let dag = dag_js();
    assert!(dag.contains("window.PHDelegationDag"));
    assert!(dag.contains("ArrowRight"));
    assert!(dag.contains("Enter"));
    assert!(dag.contains("onDrilldown"));
    assert!(dag.contains("MAX_DEPTH = 3"));
}

#[test]
fn generated_artifacts_match_repository_and_manifest_has_168_fixtures() {
    assert!(ph_ui_agent_console::generate(root(), true).is_ok());
    let expected = artifacts(&catalog()).expect("артефакты генерируются");
    assert_eq!(expected.len(), 8);
    let manifest = fixtures_manifest();
    assert!(
        !manifest.contains("\"\""),
        "манифест содержит пустую строку/двойные кавычки"
    );
    assert!(manifest.contains("\"notice\": \"Generated by ph_ui_agent_console"));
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
    assert_eq!(adapter.acp_inspector("session").state_id(), "unavailable");
    assert_eq!(adapter.delegation_graph("agent").state_id(), "unavailable");
    assert_eq!(adapter.escrow_timeline("txid").state_id(), "unavailable");
    assert_eq!(
        adapter.mcp_playground("get_balance", "").state_id(),
        "unavailable"
    );
    assert!(adapter
        .subscribe(&[AgentConsoleEventKind::Finalized], Box::new(|_| {}))
        .is_err());
}

#[test]
fn acp_lifecycle_and_typed_reject_follow_architect_12() {
    assert!(AcpPhase::Negotiated.can_transition_to(AcpPhase::Tasked));
    assert!(AcpPhase::Tasked.can_transition_to(AcpPhase::Settled));
    assert!(AcpPhase::Tasked.can_transition_to(AcpPhase::Timeout));
    assert!(!AcpPhase::Settled.can_transition_to(AcpPhase::Tasked));
    assert!(!AcpPhase::Settled.can_transition_to(AcpPhase::Settled));
    assert!(TypedReject::new("DOUBLE_SETTLE", "AI-5", None).is_ok());
    assert!(TypedReject::new("UNKNOWN", "AI-5", None).is_err());
}

#[test]
fn delegation_graph_enforces_acyclicity_depth_and_node_existence() {
    let source = provenance(SourceKind::DhtKey, "a2a/card/{agent_id}");
    let tx_source = provenance(SourceKind::Txid, "escrow_txid каждого хопа");
    let node = |id: &str, depth: u8| DelegationNode {
        agent_id: ValueWithSource::new(id.to_owned(), source.clone()),
        capabilities: vec![ValueWithSource::new("translate".to_owned(), source.clone())],
        depth: ValueWithSource::new(depth, source.clone()),
    };
    let edge = |from: &str, to: &str| DelegationEdge {
        from: ValueWithSource::new(from.to_owned(), source.clone()),
        to: ValueWithSource::new(to.to_owned(), source.clone()),
        capability: ValueWithSource::new("translate".to_owned(), source.clone()),
        status: ValueWithSource::new(DelegationStatus::Settled, tx_source.clone()),
        escrow_txid: ValueWithSource::new("escrow".to_owned(), tx_source.clone()),
        settle_txid: None,
    };
    let valid = DelegationGraph {
        nodes: vec![node("A", 0), node("B", 1), node("C", 2)],
        edges: vec![edge("A", "B"), edge("B", "C")],
        unavailable_cards: Vec::new(),
    };
    assert_eq!(validate_delegation_graph(&valid), Ok(()));

    let mut too_deep = valid.clone();
    too_deep.nodes[2].depth = ValueWithSource::new(MAX_DELEGATION_DEPTH + 1, source.clone());
    assert_eq!(
        validate_delegation_graph(&too_deep),
        Err(GraphError::DepthExceeded)
    );

    let cyclic = DelegationGraph {
        nodes: vec![node("A", 0), node("B", 1)],
        edges: vec![edge("A", "B"), edge("B", "A")],
        unavailable_cards: Vec::new(),
    };
    assert_eq!(validate_delegation_graph(&cyclic), Err(GraphError::Cycle));

    let missing = DelegationGraph {
        nodes: vec![node("A", 0)],
        edges: vec![edge("A", "B")],
        unavailable_cards: Vec::new(),
    };
    assert_eq!(
        validate_delegation_graph(&missing),
        Err(GraphError::MissingNode)
    );

    let duplicate = DelegationGraph {
        nodes: vec![node("A", 0), node("B", 1)],
        edges: vec![edge("A", "B"), edge("A", "B")],
        unavailable_cards: Vec::new(),
    };
    assert_eq!(
        validate_delegation_graph(&duplicate),
        Err(GraphError::DuplicateEdge)
    );
}

#[test]
fn mcp_response_requires_verified_node_id_signature() {
    let node = ValueWithSource::new(
        "node-1".to_owned(),
        provenance(SourceKind::DhtKey, "a2a/card/{agent_id}"),
    );
    let value = ValueWithSource::new(
        "balance".to_owned(),
        provenance(SourceKind::Txid, "get_balance"),
    );
    let response = McpResponse {
        tool: ValueWithSource::new(
            McpTool::GetBalance.as_str().to_owned(),
            provenance(SourceKind::Txid, "get_balance"),
        ),
        node_id: node.clone(),
        signature: McpSignature {
            node_id: node.clone(),
            verified: true,
        },
        values: vec![value.clone()],
        unavailable_fields: Vec::new(),
    };
    assert!(verify_mcp_response(&response));

    let unsigned = McpResponse {
        signature: McpSignature {
            node_id: node.clone(),
            verified: false,
        },
        ..response.clone()
    };
    assert!(!verify_mcp_response(&unsigned));

    let mismatched = McpResponse {
        signature: McpSignature {
            node_id: ValueWithSource::new(
                "node-2".to_owned(),
                provenance(SourceKind::DhtKey, "a2a/card/{agent_id}"),
            ),
            verified: true,
        },
        ..response
    };
    assert!(!verify_mcp_response(&mismatched));
}

#[test]
fn workspace_root_points_to_repository() {
    assert!(workspace_root().join("analytics/BACKLOG.md").is_file());
}

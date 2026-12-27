//! Dev-mock реализация数据源:和结构上 корректные данные с явной пометкой `mock://`
//! на КАЖДОМ значении (AI-8, V-UI-02). Ни одного вымышленного числового значения:
//! строковые значения сами несут префикс `mock://`, а числовые поля (depth, committee_n)
//! помечены `mock://`-источником и не выдаются за сетевые метрики.
//!
//! Модуль компилируется ТОЛЬКО при `#[cfg(feature = "dev-mock")]`; prod-сборка
//! не линкует этот код (CI-гейт «no mock in prod build»).

use ph_ui_agent_console::{
    AcpEvent, AcpEventKind, AcpPhase, AcpSession, DelegationEdge, DelegationGraph, DelegationNode,
    DelegationStatus, EscrowEvent, EscrowEventKind, EscrowTimeline, McpResponse, McpSignature,
};
use ph_ui_explorer::{
    AgentDetail, Anchor, ChainRecord, DhtPeer, DhtTopology, SourceChain, TxDetail, WitnessRound,
};
use ph_ui_states::{DataState, Provenance, SourceKind, UnavailableSource, ValueWithSource};

use crate::network_health::{
    AnchorLag, FirstAttemptThreshold, NetworkStatus, SlotConcentration16, VrfHistograms,
};
use crate::wallet::{AgentKeys, Balances, WitnessFeeReport};
use crate::{unavailable_source, DataSource, DataSourceId, MOCK_REFERENCE_PREFIX};

/// Источник mock-значения: ссылка всегда начинается с `mock://`.
pub fn mock_provenance(id: DataSourceId, kind: SourceKind, field: &str, query: &str) -> Provenance {
    let reference = if query.trim().is_empty() {
        format!("{MOCK_REFERENCE_PREFIX}{id}/{}/{}", kind.as_str(), field)
    } else {
        format!(
            "{MOCK_REFERENCE_PREFIX}{id}/{}/{}#{query}",
            kind.as_str(),
            field
        )
    };
    Provenance::new(kind, reference, false)
        .unwrap_or_else(|errors| panic!("mock_provenance {id}: {}", errors.join("; ")))
}

/// Значение с обязательным mock-источником.
pub fn mock_value<T>(
    value: T,
    id: DataSourceId,
    kind: SourceKind,
    field: &str,
    query: &str,
) -> ValueWithSource<T> {
    ValueWithSource::new(value, mock_provenance(id, kind, field, query))
}

/// Строковое mock-значение: сам текст помечен `mock://`, без фиктивных чисел.
pub fn mock_text(
    id: DataSourceId,
    kind: SourceKind,
    field: &str,
    query: &str,
) -> ValueWithSource<String> {
    mock_value(
        format!("{MOCK_REFERENCE_PREFIX}{id}/{field}"),
        id,
        kind,
        field,
        query,
    )
}

fn ready<T>(id: DataSourceId, kind: SourceKind, value: T, query: &str) -> DataState<T> {
    DataState::Ready(mock_value(value, id, kind, "payload", query))
}

fn unavailable_field(id: DataSourceId) -> UnavailableSource {
    unavailable_source(id)
}

/// Dev-mock реализация generic `DataSource<&str, String>`.
#[derive(Clone, Copy, Debug, Default)]
pub struct DevMockDataSource;

impl DevMockDataSource {
    pub fn new() -> Self {
        Self
    }
}

impl DataSource<&str, String> for DevMockDataSource {
    fn fetch(&self, source: DataSourceId, query: &str) -> DataState<String> {
        let kind = crate::block_spec(source)
            .map(|spec| spec.primary_kind())
            .unwrap_or(SourceKind::DhtKey);
        ready(
            source,
            kind,
            format!("{MOCK_REFERENCE_PREFIX}{source}/payload"),
            query,
        )
    }
}

// ── Explorer ──────────────────────────────────────────────────────────────────

pub fn dht_map(prefix16: &str) -> DataState<DhtTopology> {
    let id = DataSourceId::new("explorer.dht-map");
    ready(
        id,
        SourceKind::DhtKey,
        DhtTopology {
            peers: vec![DhtPeer {
                node_id: mock_text(id, SourceKind::DhtKey, "peer.node_id", prefix16),
                prefix16: mock_text(id, SourceKind::DhtKey, "peer.prefix16", prefix16),
                zone: mock_text(id, SourceKind::DhtKey, "peer.zone", prefix16),
            }],
            unavailable_buckets: vec![unavailable_field(id)],
        },
        prefix16,
    )
}

pub fn source_chain(agent: &str) -> DataState<SourceChain> {
    let id = DataSourceId::new("explorer.source-chain-browser");
    ready(
        id,
        SourceKind::DhtKey,
        SourceChain {
            agent: mock_text(id, SourceKind::DhtKey, "chain.agent", agent),
            records: vec![ChainRecord {
                seq: mock_text(id, SourceKind::Txid, "record.seq", agent),
                txid: mock_text(id, SourceKind::Txid, "record.txid", agent),
                signature_valid: mock_text(id, SourceKind::Txid, "record.signature", agent),
                fork: None,
            }],
            equivocation: None,
        },
        agent,
    )
}

pub fn witness_rounds(committee: &str) -> DataState<Vec<WitnessRound>> {
    let id = DataSourceId::new("explorer.witness-rounds");
    ready(
        id,
        SourceKind::Round,
        vec![WitnessRound {
            round: mock_text(id, SourceKind::Round, "round", committee),
            beacon: mock_text(id, SourceKind::Round, "beacon", committee),
            shares: mock_text(id, SourceKind::Round, "shares", committee),
            threshold_status: mock_text(id, SourceKind::Round, "threshold_status", committee),
            committee_class: mock_text(id, SourceKind::Round, "committee_class", committee),
            bls_aggregate: mock_text(id, SourceKind::Round, "bls_aggregate", committee),
            txid: mock_text(id, SourceKind::Round, "txid", committee),
        }],
        committee,
    )
}

pub fn anchors(network: &str) -> DataState<Vec<Anchor>> {
    let id = DataSourceId::new("explorer.anchors");
    ready(
        id,
        SourceKind::AnchorId,
        vec![Anchor {
            network: mock_text(id, SourceKind::AnchorId, "anchor.network", network),
            round: mock_text(id, SourceKind::Round, "anchor.round", network),
            anchor_id: mock_text(id, SourceKind::AnchorId, "anchor.id", network),
            lag: mock_text(id, SourceKind::AnchorId, "anchor.lag", network),
            merkle_path: mock_text(id, SourceKind::AnchorId, "anchor.merkle", network),
        }],
        network,
    )
}

pub fn tx_detail(txid: &str) -> DataState<TxDetail> {
    let id = DataSourceId::new("explorer.tx-agent-detail");
    ready(
        id,
        SourceKind::Txid,
        TxDetail {
            txid: mock_text(id, SourceKind::Txid, "tx.txid", txid),
            finality_local: mock_text(id, SourceKind::Txid, "tx.finality_local", txid),
            finality_probabilistic: mock_text(
                id,
                SourceKind::Txid,
                "tx.finality_probabilistic",
                txid,
            ),
            finality_deterministic: mock_text(
                id,
                SourceKind::Txid,
                "tx.finality_deterministic",
                txid,
            ),
            bls_aggregate: mock_text(id, SourceKind::Txid, "tx.bls_aggregate", txid),
            committee_class: mock_text(id, SourceKind::Txid, "tx.committee_class", txid),
            witness_committee: mock_text(id, SourceKind::Txid, "tx.witness_committee", txid),
            anchor_id: mock_text(id, SourceKind::Txid, "tx.anchor_id", txid),
        },
        txid,
    )
}

pub fn agent_detail(agent: &str) -> DataState<AgentDetail> {
    let id = DataSourceId::new("explorer.tx-agent-detail");
    ready(
        id,
        SourceKind::DhtKey,
        AgentDetail {
            agent: mock_text(id, SourceKind::DhtKey, "agent.id", agent),
            source_chain: SourceChain {
                agent: mock_text(id, SourceKind::DhtKey, "chain.agent", agent),
                records: Vec::new(),
                equivocation: None,
            },
            balances: vec![mock_text(id, SourceKind::DhtKey, "agent.balance", agent)],
            a2a_card: mock_text(id, SourceKind::DhtKey, "agent.a2a_card", agent),
        },
        agent,
    )
}

// ── Agent console ─────────────────────────────────────────────────────────────

pub fn acp_inspector(session_id: &str) -> DataState<AcpSession> {
    let id = DataSourceId::new("agent-console.acp-inspector");
    ready(
        id,
        SourceKind::Txid,
        AcpSession {
            session_id: mock_text(id, SourceKind::Txid, "acp.session", session_id),
            phase: mock_value(
                AcpPhase::Negotiated,
                id,
                SourceKind::Txid,
                "acp.phase",
                session_id,
            ),
            events: vec![AcpEvent {
                kind: AcpEventKind::Negotiate,
                from: None,
                to: Some(AcpPhase::Negotiated),
                txid: mock_provenance(id, SourceKind::Txid, "acp.event.txid", session_id),
                round: None,
                reject: None,
            }],
            unavailable_fields: vec![unavailable_field(id)],
        },
        session_id,
    )
}

pub fn delegation_graph(agent: &str) -> DataState<DelegationGraph> {
    let id = DataSourceId::new("agent-console.delegation-graph");
    let from_id = format!("{MOCK_REFERENCE_PREFIX}{id}/agent/0");
    let to_id = format!("{MOCK_REFERENCE_PREFIX}{id}/agent/1");
    ready(
        id,
        SourceKind::DhtKey,
        DelegationGraph {
            nodes: vec![
                DelegationNode {
                    agent_id: mock_value(
                        from_id.clone(),
                        id,
                        SourceKind::DhtKey,
                        "graph.node.0",
                        agent,
                    ),
                    capabilities: vec![mock_text(
                        id,
                        SourceKind::DhtKey,
                        "graph.capability.0",
                        agent,
                    )],
                    depth: mock_value(0u8, id, SourceKind::DhtKey, "graph.depth.0", agent),
                },
                DelegationNode {
                    agent_id: mock_value(
                        to_id.clone(),
                        id,
                        SourceKind::DhtKey,
                        "graph.node.1",
                        agent,
                    ),
                    capabilities: vec![mock_text(
                        id,
                        SourceKind::DhtKey,
                        "graph.capability.1",
                        agent,
                    )],
                    depth: mock_value(1u8, id, SourceKind::DhtKey, "graph.depth.1", agent),
                },
            ],
            edges: vec![DelegationEdge {
                from: mock_value(from_id, id, SourceKind::DhtKey, "graph.edge.from", agent),
                to: mock_value(to_id, id, SourceKind::DhtKey, "graph.edge.to", agent),
                capability: mock_text(id, SourceKind::DhtKey, "graph.edge.capability", agent),
                status: mock_value(
                    DelegationStatus::Pending,
                    id,
                    SourceKind::Txid,
                    "graph.edge.status",
                    agent,
                ),
                escrow_txid: mock_text(id, SourceKind::Txid, "graph.edge.escrow", agent),
                settle_txid: None,
            }],
            unavailable_cards: vec![unavailable_field(id)],
        },
        agent,
    )
}

pub fn escrow_timeline(escrow_txid: &str) -> DataState<EscrowTimeline> {
    let id = DataSourceId::new("agent-console.escrow-timeline");
    ready(
        id,
        SourceKind::Txid,
        EscrowTimeline {
            escrow_txid: mock_text(id, SourceKind::Txid, "escrow.txid", escrow_txid),
            events: vec![EscrowEvent {
                kind: EscrowEventKind::Created,
                agent: mock_text(id, SourceKind::Txid, "escrow.agent", escrow_txid),
                committee_n: mock_value(64u8, id, SourceKind::Txid, "escrow.n", escrow_txid),
                txid: mock_provenance(id, SourceKind::Txid, "escrow.event.txid", escrow_txid),
                round: None,
                witness_round: None,
            }],
            unavailable_hops: vec![unavailable_field(id)],
        },
        escrow_txid,
    )
}

pub fn mcp_playground(tool: &str, args: &str) -> DataState<McpResponse> {
    let id = DataSourceId::new("agent-console.mcp-playground");
    let query = format!("{tool}:{args}");
    ready(
        id,
        SourceKind::Txid,
        McpResponse {
            tool: mock_text(id, SourceKind::DhtKey, "mcp.tool", &query),
            node_id: mock_text(id, SourceKind::DhtKey, "mcp.node_id", &query),
            // Mock не может подтвердить подпись node_id (AI-2): verified=false.
            signature: McpSignature {
                node_id: mock_text(id, SourceKind::DhtKey, "mcp.signature.node_id", &query),
                verified: false,
            },
            values: vec![mock_text(id, SourceKind::Txid, "mcp.result", &query)],
            unavailable_fields: vec![unavailable_field(id)],
        },
        &query,
    )
}

// ── Wallet ────────────────────────────────────────────────────────────────────

pub fn balances(agent: &str) -> DataState<Balances> {
    let id = DataSourceId::new("wallet.balances");
    ready(
        id,
        SourceKind::Txid,
        Balances {
            agent: mock_text(id, SourceKind::Txid, "wallet.agent", agent),
            entries: vec![mock_text(id, SourceKind::Txid, "wallet.balance", agent)],
            unavailable_entries: vec![unavailable_field(id)],
        },
        agent,
    )
}

pub fn witness_fee_report(period: &str) -> DataState<WitnessFeeReport> {
    let id = DataSourceId::new("wallet.witness-fee-report");
    ready(
        id,
        SourceKind::Txid,
        WitnessFeeReport {
            period: mock_text(id, SourceKind::Round, "wallet.fee.period", period),
            entries: vec![mock_text(id, SourceKind::Txid, "wallet.fee.split", period)],
            unavailable_entries: vec![unavailable_field(id)],
        },
        period,
    )
}

pub fn agent_keys(agent: &str) -> DataState<AgentKeys> {
    let id = DataSourceId::new("wallet.agent-keys");
    ready(
        id,
        SourceKind::DhtKey,
        AgentKeys {
            agent: mock_text(id, SourceKind::DhtKey, "wallet.keys.agent", agent),
            keys: vec![mock_text(id, SourceKind::DhtKey, "wallet.keys.card", agent)],
            unavailable_keys: vec![unavailable_field(id)],
        },
        agent,
    )
}

// ── Network health ────────────────────────────────────────────────────────────

pub fn vrf_histograms(epoch: &str) -> DataState<VrfHistograms> {
    let id = DataSourceId::new("network-health.vrf-histograms");
    ready(
        id,
        SourceKind::PrometheusMetric,
        VrfHistograms {
            epoch: mock_text(id, SourceKind::PrometheusMetric, "health.vrf.epoch", epoch),
            bins: vec![mock_text(
                id,
                SourceKind::PrometheusMetric,
                "health.vrf.bin",
                epoch,
            )],
            unavailable_bins: vec![unavailable_field(id)],
        },
        epoch,
    )
}

pub fn first_attempt_threshold(epoch: &str) -> DataState<FirstAttemptThreshold> {
    let id = DataSourceId::new("network-health.first-attempt-threshold");
    ready(
        id,
        SourceKind::PrometheusMetric,
        FirstAttemptThreshold {
            epoch: mock_text(
                id,
                SourceKind::PrometheusMetric,
                "health.threshold.epoch",
                epoch,
            ),
            ratio: mock_text(
                id,
                SourceKind::PrometheusMetric,
                "health.threshold.ratio",
                epoch,
            ),
            unavailable_epochs: vec![unavailable_field(id)],
        },
        epoch,
    )
}

pub fn anchor_lag(network: &str) -> DataState<AnchorLag> {
    let id = DataSourceId::new("network-health.anchor-lag");
    ready(
        id,
        SourceKind::PrometheusMetric,
        AnchorLag {
            network: mock_text(
                id,
                SourceKind::PrometheusMetric,
                "health.lag.network",
                network,
            ),
            lag: mock_text(
                id,
                SourceKind::PrometheusMetric,
                "health.lag.value",
                network,
            ),
            unavailable_networks: vec![unavailable_field(id)],
        },
        network,
    )
}

pub fn slot_concentration_16(prefix16: &str) -> DataState<SlotConcentration16> {
    let id = DataSourceId::new("network-health.slot-concentration-16");
    ready(
        id,
        SourceKind::PrometheusMetric,
        SlotConcentration16 {
            rows: vec![mock_text(
                id,
                SourceKind::PrometheusMetric,
                "health.slot16.row",
                prefix16,
            )],
            unavailable_prefixes: vec![unavailable_field(id)],
        },
        prefix16,
    )
}

pub fn network_status() -> DataState<NetworkStatus> {
    let id = crate::HEADER_STATUS_ID;
    ready(
        id,
        SourceKind::Round,
        NetworkStatus {
            tip_height: mock_text(id, SourceKind::Round, "header.tip_height", ""),
            last_anchor_round: mock_text(id, SourceKind::AnchorId, "header.anchor_round", ""),
            unavailable_fields: vec![crate::header_unavailable_source()],
        },
        "",
    )
}

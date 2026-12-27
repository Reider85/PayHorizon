//! Реализации контрактов экранов на фасаде [`PayHorizonAdapter`].
//!
//! Prod-режим без транспорта: каждый блок → `DataState::Unavailable` с источником.
//! Dev-режим (только при feature `dev-mock`): структурно корректные mock-модели
//! с `mock://` на каждом значении. Ни один метод не возвращает «просто значение».

use ph_ui_agent_console::{
    AcpSession, AgentConsoleAdapter, AgentConsoleEvent, AgentConsoleEventKind, DelegationGraph,
    EscrowTimeline, McpResponse,
};
use ph_ui_explorer::{
    AgentDetail, Anchor, DhtTopology, ExplorerAdapter, ExplorerEvent, ExplorerEventKind,
    SourceChain, TxDetail, WitnessRound,
};
use ph_ui_states::{DataState, UiError};

use crate::network_health::{
    AnchorLag, FirstAttemptThreshold, NetworkHealthAdapter, NetworkStatus, SlotConcentration16,
    VrfHistograms,
};
use crate::wallet::{AgentKeys, Balances, WalletAdapter, WitnessFeeReport};
use crate::{DataSourceId, PayHorizonAdapter};

/// В prod-ветке имя сборщика не раскрывается вовсе: mock-модуль не компилируется.
macro_rules! resolve {
    ($adapter:expr, $id:expr, $builder:path $(, $arg:expr)*) => {{
        #[cfg(feature = "dev-mock")]
        if $adapter.mode() == crate::AdapterMode::DevMock {
            $builder($($arg),*)
        } else {
            crate::unavailable_state($id)
        }
        #[cfg(not(feature = "dev-mock"))]
        {
            let _ = ($adapter, $id $(, $arg)*);
            crate::unavailable_state($id)
        }
    }};
}

impl ExplorerAdapter for PayHorizonAdapter {
    fn dht_map(&self, prefix16: &str) -> DataState<DhtTopology> {
        resolve!(
            self,
            DataSourceId::new("explorer.dht-map"),
            crate::dev_mock::dht_map,
            prefix16
        )
    }

    fn source_chain(&self, agent: &str) -> DataState<SourceChain> {
        resolve!(
            self,
            DataSourceId::new("explorer.source-chain-browser"),
            crate::dev_mock::source_chain,
            agent
        )
    }

    fn witness_rounds(&self, committee: &str) -> DataState<Vec<WitnessRound>> {
        resolve!(
            self,
            DataSourceId::new("explorer.witness-rounds"),
            crate::dev_mock::witness_rounds,
            committee
        )
    }

    fn anchors(&self, network: &str) -> DataState<Vec<Anchor>> {
        resolve!(
            self,
            DataSourceId::new("explorer.anchors"),
            crate::dev_mock::anchors,
            network
        )
    }

    fn tx_detail(&self, txid: &str) -> DataState<TxDetail> {
        resolve!(
            self,
            DataSourceId::new("explorer.tx-agent-detail"),
            crate::dev_mock::tx_detail,
            txid
        )
    }

    fn agent_detail(&self, agent: &str) -> DataState<AgentDetail> {
        resolve!(
            self,
            DataSourceId::new("explorer.tx-agent-detail"),
            crate::dev_mock::agent_detail,
            agent
        )
    }

    fn subscribe(
        &self,
        events: &[ExplorerEventKind],
        on_event: Box<dyn Fn(ExplorerEvent)>,
    ) -> Result<ph_ui_explorer::Subscription, UiError> {
        let kinds = crate::explorer_event_kinds(events);
        let close = self.subscribe(
            &kinds,
            Box::new(move |event| {
                on_event(crate::explorer_event(&event));
            }),
        )?;
        Ok(ph_ui_explorer::Subscription::new(close))
    }
}

impl AgentConsoleAdapter for PayHorizonAdapter {
    fn acp_inspector(&self, session_id: &str) -> DataState<AcpSession> {
        resolve!(
            self,
            DataSourceId::new("agent-console.acp-inspector"),
            crate::dev_mock::acp_inspector,
            session_id
        )
    }

    fn delegation_graph(&self, agent: &str) -> DataState<DelegationGraph> {
        resolve!(
            self,
            DataSourceId::new("agent-console.delegation-graph"),
            crate::dev_mock::delegation_graph,
            agent
        )
    }

    fn escrow_timeline(&self, escrow_txid: &str) -> DataState<EscrowTimeline> {
        resolve!(
            self,
            DataSourceId::new("agent-console.escrow-timeline"),
            crate::dev_mock::escrow_timeline,
            escrow_txid
        )
    }

    fn mcp_playground(&self, tool: &str, args: &str) -> DataState<McpResponse> {
        resolve!(
            self,
            DataSourceId::new("agent-console.mcp-playground"),
            crate::dev_mock::mcp_playground,
            tool,
            args
        )
    }

    fn subscribe(
        &self,
        events: &[AgentConsoleEventKind],
        on_event: Box<dyn Fn(AgentConsoleEvent)>,
    ) -> Result<ph_ui_agent_console::Subscription, UiError> {
        let kinds = crate::agent_console_event_kinds(events);
        let close = self.subscribe(
            &kinds,
            Box::new(move |event| {
                on_event(crate::agent_console_event(&event));
            }),
        )?;
        Ok(ph_ui_agent_console::Subscription::new(close))
    }
}

impl WalletAdapter for PayHorizonAdapter {
    fn balances(&self, agent: &str) -> DataState<Balances> {
        resolve!(
            self,
            DataSourceId::new("wallet.balances"),
            crate::dev_mock::balances,
            agent
        )
    }

    fn witness_fee_report(&self, period: &str) -> DataState<WitnessFeeReport> {
        resolve!(
            self,
            DataSourceId::new("wallet.witness-fee-report"),
            crate::dev_mock::witness_fee_report,
            period
        )
    }

    fn agent_keys(&self, agent: &str) -> DataState<AgentKeys> {
        resolve!(
            self,
            DataSourceId::new("wallet.agent-keys"),
            crate::dev_mock::agent_keys,
            agent
        )
    }
}

impl NetworkHealthAdapter for PayHorizonAdapter {
    fn vrf_histograms(&self, epoch: &str) -> DataState<VrfHistograms> {
        resolve!(
            self,
            DataSourceId::new("network-health.vrf-histograms"),
            crate::dev_mock::vrf_histograms,
            epoch
        )
    }

    fn first_attempt_threshold(&self, epoch: &str) -> DataState<FirstAttemptThreshold> {
        resolve!(
            self,
            DataSourceId::new("network-health.first-attempt-threshold"),
            crate::dev_mock::first_attempt_threshold,
            epoch
        )
    }

    fn anchor_lag(&self, network: &str) -> DataState<AnchorLag> {
        resolve!(
            self,
            DataSourceId::new("network-health.anchor-lag"),
            crate::dev_mock::anchor_lag,
            network
        )
    }

    fn slot_concentration_16(&self, prefix16: &str) -> DataState<SlotConcentration16> {
        resolve!(
            self,
            DataSourceId::new("network-health.slot-concentration-16"),
            crate::dev_mock::slot_concentration_16,
            prefix16
        )
    }

    fn network_status(&self) -> DataState<NetworkStatus> {
        #[cfg(feature = "dev-mock")]
        if self.mode() == crate::AdapterMode::DevMock {
            return crate::dev_mock::network_status();
        }
        crate::unavailable_header_status()
    }
}

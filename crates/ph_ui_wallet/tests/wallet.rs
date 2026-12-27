use std::path::Path;

use ph_i18n::Catalog;
use ph_ui_adapter::wallet::{AgentKeys, Balances, WalletAdapter, WitnessFeeReport};
use ph_ui_states::{
    render_block, DataState, Provenance, SourceKind, UiError, UnavailableSource, ValueWithSource,
    READY_STATE,
};
use ph_ui_wallet::fixtures::{disconnected_state, fixture_state, validate_model, wallet_blocks};
use ph_ui_wallet::generator::{artifacts, fixtures_manifest, screen_html, wallet_js};
use ph_ui_wallet::{
    prepare_signing, workspace_root, AgentKeystore, CommitteeClass, FeeSplit, FinalityLevel,
    KeystoreRef, OperatorKeystore, SigningAction, SubmitTxError, Subscription, TxHistoryEntry,
    UnwitnessedStatus, WalletEvent, WalletEventKind, WalletView, BLOCK_IDS, ERROR_MESSAGE_KEYS,
    FEE_SPLIT_BURN, FEE_SPLIT_MAINTENANCE, FEE_SPLIT_WITNESS, FINANCIAL_COMMITTEE_N,
    FINANCIAL_COMMITTEE_T, LOCALES, SCREEN_ID, STANDARD_COMMITTEE_N, STANDARD_COMMITTEE_T,
    STATE_IDS,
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

fn unavailable(ref_text: &str, kind: SourceKind, key: &'static str) -> UnavailableSource {
    UnavailableSource::new(ref_text, kind, None, key).expect("валидный источник")
}

/// Честный адаптер «источник не подключён»: только Unavailable, без данных.
struct DisconnectedAdapter;

impl WalletAdapter for DisconnectedAdapter {
    fn balances(&self, _agent: &str) -> DataState<Balances> {
        DataState::Unavailable {
            source: unavailable(
                "записи source chain агента",
                SourceKind::Txid,
                "wallet.balances.message.unavailable",
            ),
        }
    }

    fn witness_fee_report(&self, _period: &str) -> DataState<WitnessFeeReport> {
        DataState::Unavailable {
            source: unavailable(
                "txid операций с fee",
                SourceKind::Txid,
                "wallet.witness-fee-report.message.unavailable",
            ),
        }
    }

    fn agent_keys(&self, _agent: &str) -> DataState<AgentKeys> {
        DataState::Unavailable {
            source: unavailable(
                "a2a/card/{agent_id} после ротации (ADR-PH-0009)",
                SourceKind::DhtKey,
                "wallet.agent-keys.message.unavailable",
            ),
        }
    }
}

impl WalletView for DisconnectedAdapter {
    fn tx_history(
        &self,
        _agent: &str,
        _committee: CommitteeClass,
    ) -> DataState<Vec<TxHistoryEntry>> {
        DataState::Unavailable {
            source: unavailable(
                "записи source chain агента",
                SourceKind::Txid,
                "wallet.balances.message.unavailable",
            ),
        }
    }

    fn estimate_fee(&self, _committee: CommitteeClass) -> DataState<ValueWithSource<String>> {
        DataState::Unavailable {
            source: unavailable(
                "txid операций с fee",
                SourceKind::Txid,
                "wallet.witness-fee-report.message.unavailable",
            ),
        }
    }

    fn submit_tx(&self, _request: ph_ui_wallet::SigningRequest) -> Result<(), SubmitTxError> {
        Err(
            SubmitTxError::new("TRANSPORT", "wallet.agent-keys.message.error")
                .expect("валидная ошибка"),
        )
    }

    fn subscribe(
        &self,
        _events: &[WalletEventKind],
        _on_event: Box<dyn Fn(WalletEvent)>,
    ) -> Result<Subscription, UiError> {
        Err(
            UiError::new("TRANSPORT", None, true, "wallet.balances.message.error")
                .expect("валидная ошибка"),
        )
    }
}

#[test]
fn model_covers_all_wallet_blocks_states_and_locales() {
    let catalog = catalog();
    assert_eq!(wallet_blocks().len(), BLOCK_IDS.len());
    assert!(
        validate_model(&catalog).is_ok(),
        "{:?}",
        validate_model(&catalog)
    );
}

#[test]
fn fixtures_have_no_fake_values_and_unavailable_has_no_value_field() {
    let catalog = catalog();
    for block in wallet_blocks() {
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
fn screen_contains_all_blocks_templates_i18n_catalog_and_keystore_guards() {
    let html = screen_html(&catalog()).expect("экран генерируется");
    for block in BLOCK_IDS {
        assert!(html.contains(&format!("data-block-slot=\"{block}\"")));
        for locale in LOCALES {
            for state in STATE_IDS {
                assert!(html.contains(&format!("id=\"ph-tpl-{locale}-{block}-{state}\"")));
            }
        }
    }
    assert!(html.contains("window.PH_WALLET_CATALOG"));
    assert!(html.contains("window.PH_WALLET_FIXTURES"));
    assert!(html.contains("wallet.js"));
    assert!(html.contains("ph-skip-link"));
    assert!(html.contains("data-route-link=\"wallet\""));

    let js = wallet_js();
    assert!(js.contains("OperatorKeystore"));
    assert!(js.contains("AgentKeystore"));
    assert!(js.contains("data-private-key-exposed"));
    assert!(js.contains("estimate_fee"));
    assert!(js.contains("submit_tx"));
    assert!(js.contains("50/30/20"));
    assert!(js.contains("unwitnessed"));
}

#[test]
fn generated_artifacts_match_repository_and_manifest_has_126_fixtures() {
    assert!(ph_ui_wallet::generate(root(), true).is_ok());
    let expected = artifacts(&catalog()).expect("артефакты генерируются");
    assert_eq!(expected.len(), 6);
    let manifest = fixtures_manifest();
    assert!(
        !manifest.contains("\"\""),
        "манифест содержит пустую строку/двойные кавычки"
    );
    assert!(manifest.contains("\"notice\": \"Generated by ph_ui_wallet"));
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
    assert_eq!(adapter.balances("agent").state_id(), "unavailable");
    assert_eq!(
        adapter.witness_fee_report("epoch").state_id(),
        "unavailable"
    );
    assert_eq!(adapter.agent_keys("agent").state_id(), "unavailable");
    assert_eq!(
        adapter
            .tx_history("agent", CommitteeClass::Standard16)
            .state_id(),
        "unavailable"
    );
    assert_eq!(
        adapter.estimate_fee(CommitteeClass::Financial64).state_id(),
        "unavailable"
    );
    assert!(adapter
        .submit_tx(ph_ui_wallet::SigningRequest {
            scope: "AgentKeystore",
            action: SigningAction::RotateAgentKey,
            confirmed: true,
            fee_estimate: None,
        })
        .is_err());
    assert!(adapter
        .subscribe(&[WalletEventKind::Finalized], Box::new(|_| {}))
        .is_err());
}

#[test]
fn committee_classes_finality_and_fee_split_follow_architect_and_adr() {
    assert_eq!(STANDARD_COMMITTEE_N, 16);
    assert_eq!(STANDARD_COMMITTEE_T, 11);
    assert_eq!(FINANCIAL_COMMITTEE_N, 64);
    assert_eq!(FINANCIAL_COMMITTEE_T, 43);
    for class in CommitteeClass::ALL {
        assert!(class.is_threshold_valid());
    }
    assert!(FinalityLevel::Local < FinalityLevel::Probabilistic);
    assert!(FinalityLevel::Probabilistic < FinalityLevel::Deterministic);
    assert_eq!(FEE_SPLIT_WITNESS, 50);
    assert_eq!(FEE_SPLIT_MAINTENANCE, 30);
    assert_eq!(FEE_SPLIT_BURN, 20);
    assert!(FeeSplit::DESIGN.is_valid());
    assert!(!FeeSplit {
        witness: 50,
        maintenance: 30,
        burn: 30
    }
    .is_valid());
    assert_eq!(UnwitnessedStatus::FeeReturned.as_str(), "fee_returned");
}

#[test]
fn keystore_split_is_compile_time_and_signing_requires_confirmation_and_fee_estimate() {
    let source = provenance(SourceKind::DhtKey, "a2a/card/{agent_id}");
    let operator = KeystoreRef::<OperatorKeystore>::new(ValueWithSource::new(
        "OperatorKeystore".to_owned(),
        source.clone(),
    ));
    let agent = KeystoreRef::<AgentKeystore>::new(ValueWithSource::new(
        "AgentKeystore".to_owned(),
        source.clone(),
    ));
    assert_eq!(operator.scope(), "OperatorKeystore");
    assert_eq!(agent.scope(), "AgentKeystore");

    let estimate = ValueWithSource::new("estimate_fee".to_owned(), source);
    assert!(prepare_signing(&agent, SigningAction::RotateAgentKey, false, None).is_err());
    let rotate = prepare_signing(&agent, SigningAction::RotateAgentKey, true, None)
        .expect("ротация не требует submit_tx fee");
    assert_eq!(rotate.scope, "AgentKeystore");
    assert!(prepare_signing(&agent, SigningAction::SubmitTx, true, None).is_err());
    let submit = prepare_signing(
        &agent,
        SigningAction::SubmitTx,
        true,
        Some(estimate.clone()),
    )
    .expect("подтверждение + estimate_fee");
    assert_eq!(submit.fee_estimate, Some(estimate));
}

#[test]
fn submit_tx_errors_are_typed_and_localized_without_internal_details() {
    let catalog = catalog();
    for key in ERROR_MESSAGE_KEYS {
        let error = SubmitTxError::new("TIMEOUT", key).expect("валидная ошибка");
        assert!(error.retryable);
        for locale in LOCALES {
            let localized = error.localized(&catalog, locale);
            assert!(
                localized
                    == catalog
                        .files
                        .iter()
                        .filter(|file| file.locale == locale)
                        .find_map(|file| file.entries.get(key))
                        .cloned()
                        .unwrap_or_default()
            );
            assert!(!localized.contains("panic"));
            assert!(!localized.contains("0x"));
        }
    }
    assert!(SubmitTxError::new("UNKNOWN", ERROR_MESSAGE_KEYS[0]).is_err());
    assert!(SubmitTxError::new("VALIDATION", "screen.block.element.state").is_err());
}

#[test]
fn workspace_root_points_to_repository() {
    assert!(workspace_root().join("analytics/BACKLOG.md").is_file());
}

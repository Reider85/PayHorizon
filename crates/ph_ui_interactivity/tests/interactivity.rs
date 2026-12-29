use std::path::Path;

use ph_i18n::Catalog;
use ph_ui_adapter::{
    AdapterEvent, DataSource, DataSourceId, EventKind, RealDataSource, SubscriptionManager,
    TransportError,
};
use ph_ui_interactivity::focus::{FocusManager, Overlay};
use ph_ui_interactivity::generator::{artifacts, fixtures_manifest, spec_markdown};
use ph_ui_interactivity::hotkeys::{resolve_hotkey, validate as validate_hotkeys, HotkeyAction};
use ph_ui_interactivity::i18n;
use ph_ui_interactivity::live::{last_update_unavailable, LiveUpdateLayer};
use ph_ui_interactivity::palette::{
    all_entries, filter_entries, search_via_source, validate as validate_palette, Palette,
    PaletteAction, SearchKind,
};
use ph_ui_interactivity::{
    generate, DOC_VERSION, FOCUS_RING_TOKEN, HELP_SHORTCUT, INTERACTIVITY_DIR,
    INTERACTIVITY_HTML_PATH, INTERACTIVITY_STATES_HTML_PATH, LIVE_JS_PATH, LOCALES,
    MAX_DEFERRED_PATCHES, MAX_PATCHES_PER_FLUSH, PALETTE_CSS_PATH, PALETTE_EVENTS, PALETTE_JS_PATH,
    PALETTE_SHORTCUT, SPEC_PATH, STATE_IDS, THEMES, WORK_ITEM,
};
use ph_ui_states::{DataState, Provenance, SourceKind, ValueWithSource};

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
    Provenance::new(kind, reference.to_owned(), false).expect("валидный источник")
}

#[test]
fn i18n_parity_and_unavailable_honesty() {
    i18n::validate().expect("паритет en/ru/zh и маркеры unavailable");
    for locale in LOCALES {
        assert_eq!(
            i18n::catalog_for(locale).len(),
            ph_i18n::UI_LEGACY_KEYS.len()
        );
        for key in i18n::UNAVAILABLE_KEYS {
            let value = i18n::text(locale, key).expect("ключ есть во всех локалях");
            let marker = ph_i18n::UNAVAILABLE_MARKERS
                .iter()
                .find(|(code, _)| *code == locale)
                .map(|(_, marker)| *marker)
                .unwrap();
            assert!(value.to_lowercase().contains(marker));
            assert!(!value.chars().any(|ch| ch.is_ascii_digit()));
        }
    }
}

#[test]
fn hotkeys_cover_all_screens_and_are_unique() {
    assert!(validate_hotkeys().is_ok(), "{:?}", validate_hotkeys());
    assert_eq!(
        resolve_hotkey(PALETTE_SHORTCUT),
        Some(HotkeyAction::OpenPalette)
    );
    assert_eq!(
        resolve_hotkey(HELP_SHORTCUT),
        Some(HotkeyAction::ToggleHelp)
    );
    assert_eq!(resolve_hotkey("Escape"), Some(HotkeyAction::CloseOverlay));
    for index in 0..ph_ui_screens::SCREENS.len() {
        assert_eq!(
            resolve_hotkey(&format!("Alt+{}", index + 1)),
            Some(HotkeyAction::FocusScreen(index))
        );
    }
}

#[test]
fn palette_covers_4_screens_12_commands_3_searches_4_actions() {
    assert!(validate_palette().is_ok(), "{:?}", validate_palette());
    let entries = all_entries();
    assert_eq!(entries.len(), 23);
    assert_eq!(
        entries
            .iter()
            .filter(|entry| matches!(entry.action, PaletteAction::Command(_)))
            .count(),
        12
    );
    assert_eq!(
        entries
            .iter()
            .filter(|entry| matches!(entry.action, PaletteAction::Navigate(_)))
            .count(),
        4
    );
    assert_eq!(
        entries
            .iter()
            .filter(|entry| matches!(entry.action, PaletteAction::Search(_)))
            .count(),
        3
    );
    for locale in LOCALES {
        assert_eq!(filter_entries(&entries, "", locale).len(), 23);
        assert!(!filter_entries(&entries, "tx:", locale).is_empty());
        assert!(filter_entries(&entries, "несуществующая-команда", locale).is_empty());
    }
}

#[test]
fn palette_execution_and_repeat_last_command() {
    let mut palette = Palette::new();
    assert_eq!(palette.repeat_last(), None);
    let entry = all_entries()
        .into_iter()
        .find(|item| item.action == PaletteAction::Navigate("wallet"))
        .expect("экран wallet есть в палитре");
    assert_eq!(
        palette.execute(entry.action),
        PaletteAction::Navigate("wallet")
    );
    assert_eq!(
        palette.repeat_last(),
        Some(PaletteAction::Navigate("wallet"))
    );
    palette.execute(PaletteAction::RepeatLast);
    assert_eq!(
        palette.repeat_last(),
        Some(PaletteAction::Navigate("wallet"))
    );
    palette.execute(PaletteAction::Close);
    assert_eq!(
        palette.repeat_last(),
        Some(PaletteAction::Navigate("wallet"))
    );
}

/// Адаптер с валидной provenance и с невалидной (без источника).
struct FixedSource {
    valid: bool,
}

impl DataSource<&str, String> for FixedSource {
    fn fetch(&self, source: DataSourceId, query: &str) -> DataState<String> {
        if !self.valid {
            // Источник не разрешён блоку — валидация обязана отклонить значение.
            return DataState::Ready(ValueWithSource::new(
                "брошенное значение".to_owned(),
                provenance(SourceKind::PrometheusMetric, "wrong-reference"),
            ));
        }
        let kind = ph_ui_adapter::block_spec(source)
            .expect("блок есть")
            .primary_kind();
        DataState::Ready(ValueWithSource::new(
            format!("<search result for {query}>"),
            provenance(kind, "test-reference"),
        ))
    }
}

#[test]
fn search_uses_adapter_and_rejects_missing_provenance() {
    let valid = FixedSource { valid: true };
    for kind in [SearchKind::Tx, SearchKind::Agent, SearchKind::Anchor] {
        let state = search_via_source(&valid, kind, "abc");
        assert_eq!(state.values().len(), 1);
        assert_eq!(state.values()[0].source().reference(), "test-reference");
    }
    let invalid = FixedSource { valid: false };
    let state = search_via_source(&invalid, SearchKind::Tx, "abc");
    assert!(
        matches!(state, DataState::Unavailable { .. }),
        "невалидная provenance обязана давать Unavailable"
    );

    let prod = RealDataSource::new(None);
    let state = search_via_source(&prod, SearchKind::Anchor, "abc");
    assert!(matches!(state, DataState::Unavailable { .. }));
    let error_transport = RealDataSource::new(Some(std::sync::Arc::new(TestTransport)));
    let state = search_via_source(&error_transport, SearchKind::Tx, "abc");
    assert!(matches!(state, DataState::Error { .. }));
}

struct TestTransport;

impl ph_ui_adapter::Transport for TestTransport {
    fn fetch(&self, _source: DataSourceId, _query: &str) -> Result<String, TransportError> {
        Err(TransportError::new("TRANSPORT", "test"))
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
fn focus_manager_traps_and_restores_focus() {
    let mut manager = FocusManager::new();
    let open = manager.open(Overlay::Palette, "ph-palette-trigger");
    assert_eq!(open.target_id, "ph-palette-trigger");
    assert_eq!(open.initial_focus, "ph-palette-input");
    assert_eq!(manager.active_overlay(), Some(Overlay::Palette));
    assert_eq!(manager.trap_index(0, 3, true), 2);
    assert_eq!(manager.trap_index(2, 3, false), 0);
    let restore = manager.close_top().expect("оверлей закрывается");
    assert_eq!(restore.target_id, "ph-palette-trigger");
    assert_eq!(manager.active_overlay(), None);
    assert_eq!(FocusManager::focus_ring_token(), FOCUS_RING_TOKEN);
    assert!(FocusManager::validate().is_ok());
    for screen in ph_ui_screens::SCREENS {
        let link = FocusManager::skip_link_for(screen.id).expect("skip-link на каждый экран");
        assert!(link.starts_with("#") && link.ends_with("-main"));
    }
}

#[test]
fn live_backoff_is_deterministic_and_bounded() {
    let mut subscription = SubscriptionManager::from_screens();
    assert_eq!(
        LiveUpdateLayer::new(subscription.clone()).backoff_delay_ms(),
        500
    );
    let expected = [1000, 2000, 4000, 8000, 16000, 30000];
    for delay in expected {
        subscription.disconnect();
        let layer = LiveUpdateLayer::new(subscription.clone());
        assert_eq!(layer.backoff_delay_ms(), delay);
        assert_eq!(
            layer.subscribed_blocks().len(),
            SubscriptionManager::from_screens()
                .subscribed_blocks()
                .len()
        );
    }
}

#[test]
fn live_events_route_incrementally_and_disconnect_marks_offline() {
    let mut layer = LiveUpdateLayer::from_screens();
    let source = provenance(SourceKind::Txid, "tx-proof");
    let event = AdapterEvent::new(EventKind::Finalized, source);
    let patches = layer.deliver(&event);
    assert!(!patches.is_empty());
    assert!(patches.iter().all(|patch| patch.action == "refresh"));
    let stamp = layer.last_update().expect("штамп с provenance");
    assert_eq!(stamp.source().reference(), "tx-proof");
    assert!(stamp.value().contains("txid"));

    let offline = layer.deliver(&AdapterEvent::new(
        EventKind::Offline,
        provenance(SourceKind::Round, "network.connection"),
    ));
    assert_eq!(offline.len(), layer.subscribed_blocks().len());
    assert!(offline.iter().all(|patch| patch.action == "offline"));
    assert!(layer
        .subscribed_blocks()
        .iter()
        .all(|block| layer.is_offline(*block)));
    assert!(layer.last_update().is_none());

    let reload = layer.deliver(&AdapterEvent::new(
        EventKind::Reconnected,
        provenance(SourceKind::Round, "network.connection"),
    ));
    assert!(reload.iter().all(|patch| patch.action == "reload"));
    assert!(!layer.is_offline(layer.subscribed_blocks()[0]));
    assert!(matches!(
        last_update_unavailable(),
        DataState::Unavailable { .. }
    ));
}

#[test]
fn coalesce_and_flush_degrade_instead_of_blocking_ui() {
    let a = DataSourceId::new("explorer.source-chain-browser");
    let b = DataSourceId::new("explorer.witness-rounds");
    let patches = vec![
        ph_ui_interactivity::live::BlockPatch::new(a, "refresh"),
        ph_ui_interactivity::live::BlockPatch::new(a, "offline"),
        ph_ui_interactivity::live::BlockPatch::new(b, "refresh"),
    ];
    let coalesced = LiveUpdateLayer::coalesce(&patches);
    assert_eq!(coalesced.len(), 2);
    assert_eq!(coalesced[0].action, "offline");

    let many: Vec<_> = (0..MAX_PATCHES_PER_FLUSH + 3)
        .map(|index| {
            let id = ph_ui_adapter::all_block_ids()[index % ph_ui_adapter::all_block_ids().len()];
            ph_ui_interactivity::live::BlockPatch::new(id, "refresh")
        })
        .collect();
    let mut layer = LiveUpdateLayer::from_screens();
    let flushed = layer.flush(&many);
    assert!(layer.degraded());
    assert!(flushed.iter().any(|patch| patch.action == "deferred"));
    assert!(layer.deferred().len() <= MAX_DEFERRED_PATCHES);
    assert_eq!(
        PALETTE_EVENTS.to_vec(),
        ph_ui_screens::ALLOWED_EVENTS.to_vec()
    );
}

#[test]
fn generated_artifacts_satisfy_a11y_honesty_and_idempotence() {
    let catalog = catalog();
    let expected = artifacts(&catalog).expect("модель согласована");
    assert_eq!(expected.len(), 7);

    for (path, content) in &expected {
        let on_disk = std::fs::read_to_string(root().join(path))
            .unwrap_or_else(|error| panic!("{path}: {error}"));
        assert_eq!(&on_disk, content, "{path}: расхождение с генератором");
    }

    let css = std::fs::read_to_string(root().join(PALETTE_CSS_PATH)).unwrap();
    assert!(css.contains(&format!("var({FOCUS_RING_TOKEN})")));
    assert!(css.contains("prefers-reduced-motion"));
    assert!(!css.contains('#'));

    let js = std::fs::read_to_string(root().join(PALETTE_JS_PATH)).unwrap();
    assert!(js.contains("aria-activedescendant"));
    assert!(js.contains("ph-palette-live"));
    assert!(js.contains("UnavailableBadge"));
    assert!(js.contains("provenanceValid"));
    assert!(js.contains("PHInteractivity"));
    assert!(js.contains("focusBefore"));
    assert!(js.contains("trapTab"));

    let live = std::fs::read_to_string(root().join(LIVE_JS_PATH)).unwrap();
    assert!(live.contains("OfflineBanner"));
    assert!(live.contains("max_patches_per_flush"));
    assert!(live.contains("data-live-action"));
    assert!(live.contains("PHLive"));

    let html = std::fs::read_to_string(root().join(INTERACTIVITY_HTML_PATH)).unwrap();
    assert!(html.contains("ph-skip-link"));
    assert!(html.contains("role=\"dialog\""));
    assert!(html.contains("aria-modal=\"true\""));
    assert!(html.contains("role=\"listbox\""));
    assert!(html.contains("aria-live=\"polite\""));
    assert!(html.contains("data-live-stamp=\"unavailable\""));
    assert_eq!(
        html.matches("data-block-slot=\"").count(),
        ph_ui_adapter::all_block_ids().len()
    );
    assert!(!html.contains("data-state=\"ready\""));

    let states = std::fs::read_to_string(root().join(INTERACTIVITY_STATES_HTML_PATH)).unwrap();
    for state in STATE_IDS {
        assert!(states.contains(&format!("data-state=\"{state}\"")));
    }
    for theme in THEMES {
        assert!(states.contains(&format!("data-theme=\"{theme}\"")));
    }

    let spec = std::fs::read_to_string(root().join(SPEC_PATH)).unwrap();
    assert_eq!(spec, spec_markdown());
    assert!(spec.contains(WORK_ITEM));
    assert!(spec.contains(DOC_VERSION));
    assert!(spec.contains(PALETTE_SHORTCUT));

    let manifest =
        std::fs::read_to_string(root().join("docs/SPEC/ui-interactivity-fixtures.json")).unwrap();
    assert_eq!(manifest, fixtures_manifest());
    assert!(manifest.contains("png_baselines\": \"Planned (PH-S4B-S10)"));
    assert!(manifest.contains("\"fixtures\": ["));

    assert!(
        generate(root(), true).is_ok(),
        "--check обязан быть идемпотентным"
    );
    assert_eq!(INTERACTIVITY_DIR, "tools/design/interactivity");
}

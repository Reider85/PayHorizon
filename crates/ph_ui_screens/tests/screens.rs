use std::fs;
use std::path::Path;

use ph_ui_screens::{
    format_ui_screens, resolve_target, screens, validate, validate_screens, Command, DataBlock,
    LiveUpdate, Screen, Source, DOC_VERSION, OUTPUT_PATH,
};

fn root() -> &'static Path {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().unwrap().parent().unwrap()
}

fn artifact() -> String {
    fs::read_to_string(root().join(OUTPUT_PATH)).expect("артефакт должен быть сгенерирован")
}

fn replace_block(
    screens: &mut [Screen],
    screen_index: usize,
    block_index: usize,
    change: impl FnOnce(&mut DataBlock),
) {
    let mut blocks = screens[screen_index].blocks.to_vec();
    change(&mut blocks[block_index]);
    screens[screen_index].blocks = Box::leak(blocks.into_boxed_slice());
}

fn replace_command(
    screens: &mut [Screen],
    screen_index: usize,
    command_index: usize,
    change: impl FnOnce(&mut Command),
) {
    let mut commands = screens[screen_index].commands.to_vec();
    change(&mut commands[command_index]);
    screens[screen_index].commands = Box::leak(commands.into_boxed_slice());
}

#[test]
fn real_model_validates() {
    assert!(validate().is_ok(), "{:?}", validate().err());
}

#[test]
fn generated_artifact_matches_the_model() {
    let generated = artifact();
    assert_eq!(generated, format_ui_screens());
    assert!(generated.contains(&format!("карта экранов {DOC_VERSION}")));
    assert!(generated.contains("Не редактировать вручную"));
}

#[test]
fn artifact_has_all_screens_sources_and_states() {
    let generated = artifact();
    for screen in screens() {
        assert!(generated.contains("### 2."));
        assert!(generated.contains(screen.title));
        assert!(generated.contains(&format!("`{}`", screen.id)));
        for block in screen.blocks {
            assert!(generated.contains(&format!("`{}`", block.id)));
            for source in block.sources {
                assert!(generated.contains(source.pattern));
            }
        }
        for command in screen.commands {
            assert!(generated.contains(command.keys));
        }
    }
    for kind in ["txid", "round", "anchor_id", "prometheus_metric", "dht_key"] {
        assert!(generated.contains(&format!("`{kind}`")));
    }
    for state in [
        "loading",
        "empty",
        "partial",
        "error",
        "offline",
        "unavailable",
    ] {
        assert!(generated.contains(&format!("`{state}`")));
    }
}

#[test]
fn command_targets_are_resolvable() {
    for screen in screens() {
        for command in screen.commands {
            assert!(resolve_target(command.target), "{}", command.id);
        }
    }
    assert!(!resolve_target("explorer.unknown"));
    assert!(!resolve_target("unknown.explorer"));
}

const ONLY_LOADING: [&str; 1] = ["loading"];
const BAD_SOURCE: [Source; 1] = [Source {
    kind: "sqlite",
    pattern: "local.db",
    proposal: false,
}];
const BAD_LIVE: LiveUpdate = LiveUpdate {
    transport: ph_ui_screens::Transport::Sse,
    events: &["random_event"],
};
const EMPTY_SOURCE: [Source; 1] = [Source {
    kind: "txid",
    pattern: "",
    proposal: false,
}];

#[test]
fn validation_rejects_incomplete_data_states() {
    let mut screens = screens().to_vec();
    replace_block(&mut screens, 0, 0, |block| block.states = &ONLY_LOADING);
    let errors = validate_screens(&screens).expect_err("неполный набор состояний");
    assert!(errors.iter().any(|error| error.contains("нет состояния")));
}

#[test]
fn validation_rejects_unknown_source_kind() {
    let mut screens = screens().to_vec();
    replace_block(&mut screens, 1, 0, |block| block.sources = &BAD_SOURCE);
    let errors = validate_screens(&screens).expect_err("неизвестный источник");
    assert!(errors
        .iter()
        .any(|error| error.contains("неизвестный тип источника")));
}

#[test]
fn validation_rejects_unresolvable_command_and_fake_data() {
    let mut screens = screens().to_vec();
    replace_command(&mut screens, 2, 0, |command| {
        command.target = "wallet.no-such-block"
    });
    replace_block(&mut screens, 3, 0, |block| block.honesty = "нет данных");
    let errors = validate_screens(&screens).expect_err("плохие цели и честность");
    assert!(errors
        .iter()
        .any(|error| error.contains("несуществующую цель")));
    assert!(errors.iter().any(|error| error.contains("unavailable")));
}

#[test]
fn validation_rejects_unknown_live_event_and_missing_screen() {
    let mut screens = screens().to_vec();
    replace_block(&mut screens, 0, 0, |block| block.live = BAD_LIVE);
    let errors = validate_screens(&screens).expect_err("неизвестное событие");
    assert!(errors
        .iter()
        .any(|error| error.contains("неизвестное событие")));

    let errors = validate_screens(&screens[..3]).expect_err("не хватает экрана");
    assert!(errors
        .iter()
        .any(|error| error.contains("экраны должны быть")));
}

#[test]
fn artifact_covers_acp_lifecycle_and_interactive_dag() {
    let generated = artifact();
    for marker in [
        "NEGOTIATED",
        "TASKED",
        "SETTLED",
        "REVOKED",
        "TIMEOUT",
        "интерактивный DAG",
    ] {
        assert!(generated.contains(marker), "нет {}", marker);
    }
}

#[test]
fn validation_rejects_missing_acp_lifecycle() {
    let mut screens = screens().to_vec();
    replace_block(&mut screens, 1, 0, |block| {
        block.interactive = &["фильтр по статусу"];
    });
    let errors = validate_screens(&screens).expect_err("нет lifecycle");
    assert!(errors
        .iter()
        .any(|error| error.contains("нет lifecycle NEGOTIATED")));
}

#[test]
fn no_block_uses_a_placeholder_as_a_source() {
    let mut screens = screens().to_vec();
    replace_block(&mut screens, 0, 0, |block| block.sources = &EMPTY_SOURCE);
    let errors = validate_screens(&screens).expect_err("пустой шаблон");
    assert!(errors.iter().any(|error| error.contains("пустой шаблон")));
}

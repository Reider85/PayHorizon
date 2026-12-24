use std::fs;
use std::path::Path;

use ph_ui_qa::{
    contrast_pair_count, format_ui_qa_baseline, validate, GATES, IMPLEMENTATION_ITEM, KPI,
    OUTPUT_PATH, REQUIRED_GATE_IDS, REQUIRED_KPI_IDS, REQUIRED_RUNNER_FIELDS, RUNNER,
};

fn root() -> &'static Path {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().unwrap().parent().unwrap()
}

#[test]
fn real_model_validates() {
    assert!(validate().is_ok(), "{:?}", validate().err());
}

#[test]
fn model_is_complete() {
    assert_eq!(GATES.len(), REQUIRED_GATE_IDS.len());
    assert_eq!(KPI.len(), REQUIRED_KPI_IDS.len());
    assert_eq!(RUNNER.len(), REQUIRED_RUNNER_FIELDS.len());
}

#[test]
fn generated_artifact_matches_the_model() {
    let generated = fs::read_to_string(root().join(OUTPUT_PATH)).expect("артефакт сгенерирован");
    assert_eq!(generated, format_ui_qa_baseline());
    assert!(generated.contains("Не редактировать вручную"));
    assert!(generated.contains("PH-S0-U05"));
}

#[test]
fn artifact_contains_all_gates_kpis_and_honesty_markers() {
    let generated = format_ui_qa_baseline();
    for gate in GATES {
        assert!(generated.contains(gate.id), "{}", gate.id);
        assert!(generated.contains(gate.title), "{}", gate.id);
    }
    assert!(generated.contains("100%"));
    assert!(generated.contains("≥ 90 / ≥ 90"));
    assert!(generated.contains("unavailable"));
    assert!(generated.contains("V-UI-02"));
    assert!(generated.contains(IMPLEMENTATION_ITEM));
    assert!(generated.contains("≥ 4.5:1"));
    let count = contrast_pair_count();
    assert_eq!(count, 76);
    assert!(generated.contains(&format!("{count} пар «фон/текст»")));
}

#[test]
fn screenshot_matrix_covers_every_screen_and_state() {
    let generated = format_ui_qa_baseline();
    for screen in ph_ui_screens::screens() {
        assert!(generated.contains(screen.id), "{}", screen.id);
    }
    for state in ph_ui_screens::STATE_IDS {
        assert!(generated.contains(state), "{state}");
    }
    assert!(generated.contains("24 комбинаций"));
}

#[test]
fn unknown_runner_settings_are_not_presented_as_facts() {
    let generated = format_ui_qa_baseline();
    for setting in RUNNER {
        if setting.status == ph_ui_qa::SettingStatus::Unknown {
            assert!(
                generated.contains(setting.value),
                "нет unknown-параметра {}",
                setting.field
            );
        }
    }
}

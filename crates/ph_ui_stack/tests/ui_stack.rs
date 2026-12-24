use std::fs;
use std::path::Path;

use ph_ui_stack::{
    format_ui_stack_criteria_matrix, validate, CANDIDATES, CRITERIA, DECISION_DEFERRED,
    OUTPUT_PATH, REQUIRED_CANDIDATE_IDS, REQUIRED_CRITERIA_IDS,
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
fn matrix_is_complete() {
    assert_eq!(CRITERIA.len(), REQUIRED_CRITERIA_IDS.len());
    assert_eq!(CANDIDATES.len(), REQUIRED_CANDIDATE_IDS.len());
    for candidate in CANDIDATES {
        assert_eq!(candidate.facts.len(), REQUIRED_CRITERIA_IDS.len());
    }
}

#[test]
fn generated_artifact_matches_the_model() {
    let generated = fs::read_to_string(root().join(OUTPUT_PATH)).expect("артефакт сгенерирован");
    assert_eq!(generated, format_ui_stack_criteria_matrix());
    assert!(generated.contains(DECISION_DEFERRED));
    assert!(generated.contains("Не редактировать вручную"));
}

#[test]
fn every_candidate_and_criterion_is_in_the_artifact() {
    let generated = format_ui_stack_criteria_matrix();
    for candidate in CANDIDATES {
        assert!(generated.contains(candidate.name), "{}", candidate.id);
        assert!(generated.contains(candidate.docs_url), "{}", candidate.id);
    }
    for criterion in CRITERIA {
        assert!(generated.contains(criterion.id), "{}", criterion.id);
        assert!(generated.contains(criterion.title), "{}", criterion.id);
    }
}

#[test]
fn unknown_cells_are_explicit_and_unverifiable_candidates_are_marked() {
    let generated = format_ui_stack_criteria_matrix();
    assert!(generated.contains("unknown — официальные документы nextjs.org/docs и react.dev"));
    assert!(generated.contains("unknown — v2.tauri.app"));
    assert!(generated.contains("[fact]"));
    assert!(generated.contains("proposal — Solid 2.0"));
}

#[test]
fn refreshed_official_facts_and_deferred_trigger_are_present() {
    let generated = format_ui_stack_criteria_matrix();
    assert!(generated.contains("https://nextjs.org/docs/app/guides/streaming"));
    assert!(generated.contains("https://nextjs.org/docs/app/guides/internationalization"));
    assert!(generated.contains("https://v2.tauri.app/start/frontend/"));
    assert!(generated.contains("~600 КБ"));
    assert!(generated.contains("триггер НЕ выполнен"));
    assert!(generated.contains("ADR-PH-0008 amendment не принимался"));
    assert!(generated.contains(DECISION_DEFERRED));
}

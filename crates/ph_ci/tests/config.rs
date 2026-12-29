use std::path::Path;

use ph_ci::{
    invalid_timeouts, missing_platforms, missing_required_lines, validate_bench_stage1,
    validate_i18n_gates, validate_spec, validate_toolchain, validate_workflow, CiConfig,
};

fn root() -> &'static Path {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().unwrap().parent().unwrap()
}

fn real_config() -> CiConfig {
    CiConfig::load(root()).expect("реальные CI-файлы должны читаться")
}

#[test]
fn real_ci_files_satisfy_all_invariants() {
    let config = real_config();
    assert!(config.validate().is_ok());
    assert!(missing_platforms(config.workflow()).is_empty());
    assert!(missing_required_lines(config.workflow()).is_empty());
    assert!(invalid_timeouts(config.workflow()).is_empty());
}

#[test]
fn i18n_parity_job_is_blocking_and_complete() {
    let config = real_config();
    assert!(validate_i18n_gates(root(), config.workflow()).is_empty());
    let broken = config
        .workflow()
        .replace("cargo run -p ph_i18n --bin check_i18n_hardcode\n", "");
    let errors = validate_i18n_gates(root(), &broken);
    assert!(errors
        .iter()
        .any(|error| error.contains("check_i18n_hardcode")));
}

#[test]
fn matrix_requires_three_primary_platforms() {
    let workflow = real_config()
        .workflow()
        .replace("macos-26-intel", "macos-unknown");
    let errors = validate_workflow(&workflow);
    assert!(errors.iter().any(|error| error.contains("macos-26-intel")));
}

#[test]
fn workflow_requires_every_check_command() {
    let workflow = real_config()
        .workflow()
        .replace("cargo clippy --workspace --all-targets -- -D warnings", "");
    let errors = validate_workflow(&workflow);
    assert!(errors.iter().any(|error| error.contains("cargo clippy")));
}

#[test]
fn timeouts_must_be_strictly_under_fifteen_minutes() {
    let workflow = real_config()
        .workflow()
        .replace("timeout-minutes: 10", "timeout-minutes: 15");
    let errors = invalid_timeouts(&workflow);
    assert!(!errors.is_empty());
    assert!(errors.iter().any(|error| error.contains("вне диапазона")));
}

#[test]
fn generated_files_check_must_diff_generated_tokens() {
    let workflow = real_config()
        .workflow()
        .replace("git diff --exit-code", "# diff disabled");
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("git diff --exit-code")));
}

#[test]
fn generated_files_check_must_gate_ui_screens_spec() {
    let workflow = real_config()
        .workflow()
        .replace("cargo run -p ph_ui_screens -- --check", "# gate disabled");
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("ph_ui_screens -- --check")));

    let workflow = real_config()
        .workflow()
        .replace("docs/SPEC/ui-screens-v0.md", "docs/SPEC/removed.md");
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("ui-screens-v0.md")));
}

#[test]
fn generated_files_check_must_gate_i18n_parity() {
    let workflow = real_config().workflow().replace(
        "cargo run -p ph_i18n --bin check_i18n_parity",
        "# gate disabled",
    );
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("ph_i18n --bin check_i18n_parity")));

    let workflow = real_config()
        .workflow()
        .replace("docs/SPEC/ui-i18n-v0.md", "docs/SPEC/removed.md");
    let errors = validate_workflow(&workflow);
    assert!(errors.iter().any(|error| error.contains("ui-i18n-v0.md")));

    let spec = real_config().spec().replace("PH-S0-U03", "PH-S0-UNKNOWN");
    let errors = validate_spec(&spec);
    assert!(errors.iter().any(|error| error.contains("PH-S0-U03")));
}

#[test]
fn generated_files_check_must_gate_ui_stack_matrix() {
    let workflow = real_config()
        .workflow()
        .replace("cargo run -p ph_ui_stack -- --check", "# gate disabled");
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("ph_ui_stack -- --check")));

    let workflow = real_config().workflow().replace(
        "docs/SPEC/ui-stack-criteria-matrix.md",
        "docs/SPEC/removed.md",
    );
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("ui-stack-criteria-matrix.md")));

    let spec = real_config().spec().replace("PH-S0-U04", "PH-S0-UNKNOWN");
    let errors = validate_spec(&spec);
    assert!(errors.iter().any(|error| error.contains("PH-S0-U04")));
}

#[test]
fn generated_files_check_must_gate_ui_qa_baseline() {
    let workflow = real_config()
        .workflow()
        .replace("cargo run -p ph_ui_qa -- --check", "# gate disabled");
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("ph_ui_qa -- --check")));

    let workflow = real_config()
        .workflow()
        .replace("docs/SPEC/ui-qa-baseline.md", "docs/SPEC/removed.md");
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("ui-qa-baseline.md")));

    let spec = real_config().spec().replace("PH-S0-U05", "PH-S0-UNKNOWN");
    let errors = validate_spec(&spec);
    assert!(errors.iter().any(|error| error.contains("PH-S0-U05")));
}

#[test]
fn toolchain_must_be_pinned_with_lints() {
    let toolchain = real_config()
        .toolchain()
        .replace("channel = \"1.97.1\"", "channel = \"stable\"");
    let errors = validate_toolchain(&toolchain);
    assert!(errors.iter().any(|error| error.contains("channel")));
}

#[test]
fn toolchain_action_must_not_use_master_without_input() {
    let workflow = real_config()
        .workflow()
        .replace(
            "dtolnay/rust-toolchain@1.97.1",
            "dtolnay/rust-toolchain@master",
        )
        .replace("toolchain: \"1.97.1\"", "toolchain: \"\"");
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("без входа toolchain")));
}

#[test]
fn toolchain_action_version_must_match_rust_toolchain_toml() {
    let workflow = real_config().workflow().replace(
        "dtolnay/rust-toolchain@1.97.1",
        "dtolnay/rust-toolchain@1.90.0",
    );
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("не совпадает с rust-toolchain.toml")));
}

#[test]
fn workflow_pins_toolchain_action_without_undeclared_input() {
    let workflow = real_config().workflow().replace(
        "dtolnay/rust-toolchain@1.97.1",
        "dtolnay/rust-toolchain@master",
    );
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("dtolnay/rust-toolchain@1.97.1")));

    let workflow = real_config().workflow().replace(
        "components: rustfmt, clippy",
        "toolchain: \"1.97.1\"\n          components: rustfmt, clippy",
    );
    let errors = validate_workflow(&workflow);
    assert!(errors
        .iter()
        .any(|error| error.contains("input 'toolchain'")));
}

#[test]
fn spec_must_link_cross_tracks() {
    let spec = real_config().spec().replace("PH-T-OPS03", "PH-T-UNKNOWN");
    let errors = validate_spec(&spec);
    assert!(errors.iter().any(|error| error.contains("PH-T-OPS03")));
}

#[test]
fn bench_stage1_reference_runner_is_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(validate_bench_stage1(workflow).is_empty());

    let missing = workflow.replace("--bench ecvrf", "# bench disabled");
    assert!(validate_bench_stage1(&missing)
        .iter()
        .any(|error| error.contains("нет бенча ecvrf")));

    let advisory = workflow.replace(
        "name: bench Stage 1 (reference runner, PH-S1-S05)",
        "name: bench Stage 1 (reference runner, PH-S1-S05)\n    continue-on-error: true",
    );
    assert!(validate_bench_stage1(&advisory)
        .iter()
        .any(|error| error.contains("advisory")));
}

#[test]
fn dna_determinism_lint_job_is_blocking_and_complete() {
    let config = real_config();
    assert!(ph_ci::validate_dna_lint(root(), config.workflow()).is_empty());

    let missing = config
        .workflow()
        .replace("cargo test -p ph_dna", "# test disabled");
    assert!(ph_ci::validate_dna_lint(root(), &missing)
        .iter()
        .any(|error| error.contains("cargo test -p ph_dna")));

    let advisory = config.workflow().replace(
        "name: WASM DNA determinism lint (blocking, PH-S1-D06)",
        "name: WASM DNA determinism lint (blocking, PH-S1-D06)\n    continue-on-error: true",
    );
    assert!(ph_ci::validate_dna_lint(root(), &advisory)
        .iter()
        .any(|error| error.contains("advisory")));

    let spec = config.spec().replace("PH-S1-D06", "PH-S1-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S1-D06")));
}

#[test]
fn theme_gates_are_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_theme_gates(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace(
        "cargo run -p ph_design --bin check_color_literals",
        "# lint disabled",
    );
    assert!(ph_ci::validate_theme_gates(root(), &missing)
        .iter()
        .any(|error| error.contains("check_color_literals")));

    let missing_report = workflow.replace(
        "docs/SPEC/design-contrast-report.md",
        "docs/SPEC/removed.md",
    );
    assert!(ph_ci::validate_theme_gates(root(), &missing_report)
        .iter()
        .any(|error| error.contains("design-contrast-report.md")));

    let spec = config.spec().replace("PH-S4B-U02", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-U02")));
}

#[test]
fn states_gates_are_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_states_gates(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace(
        "cargo run -p ph_ui_states --bin gen_states_catalog -- --check",
        "# states check disabled",
    );
    assert!(ph_ci::validate_states_gates(root(), &missing)
        .iter()
        .any(|error| error.contains("gen_states_catalog -- --check")));

    let missing_manifest = workflow.replace(
        "docs/SPEC/ui-states-fixtures.json",
        "docs/SPEC/removed.json",
    );
    assert!(ph_ci::validate_states_gates(root(), &missing_manifest)
        .iter()
        .any(|error| error.contains("ui-states-fixtures.json")));

    let spec = config.spec().replace("PH-S4B-U03", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-U03")));
}

#[test]
fn explorer_gates_are_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_explorer_gates(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace(
        "cargo run -p ph_ui_explorer --bin gen_explorer -- --check",
        "# explorer check disabled",
    );
    assert!(ph_ci::validate_explorer_gates(root(), &missing)
        .iter()
        .any(|error| error.contains("gen_explorer -- --check")));

    let missing_manifest = workflow.replace(
        "docs/SPEC/ui-explorer-fixtures.json",
        "docs/SPEC/removed.json",
    );
    assert!(ph_ci::validate_explorer_gates(root(), &missing_manifest)
        .iter()
        .any(|error| error.contains("ui-explorer-fixtures.json")));

    let spec = config.spec().replace("PH-S4B-U04", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-U04")));
}

#[test]
fn agent_console_gates_are_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_agent_console_gates(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace(
        "cargo run -p ph_ui_agent_console --bin gen_agent_console -- --check",
        "# agent console check disabled",
    );
    assert!(ph_ci::validate_agent_console_gates(root(), &missing)
        .iter()
        .any(|error| error.contains("gen_agent_console -- --check")));

    let missing_manifest = workflow.replace(
        "docs/SPEC/ui-agent-console-fixtures.json",
        "docs/SPEC/removed.json",
    );
    assert!(
        ph_ci::validate_agent_console_gates(root(), &missing_manifest)
            .iter()
            .any(|error| error.contains("ui-agent-console-fixtures.json"))
    );

    let spec = config.spec().replace("PH-S4B-U05", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-U05")));
}

#[test]
fn wallet_gates_are_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_wallet_gates(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace(
        "cargo run -p ph_ui_wallet --bin gen_wallet -- --check",
        "# wallet check disabled",
    );
    assert!(ph_ci::validate_wallet_gates(root(), &missing)
        .iter()
        .any(|error| error.contains("gen_wallet -- --check")));

    let missing_manifest = workflow.replace(
        "docs/SPEC/ui-wallet-fixtures.json",
        "docs/SPEC/removed.json",
    );
    assert!(ph_ci::validate_wallet_gates(root(), &missing_manifest)
        .iter()
        .any(|error| error.contains("ui-wallet-fixtures.json")));

    let spec = config.spec().replace("PH-S4B-U06", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-U06")));
}

#[test]
fn network_health_gates_are_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_network_health_gates(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace(
        "cargo run -p ph_ui_network_health --bin gen_network_health -- --check",
        "# network health check disabled",
    );
    assert!(ph_ci::validate_network_health_gates(root(), &missing)
        .iter()
        .any(|error| error.contains("gen_network_health -- --check")));

    let missing_manifest = workflow.replace(
        "docs/SPEC/ui-network-health-fixtures.json",
        "docs/SPEC/removed.json",
    );
    assert!(
        ph_ci::validate_network_health_gates(root(), &missing_manifest)
            .iter()
            .any(|error| error.contains("ui-network-health-fixtures.json"))
    );

    let spec = config.spec().replace("PH-S4B-U07", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-U07")));
}

#[test]
fn no_mock_in_prod_gate_is_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_no_mock_gate(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace(
        "cargo run -p ph_ui_adapter --bin check_no_mock_in_prod",
        "# no-mock gate disabled",
    );
    assert!(ph_ci::validate_no_mock_gate(root(), &missing)
        .iter()
        .any(|error| error.contains("check_no_mock_in_prod")));
    assert!(validate_workflow(&missing)
        .iter()
        .any(|error| error.contains("check_no_mock_in_prod")));

    let missing_release = workflow.replace(
        "cargo check -p ph_ui_adapter --release",
        "# prod check disabled",
    );
    assert!(ph_ci::validate_no_mock_gate(root(), &missing_release)
        .iter()
        .any(|error| error.contains("--release")));

    let spec = config.spec().replace("PH-S4B-U12", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-U12")));
}

#[test]
fn interactivity_gates_are_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_interactivity_gates(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace(
        "cargo run -p ph_ui_interactivity --bin gen_interactivity -- --check",
        "# interactivity check disabled",
    );
    assert!(ph_ci::validate_interactivity_gates(root(), &missing)
        .iter()
        .any(|error| error.contains("gen_interactivity -- --check")));

    let missing_manifest = workflow.replace(
        "docs/SPEC/ui-interactivity-fixtures.json",
        "docs/SPEC/removed.json",
    );
    assert!(
        ph_ci::validate_interactivity_gates(root(), &missing_manifest)
            .iter()
            .any(|error| error.contains("ui-interactivity-fixtures.json"))
    );

    let spec = config.spec().replace("PH-S4B-U08", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-U08")));
}

#[test]
fn fuzz_targets_are_blocking_and_present() {
    let config = real_config();
    assert!(ph_ci::validate_fuzz(root(), config.workflow()).is_empty());

    let missing_root = root().join("no_such_directory");
    let errors = ph_ci::validate_fuzz(&missing_root, "");
    assert!(errors.iter().any(|error| error.contains("fuzz-скелета")));
    assert!(errors
        .iter()
        .any(|error| error.contains("нет джобы fuzz-check")));

    let advisory = config.workflow().replace(
        "name: fuzz targets (blocking, PH-S1-S05)",
        "name: fuzz targets (blocking, PH-S1-S05)\n    continue-on-error: true",
    );
    let errors = ph_ci::validate_fuzz(root(), &advisory);
    assert!(errors.iter().any(|error| error.contains("advisory")));
}

#[test]
fn ui_qa_gates_are_blocking_and_complete() {
    let config = real_config();
    let workflow = config.workflow();
    assert!(ph_ci::validate_qa_gates(root(), workflow).is_empty());
    assert!(validate_workflow(workflow).is_empty());
    assert!(validate_spec(config.spec()).is_empty());

    let missing = workflow.replace("node tools/qa/run-qa.mjs", "# QA runner disabled");
    assert!(ph_ci::validate_qa_gates(root(), &missing)
        .iter()
        .any(|error| error.contains("run-qa.mjs")));

    let no_result_gate = workflow.replace(
        "cargo run -p ph_ui_qa --bin check_qa_results",
        "# results gate disabled",
    );
    assert!(ph_ci::validate_qa_gates(root(), &no_result_gate)
        .iter()
        .any(|error| error.contains("check_qa_results")));

    let advisory = workflow.replace(
        "name: UI QA gates: axe-core, Lighthouse, screenshot-diff (blocking, PH-S4B-S10)",
        "name: UI QA gates: axe-core, Lighthouse, screenshot-diff (blocking, PH-S4B-S10)\n    continue-on-error: true",
    );
    assert!(ph_ci::validate_qa_gates(root(), &advisory)
        .iter()
        .any(|error| error.contains("advisory")));

    let missing_dir = root().join("no_such_directory");
    assert!(ph_ci::validate_qa_gates(&missing_dir, workflow)
        .iter()
        .any(|error| error.contains("tools/qa/qa-config.json")));

    let spec = config.spec().replace("PH-S4B-S10", "PH-S4B-UNKNOWN");
    assert!(validate_spec(&spec)
        .iter()
        .any(|error| error.contains("PH-S4B-S10")));
}

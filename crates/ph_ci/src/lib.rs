#![forbid(unsafe_code)]

//! PH-S0-O08 — проверка инвариантов CI-контура (`.github/workflows/ci.yml`,
//! `rust-toolchain.toml`, `docs/SPEC/ci.md`) без генерации файлов.

use std::fs;
use std::path::{Path, PathBuf};

pub const WORKFLOW_PATH: &str = ".github/workflows/ci.yml";
pub const TOOLCHAIN_PATH: &str = "rust-toolchain.toml";
pub const SPEC_PATH: &str = "docs/SPEC/ci.md";
pub const FUZZ_MANIFEST_PATH: &str = "fuzz/Cargo.toml";
pub const FUZZ_TARGET_PATH: &str = "fuzz/fuzz_targets/deserialization.rs";
pub const FUZZ_TARGETS: [&str; 5] = [
    "deserialization",
    "alg_id_parse",
    "vrf_proof_parse",
    "accumulator_proof_parse",
    "g8_aggregate_recompute",
];

pub const QA_JOB_MARKER: &str = "ui-qa-gates:";
pub const DNA_LINT_JOB_MARKER: &str = "dna-determinism-check:";
pub const DNA_LINT_VECTORS: &str = "docs/SPEC/vectors/dna-determinism-lint.json";

pub const BENCH_JOB_MARKER: &str = "bench-stage1:";
pub const BENCH_CRITERION_ARGS: &str = "--warm-up-time 0.5 --measurement-time 1 --sample-size 10";
pub const BENCH_TARGETS: [&str; 3] = ["libs_selection", "ecvrf", "accumulator"];

pub const TOOLCHAIN_CHANNEL: &str = "1.97.1";
pub const TOOLCHAIN_ACTION: &str = "dtolnay/rust-toolchain@";
pub const MAX_TIMEOUT_MINUTES: u32 = 14;

pub const REQUIRED_PLATFORMS: [&str; 3] = ["ubuntu-latest", "ubuntu-24.04-arm", "macos-26-intel"];

pub const REQUIRED_JOB_LINES: [&str; 7] = [
    "Swatinem/rust-cache@v2",
    "cargo fmt --all -- --check",
    "cargo clippy --workspace --all-targets -- -D warnings",
    "cargo build --workspace --all-targets",
    "cargo test --workspace",
    "git diff --exit-code",
    "cargo check --manifest-path fuzz/Cargo.toml",
];

fn read_file(root: &Path, relative: &str, errors: &mut Vec<String>) -> String {
    match fs::read_to_string(root.join(relative)) {
        Ok(content) => content,
        Err(error) => {
            errors.push(format!("{relative}: {error}"));
            String::new()
        }
    }
}

#[derive(Debug, Clone)]
pub struct CiConfig {
    root: PathBuf,
    workflow: String,
    toolchain: String,
    spec: String,
}

impl CiConfig {
    pub fn load(root: &Path) -> Result<Self, Vec<String>> {
        let mut errors = Vec::new();
        let workflow = read_file(root, WORKFLOW_PATH, &mut errors);
        let toolchain = read_file(root, TOOLCHAIN_PATH, &mut errors);
        let spec = read_file(root, SPEC_PATH, &mut errors);

        if errors.is_empty() {
            Ok(Self {
                root: root.to_path_buf(),
                workflow,
                toolchain,
                spec,
            })
        } else {
            Err(errors)
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn workflow(&self) -> &str {
        &self.workflow
    }

    pub fn toolchain(&self) -> &str {
        &self.toolchain
    }

    pub fn spec(&self) -> &str {
        &self.spec
    }

    pub fn validate(&self) -> Result<(), Vec<String>> {
        let mut errors = Vec::new();
        errors.extend(validate_workflow(&self.workflow));
        errors.extend(validate_toolchain(&self.toolchain));
        errors.extend(validate_spec(&self.spec));
        errors.extend(validate_bench_stage1(&self.workflow));
        errors.extend(validate_dna_lint(&self.root, &self.workflow));
        errors.extend(validate_fuzz(&self.root, &self.workflow));
        errors.extend(validate_wallet_gates(&self.root, &self.workflow));
        errors.extend(validate_network_health_gates(&self.root, &self.workflow));
        errors.extend(validate_no_mock_gate(&self.root, &self.workflow));
        errors.extend(validate_interactivity_gates(&self.root, &self.workflow));
        errors.extend(validate_i18n_gates(&self.root, &self.workflow));
        errors.extend(validate_qa_gates(&self.root, &self.workflow));

        if errors.is_empty() {
            Ok(())
        } else {
            Err(errors)
        }
    }
}

pub fn missing_platforms(workflow: &str) -> Vec<&'static str> {
    REQUIRED_PLATFORMS
        .iter()
        .copied()
        .filter(|platform| {
            let needle = format!("os: {platform}");
            !workflow.contains(needle.as_str())
        })
        .collect()
}

pub fn missing_required_lines(workflow: &str) -> Vec<&'static str> {
    REQUIRED_JOB_LINES
        .iter()
        .copied()
        .filter(|line| !workflow.contains(*line))
        .collect()
}

pub fn invalid_timeouts(workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let mut found = false;

    for line in workflow.lines() {
        if let Some(value) = line.trim().strip_prefix("timeout-minutes:") {
            found = true;
            let value = value.trim();
            match value.parse::<u32>() {
                Ok(minutes) if (1..=MAX_TIMEOUT_MINUTES).contains(&minutes) => {}
                Ok(minutes) => errors.push(format!(
                    "timeout-minutes = {minutes} вне диапазона 1..={MAX_TIMEOUT_MINUTES}"
                )),
                Err(_) => errors.push(format!("timeout-minutes не число: {value}")),
            }
        }
    }

    if !found {
        errors.push("нет ни одной джобы с timeout-minutes".to_owned());
    }

    errors
}

pub fn validate_workflow(workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();

    for platform in missing_platforms(workflow) {
        errors.push(format!("матрица не содержит платформу {platform}"));
    }
    for line in missing_required_lines(workflow) {
        errors.push(format!("в CI нет обязательной строки: {line}"));
    }
    errors.extend(invalid_timeouts(workflow));
    errors.extend(validate_toolchain_action(workflow));

    if !workflow.contains("windows-latest") {
        errors.push("нет windows-latest с пометкой P3".to_owned());
    }
    if !workflow.contains("continue-on-error: ${{ matrix.optional }}") {
        errors.push("windows P3 не помечен как необязательный".to_owned());
    }

    let pinned_action = format!("dtolnay/rust-toolchain@{TOOLCHAIN_CHANNEL}");
    if !workflow.contains(&pinned_action) {
        errors.push(format!(
            "тулчейн не закреплён на ветке action'а {pinned_action}"
        ));
    }
    for line in workflow.lines() {
        if line.trim().strip_prefix("toolchain:").is_some() {
            errors.push(format!(
                "input 'toolchain' запрещён: версия закреплена ref'ом {pinned_action}"
            ));
        }
    }

    for required in [
        "generated-files-check",
        "cargo run -p ph_design --bin gen_tokens",
        "cargo run -p ph_design --bin check_contrast",
        "cargo run -p ph_design --bin check_color_literals",
        "cargo run -p ph_design --bin gen_theme_fixtures -- --check",
        "docs/SPEC/design-contrast-report.md",
        "docs/SPEC/design-theme-fixtures.json",
        "cargo run -p ph_ui_screens",
        "cargo run -p ph_ui_screens -- --check",
        "cargo run -p ph_i18n",
        "cargo run -p ph_i18n -- --check",
        "cargo run -p ph_i18n --bin check_i18n_parity",
        "cargo run -p ph_i18n --bin check_i18n_hardcode",
        "cargo run -p ph_ui_stack",
        "cargo run -p ph_ui_stack -- --check",
        "cargo run -p ph_ui_qa",
        "cargo run -p ph_ui_qa -- --check",
        "cargo run -p ph_ui_adapter --bin gen_adapter_spec -- --check",
        "cargo run -p ph_ui_adapter --bin check_no_mock_in_prod",
        "cargo check -p ph_ui_adapter --release",
        "docs/SPEC/ui-adapter-v0.md",
        "docs/SPEC/ui-adapter-fixtures.json",
        "tools/design/tokens.css",
        "tools/design/tokens.rs",
        "docs/SPEC/ui-screens-v0.md",
        "docs/SPEC/ui-i18n-v0.md",
        "docs/SPEC/ui-i18n-v1.md",
        "tools/design/i18n/format.js",
        "docs/SPEC/vectors/ui-i18n-format.json",
        "docs/SPEC/ui-stack-criteria-matrix.md",
        "docs/SPEC/ui-qa-baseline.md",
    ] {
        if !workflow.contains(required) {
            errors.push(format!("generated files check не упоминает {required}"));
        }
    }

    errors
}

pub fn validate_toolchain(toolchain: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let pinned = format!("channel = \"{TOOLCHAIN_CHANNEL}\"");

    for required in [pinned.as_str(), "rustfmt", "clippy", "minimal"] {
        if !toolchain.contains(required) {
            errors.push(format!("rust-toolchain.toml: нет {required}"));
        }
    }

    errors
}

pub fn validate_toolchain_action(workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let lines: Vec<&str> = workflow.lines().collect();

    for (index, line) in lines.iter().enumerate() {
        let Some(position) = line.find(TOOLCHAIN_ACTION) else {
            continue;
        };
        let indent = line.len() - line.trim_start().len();
        let reference = line[position + TOOLCHAIN_ACTION.len()..]
            .split_whitespace()
            .next()
            .unwrap_or("");

        let mut toolchain_input: Option<String> = None;
        let mut cursor = index + 1;
        while cursor < lines.len() {
            let candidate = lines[cursor];
            let candidate_indent = candidate.len() - candidate.trim_start().len();
            let trimmed = candidate.trim();
            if candidate_indent <= indent
                && (trimmed.starts_with("- ") || trimmed.starts_with("uses:"))
            {
                break;
            }
            if let Some(value) = trimmed.strip_prefix("toolchain:") {
                let value = value.trim().trim_matches('"');
                if !value.is_empty() {
                    toolchain_input = Some(value.to_owned());
                }
            }
            cursor += 1;
        }

        match toolchain_input {
            Some(value) => {
                if value != TOOLCHAIN_CHANNEL {
                    errors.push(format!(
                        "dtolnay/rust-toolchain: toolchain = {value}, а rust-toolchain.toml — {TOOLCHAIN_CHANNEL}"
                    ));
                }
            }
            None => {
                if matches!(reference, "master" | "main") {
                    errors.push(format!(
                        "dtolnay/rust-toolchain@{reference} без входа toolchain (действие не читает rust-toolchain.toml)"
                    ));
                } else if reference.contains('.') && reference != TOOLCHAIN_CHANNEL {
                    errors.push(format!(
                        "dtolnay/rust-toolchain@{reference} не совпадает с rust-toolchain.toml ({TOOLCHAIN_CHANNEL})"
                    ));
                }
            }
        }
    }

    errors
}

pub fn validate_spec(spec: &str) -> Vec<String> {
    let mut errors = Vec::new();

    for required in [
        "PH-S0-O08",
        "PH-S0-U01",
        "PH-S0-U02",
        "PH-S0-U03",
        "PH-S0-U04",
        "PH-S0-U05",
        "PH-S1-S05",
        "PH-S1-D06",
        "PH-S4B-U02",
        "PH-S4B-U03",
        "PH-S4B-U04",
        "PH-S4B-U05",
        "PH-S4B-U06",
        "PH-S4B-U07",
        "PH-S4B-U08",
        "PH-S4B-U12",
        "PH-S4B-S10",
        "PH-T-OPS03",
        "блокиру",
        "advisory",
    ] {
        if !spec.contains(required) {
            errors.push(format!("docs/SPEC/ci.md: нет {required}"));
        }
    }

    errors
}

fn job_slice<'a>(workflow: &'a str, marker: &str) -> Option<&'a str> {
    let start = workflow.find(marker)?;
    let rest = &workflow[start + marker.len()..];
    let end = rest
        .lines()
        .position(|line| {
            let indent = line.len() - line.trim_start().len();
            let trimmed = line.trim();
            indent == 2 && trimmed.ends_with(':') && !trimmed.starts_with('-')
        })
        .map(|offset| {
            let mut index = 0;
            for (current, line) in rest.lines().enumerate() {
                if current == offset {
                    return index;
                }
                index += line.len() + 1;
            }
            index
        })
        .unwrap_or(rest.len());
    Some(&workflow[start..start + marker.len() + end])
}

pub fn validate_bench_stage1(workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    let Some(job) = job_slice(workflow, BENCH_JOB_MARKER) else {
        errors.push("нет джобы bench-stage1 (эталонный раннер PH-S1-S05)".to_owned());
        return errors;
    };

    for required in [
        "runs-on: windows-latest",
        "dtolnay/rust-toolchain@1.97.1",
        "Swatinem/rust-cache@v2",
        BENCH_CRITERION_ARGS,
        "actions/upload-artifact@v4",
        "bench-stage1-results",
        "docs/SPEC/bench-stage1-ci.json",
    ] {
        if !job.contains(required) {
            errors.push(format!("bench-stage1: нет обязательной строки: {required}"));
        }
    }
    for target in BENCH_TARGETS {
        let needle = format!("--bench {target}");
        if !job.contains(&needle) {
            errors.push(format!("bench-stage1: нет бенча {target}"));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("bench-stage1 не должен быть advisory".to_owned());
    }

    errors
}

pub fn validate_dna_lint(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if !root.join(DNA_LINT_VECTORS).is_file() {
        errors.push(format!("нет golden-векторов линта: {DNA_LINT_VECTORS}"));
    }
    if !root.join("crates/ph_dna/src/lib.rs").is_file() {
        errors.push("нет крейта ph_dna (PH-S1-D06)".to_owned());
    }
    let Some(job) = job_slice(workflow, DNA_LINT_JOB_MARKER) else {
        errors.push("нет джобы dna-determinism-check (блокирующий гейт PH-S1-D06)".to_owned());
        return errors;
    };

    for required in [
        "runs-on: ubuntu-latest",
        "dtolnay/rust-toolchain@1.97.1",
        "Swatinem/rust-cache@v2",
        "cargo test -p ph_dna",
        "cargo run -p ph_dna --bin dna_lint -- --check",
        DNA_LINT_VECTORS,
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "dna-determinism-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("dna-determinism-check не должен быть advisory".to_owned());
    }

    errors
}

pub fn validate_fuzz(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();

    for path in [FUZZ_MANIFEST_PATH, FUZZ_TARGET_PATH] {
        if !root.join(path).is_file() {
            errors.push(format!("нет файла fuzz-скелета: {path}"));
        }
    }
    let Some(start) = workflow.find("fuzz-check:") else {
        errors.push("нет джобы fuzz-check".to_owned());
        return errors;
    };
    let job = &workflow[start..];
    if job.contains("continue-on-error: true") {
        errors.push("fuzz-check не должен быть advisory (PH-S1-S05)".to_owned());
    }
    if !job.contains("cargo fuzz run") {
        errors.push("в fuzz-check нет блокирующего cargo fuzz run".to_owned());
    }
    for target in FUZZ_TARGETS {
        if !job.contains(target) {
            errors.push(format!("fuzz-check: нет таргета {target}"));
        }
        let target_path = format!("fuzz/fuzz_targets/{target}.rs");
        if !root.join(&target_path).is_file() {
            errors.push(format!("нет файла fuzz-таргета: {target_path}"));
        }
        let seeds_path = format!("fuzz/seeds/{target}");
        if !root.join(&seeds_path).is_dir() {
            errors.push(format!("нет seed-набора: {seeds_path}"));
        }
    }

    errors
}

/// Блокирующие гейты темизации PH-S4B-U02: отчёт контраста, линт цветов,
/// манифест скриншот-фикстур и провайдер `[data-theme]`.
pub fn validate_theme_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "tools/design/theme/bootstrap.js",
        "tools/design/theme/theme-provider.js",
        "tools/design/theme/theme-fixtures.html",
        "docs/SPEC/design-theme-v1.md",
        "docs/SPEC/design-contrast-report.md",
        "docs/SPEC/design-theme-fixtures.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта темизации: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "generated-files-check:") else {
        errors.push("нет джобы generated-files-check (гейты PH-S4B-U02)".to_owned());
        return errors;
    };
    for required in [
        "cargo run -p ph_design --bin check_contrast -- --report docs/SPEC/design-contrast-report.md",
        "cargo run -p ph_design --bin check_color_literals",
        "cargo run -p ph_design --bin gen_theme_fixtures -- --check",
        "docs/SPEC/design-contrast-report.md",
        "docs/SPEC/design-theme-fixtures.json",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "generated-files-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("generated-files-check не должен быть advisory (PH-S4B-U02)".to_owned());
    }

    errors
}

/// Блокирующие гейты состояний данных PH-S4B-U03: кодген/сверка каталога,
/// спеки и манифеста, линт литеральных цветов в новых артефактах.
pub fn validate_states_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "crates/ph_ui_states/src/lib.rs",
        "tools/design/states/states.css",
        "tools/design/states/states-catalog.html",
        "docs/SPEC/ui-states-v0.md",
        "docs/SPEC/ui-states-fixtures.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта состояний данных: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "generated-files-check:") else {
        errors.push("нет джобы generated-files-check (гейты PH-S4B-U03)".to_owned());
        return errors;
    };
    for required in [
        "cargo run -p ph_ui_states --bin gen_states_catalog",
        "cargo run -p ph_ui_states --bin gen_states_catalog -- --check",
        "cargo run -p ph_design --bin check_color_literals",
        "tools/design/states/states.css",
        "tools/design/states/states-catalog.html",
        "docs/SPEC/ui-states-v0.md",
        "docs/SPEC/ui-states-fixtures.json",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "generated-files-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("generated-files-check не должен быть advisory (PH-S4B-U03)".to_owned());
    }

    errors
}

/// Блокирующие гейты экрана Explorer PH-S4B-U04: кодген/сверка экрана,
/// витрины состояний, спеки и манифеста фикстур, линт литеральных цветов.
pub fn validate_explorer_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "crates/ph_ui_explorer/src/lib.rs",
        "tools/design/explorer/explorer.css",
        "tools/design/explorer/explorer.html",
        "tools/design/explorer/explorer.js",
        "tools/design/explorer/explorer-states.html",
        "docs/SPEC/ui-explorer-v0.md",
        "docs/SPEC/ui-explorer-fixtures.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта экрана Explorer: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "generated-files-check:") else {
        errors.push("нет джобы generated-files-check (гейты PH-S4B-U04)".to_owned());
        return errors;
    };
    for required in [
        "cargo run -p ph_ui_explorer --bin gen_explorer",
        "cargo run -p ph_ui_explorer --bin gen_explorer -- --check",
        "cargo run -p ph_design --bin check_color_literals",
        "tools/design/explorer/explorer.css",
        "tools/design/explorer/explorer.html",
        "tools/design/explorer/explorer.js",
        "tools/design/explorer/explorer-states.html",
        "docs/SPEC/ui-explorer-v0.md",
        "docs/SPEC/ui-explorer-fixtures.json",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "generated-files-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("generated-files-check не должен быть advisory (PH-S4B-U04)".to_owned());
    }

    errors
}

/// Блокирующие гейты экрана Agent console PH-S4B-U05: кодген/сверка экрана,
/// переиспользуемого DAG-компонента, витрины состояний, спеки и манифеста фикстур.
pub fn validate_agent_console_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "crates/ph_ui_agent_console/src/lib.rs",
        "tools/design/agent-console/agent-console.css",
        "tools/design/agent-console/agent-console.html",
        "tools/design/agent-console/agent-console.js",
        "tools/design/agent-console/dag.css",
        "tools/design/agent-console/dag.js",
        "tools/design/agent-console/agent-console-states.html",
        "docs/SPEC/ui-agent-console-v0.md",
        "docs/SPEC/ui-agent-console-fixtures.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта экрана Agent console: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "generated-files-check:") else {
        errors.push("нет джобы generated-files-check (гейты PH-S4B-U05)".to_owned());
        return errors;
    };
    for required in [
        "cargo run -p ph_ui_agent_console --bin gen_agent_console",
        "cargo run -p ph_ui_agent_console --bin gen_agent_console -- --check",
        "cargo run -p ph_design --bin check_color_literals",
        "tools/design/agent-console/agent-console.css",
        "tools/design/agent-console/agent-console.html",
        "tools/design/agent-console/agent-console.js",
        "tools/design/agent-console/dag.css",
        "tools/design/agent-console/dag.js",
        "tools/design/agent-console/agent-console-states.html",
        "docs/SPEC/ui-agent-console-v0.md",
        "docs/SPEC/ui-agent-console-fixtures.json",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "generated-files-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("generated-files-check не должен быть advisory (PH-S4B-U05)".to_owned());
    }

    errors
}

/// Блокирующие гейты экрана Wallet PH-S4B-U06: кодген/сверка экрана,
/// витрины состояний, спеки и манифеста фикстур, линт литеральных цветов.
pub fn validate_wallet_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "crates/ph_ui_wallet/src/lib.rs",
        "tools/design/wallet/wallet.css",
        "tools/design/wallet/wallet.html",
        "tools/design/wallet/wallet.js",
        "tools/design/wallet/wallet-states.html",
        "docs/SPEC/ui-wallet-v0.md",
        "docs/SPEC/ui-wallet-fixtures.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта экрана Wallet: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "generated-files-check:") else {
        errors.push("нет джобы generated-files-check (гейты PH-S4B-U06)".to_owned());
        return errors;
    };
    for required in [
        "cargo run -p ph_ui_wallet --bin gen_wallet",
        "cargo run -p ph_ui_wallet --bin gen_wallet -- --check",
        "cargo run -p ph_design --bin check_color_literals",
        "tools/design/wallet/wallet.css",
        "tools/design/wallet/wallet.html",
        "tools/design/wallet/wallet.js",
        "tools/design/wallet/wallet-states.html",
        "docs/SPEC/ui-wallet-v0.md",
        "docs/SPEC/ui-wallet-fixtures.json",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "generated-files-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("generated-files-check не должен быть advisory (PH-S4B-U06)".to_owned());
    }

    errors
}

/// Блокирующие гейты экрана Network health PH-S4B-U07: кодген/сверка экрана,
/// витрины состояний, спеки и манифеста фикстур, линт литеральных цветов.
pub fn validate_network_health_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "crates/ph_ui_network_health/src/lib.rs",
        "tools/design/network-health/network-health.css",
        "tools/design/network-health/network-health.html",
        "tools/design/network-health/network-health.js",
        "tools/design/network-health/network-health-states.html",
        "docs/SPEC/ui-network-health-v0.md",
        "docs/SPEC/ui-network-health-fixtures.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта экрана Network health: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "generated-files-check:") else {
        errors.push("нет джобы generated-files-check (гейты PH-S4B-U07)".to_owned());
        return errors;
    };
    for required in [
        "cargo run -p ph_ui_network_health --bin gen_network_health",
        "cargo run -p ph_ui_network_health --bin gen_network_health -- --check",
        "cargo run -p ph_design --bin check_color_literals",
        "tools/design/network-health/network-health.css",
        "tools/design/network-health/network-health.html",
        "tools/design/network-health/network-health.js",
        "tools/design/network-health/network-health-states.html",
        "docs/SPEC/ui-network-health-v0.md",
        "docs/SPEC/ui-network-health-fixtures.json",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "generated-files-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("generated-files-check не должен быть advisory (PH-S4B-U07)".to_owned());
    }

    errors
}

/// Блокирующий гейт PH-S4B-U12 «no mock in prod build»: спека/манифест адаптера,
/// проверка отсутствия mock в prod-сборке и сборка без фичи `dev-mock`.
pub fn validate_no_mock_gate(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "crates/ph_ui_adapter/Cargo.toml",
        "crates/ph_ui_adapter/src/bin/check_no_mock_in_prod.rs",
        "crates/ph_ui_adapter/src/bin/gen_adapter_spec.rs",
        "crates/ph_ui_adapter/src/dev_mock.rs",
        "docs/SPEC/ui-adapter-v0.md",
        "docs/SPEC/ui-adapter-fixtures.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта data-adapter: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "generated-files-check:") else {
        errors.push("нет джобы generated-files-check (гейты PH-S4B-U12)".to_owned());
        return errors;
    };
    for required in [
        "cargo run -p ph_ui_adapter --bin gen_adapter_spec",
        "cargo run -p ph_ui_adapter --bin gen_adapter_spec -- --check",
        "cargo run -p ph_ui_adapter --bin check_no_mock_in_prod",
        "cargo check -p ph_ui_adapter --release",
        "docs/SPEC/ui-adapter-v0.md",
        "docs/SPEC/ui-adapter-fixtures.json",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "generated-files-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("generated-files-check не должен быть advisory (PH-S4B-U12)".to_owned());
    }

    errors
}

/// Блокирующие гейты слоя интерактивности PH-S4B-U08: кодген/сверка палитры, hotkey-слоя,
/// live-подписок, спеки и манифеста фикстур, линт литеральных цветов.
pub fn validate_interactivity_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "crates/ph_ui_interactivity/src/lib.rs",
        "tools/design/interactivity/palette.css",
        "tools/design/interactivity/palette.js",
        "tools/design/interactivity/live.js",
        "tools/design/interactivity/interactivity.html",
        "tools/design/interactivity/interactivity-states.html",
        "docs/SPEC/ui-interactivity-v0.md",
        "docs/SPEC/ui-interactivity-fixtures.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта слоя интерактивности: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "generated-files-check:") else {
        errors.push("нет джобы generated-files-check (гейты PH-S4B-U08)".to_owned());
        return errors;
    };
    for required in [
        "cargo run -p ph_ui_interactivity --bin gen_interactivity",
        "cargo run -p ph_ui_interactivity --bin gen_interactivity -- --check",
        "cargo run -p ph_design --bin check_color_literals",
        "tools/design/interactivity/palette.css",
        "tools/design/interactivity/palette.js",
        "tools/design/interactivity/live.js",
        "tools/design/interactivity/interactivity.html",
        "tools/design/interactivity/interactivity-states.html",
        "docs/SPEC/ui-interactivity-v0.md",
        "docs/SPEC/ui-interactivity-fixtures.json",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "generated-files-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("generated-files-check не должен быть advisory (PH-S4B-U08)".to_owned());
    }

    errors
}

/// Блокирующие гейты i18n PH-S4B-U09: 18 файлов локалей, форматтер, векторы,
/// паритет/глоссарий и линт хардкода в отдельной джобе.
pub fn validate_i18n_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for locale in ["en", "ru", "zh"] {
        for file in [
            "explorer",
            "agent-console",
            "wallet",
            "network-health",
            "ui",
            "network",
        ] {
            let relative = format!("tools/design/i18n/{locale}/{file}.toml");
            if !root.join(&relative).is_file() {
                errors.push(format!("нет файла локали: {relative}"));
            }
        }
    }
    for path in [
        "docs/SPEC/ui-i18n-v1.md",
        "tools/design/i18n/format.js",
        "docs/SPEC/vectors/ui-i18n-format.json",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта i18n: {path}"));
        }
    }
    let Some(job) = job_slice(workflow, "i18n-parity-check:") else {
        errors.push("нет джобы i18n-parity-check (блокирующий гейт PH-S4B-U09)".to_owned());
        return errors;
    };
    for required in [
        "runs-on: ubuntu-latest",
        "dtolnay/rust-toolchain@1.97.1",
        "Swatinem/rust-cache@v2",
        "cargo test -p ph_i18n",
        "cargo run -p ph_i18n -- --check",
        "cargo run -p ph_i18n --bin check_i18n_parity",
        "cargo run -p ph_i18n --bin check_i18n_hardcode",
    ] {
        if !job.contains(required) {
            errors.push(format!(
                "i18n-parity-check: нет обязательной строки: {required}"
            ));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("i18n-parity-check не должен быть advisory (PH-S4B-U09)".to_owned());
    }
    if let Some(generated) = job_slice(workflow, "generated-files-check:") {
        for required in [
            "cargo run -p ph_i18n --bin check_i18n_hardcode",
            "docs/SPEC/ui-i18n-v1.md",
            "tools/design/i18n/format.js",
            "docs/SPEC/vectors/ui-i18n-format.json",
        ] {
            if !generated.contains(required) {
                errors.push(format!(
                    "generated-files-check: нет обязательной строки: {required}"
                ));
            }
        }
    }

    errors
}

/// Блокирующие QA-гейты PH-S4B-S10: axe-core (WCAG AA), Lighthouse ≥ 90/90,
/// screenshot-diff и honesty (AI-8/V-UI-02) в эталонной джобе `ui-qa-gates`,
/// плюс сверка сгенерированных конфигурации и отчёта в `generated-files-check`.
pub fn validate_qa_gates(root: &Path, workflow: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for path in [
        "tools/qa/package.json",
        "tools/qa/package-lock.json",
        "tools/qa/qa-config.json",
        "tools/qa/run-qa.mjs",
        "tools/qa/server.mjs",
        "docs/SPEC/ui-qa-baseline.md",
        "docs/SPEC/ui-qa-report.md",
    ] {
        if !root.join(path).is_file() {
            errors.push(format!("нет артефакта QA-контура: {path}"));
        }
    }

    let Some(job) = job_slice(workflow, QA_JOB_MARKER) else {
        errors.push("нет джобы ui-qa-gates (блокирующий гейт PH-S4B-S10)".to_owned());
        return errors;
    };
    for required in [
        "runs-on: ubuntu-latest",
        "dtolnay/rust-toolchain@1.97.1",
        "actions/setup-node@v4",
        "node-version: 22.19.0",
        "npm ci",
        "npx playwright install --with-deps chromium",
        "node tools/qa/run-qa.mjs",
        "cargo run -p ph_ui_adapter --bin check_no_mock_in_prod",
        "cargo check -p ph_ui_adapter --release",
        "cargo run -p ph_i18n --bin check_i18n_parity",
        "cargo run -p ph_i18n --bin check_i18n_hardcode",
        "cargo run -p ph_ui_qa --bin check_qa_results",
        "cargo run -p ph_ui_qa --bin gen_qa_report",
        "actions/upload-artifact@v4",
        "docs/SPEC/qa-baselines",
        "docs/SPEC/qa-results/latest.json",
        "docs/SPEC/ui-qa-report.md",
    ] {
        if !job.contains(required) {
            errors.push(format!("ui-qa-gates: нет обязательной строки: {required}"));
        }
    }
    if job.contains("continue-on-error: true") {
        errors.push("ui-qa-gates не должен быть advisory (PH-S4B-S10)".to_owned());
    }

    if let Some(generated) = job_slice(workflow, "generated-files-check:") {
        for required in [
            "cargo run -p ph_ui_qa --bin gen_qa_config -- --check",
            "cargo run -p ph_ui_qa --bin gen_qa_report -- --check",
            "tools/qa/qa-config.json",
            "docs/SPEC/ui-qa-report.md",
            "cargo run -p ph_ui_adapter --bin check_no_mock_in_prod",
        ] {
            if !generated.contains(required) {
                errors.push(format!(
                    "generated-files-check: нет обязательной строки: {required}"
                ));
            }
        }
    }

    errors
}

#![allow(dead_code)]

mod fixtures;

use std::collections::BTreeSet;

use ph_dna::{
    golden::{check_vectors, GoldenVectors},
    lint_module, DnaLintError, DnaLintPolicy, RuntimePolicy,
};

const VECTORS_JSON: &[u8] = include_bytes!("../../../docs/SPEC/vectors/dna-determinism-lint.json");

#[test]
fn committed_vectors_match_deterministic_builder() {
    let parsed: GoldenVectors = serde_json::from_slice(VECTORS_JSON).unwrap();
    let generated = fixtures::build_fixtures();
    assert_eq!(parsed.format, "PH dna-determinism-lint-v1");
    assert_eq!(parsed.format_version, 1);
    assert_eq!(parsed.vectors.len(), generated.len());
    for (vector, fixture) in parsed.vectors.iter().zip(generated.iter()) {
        assert_eq!(vector.name, fixture.name);
        assert_eq!(vector.wasm_hex, fixture.wasm_hex);
        assert_eq!(vector.auxiliary_exports, fixture.auxiliary_exports);
        assert_eq!(vector.expect, fixture.expect);
        assert_eq!(vector.error_variant.as_deref(), fixture.error_variant);
        assert_eq!(vector.runtime_check.as_deref(), fixture.runtime_check);
    }
}

#[test]
fn golden_verdicts() {
    let report = check_vectors(VECTORS_JSON).unwrap();
    assert_eq!(report.len(), 10);
}

#[test]
fn all_error_variants_covered() {
    let parsed: GoldenVectors = serde_json::from_slice(VECTORS_JSON).unwrap();
    let mut variants: BTreeSet<&str> = parsed
        .vectors
        .iter()
        .filter_map(|vector| vector.error_variant.as_deref())
        .collect();
    let bad_policy = DnaLintPolicy {
        schema_version: 99,
        ..DnaLintPolicy::default()
    };
    variants.insert(lint_module(&[], &bad_policy).unwrap_err().variant_name());
    let start_module = fixtures::concat(&[
        fixtures::type_section(&[(&[], &[])]),
        fixtures::function_section(&[0]),
        fixtures::export_section(&[("validate_ok", 0)]),
        fixtures::section(8, &[0x00]),
        fixtures::code_section(&[&[0x0b]]),
    ]);
    let runtime_error = match RuntimePolicy::instantiate(&start_module, &DnaLintPolicy::default()) {
        Err(error) => error,
        Ok(_) => panic!("start section must be rejected"),
    };
    variants.insert(runtime_error.variant_name());

    for expected in [
        "MalformedWasm",
        "FloatInstruction",
        "DisallowedImport",
        "InvalidPolicy",
        "RuntimePolicyViolation",
    ] {
        assert!(variants.contains(expected), "uncovered variant {expected}");
    }
}

#[test]
fn arbitrary_bytes_never_panic() {
    let parsed: GoldenVectors = serde_json::from_slice(VECTORS_JSON).unwrap();
    let sample = fixtures::unhex(&parsed.vectors[0].wasm_hex).unwrap();
    let policy = DnaLintPolicy::default();
    for cut in 0..sample.len() {
        let _ = lint_module(&sample[..cut], &policy);
    }
    for byte in [0x00u8, 0x43, 0x92, 0xff] {
        let _ = lint_module(&[byte; 64], &policy);
    }
    assert!(lint_module(&sample, &policy).is_ok());
}

#[test]
fn wasmi_policy_rejects_float_and_start_section() {
    let float_bytes = fixtures::unhex(&fixtures::build_fixtures()[1].wasm_hex).unwrap();
    assert!(RuntimePolicy::validate(&float_bytes).is_err());

    let start_module = fixtures::concat(&[
        fixtures::type_section(&[(&[], &[])]),
        fixtures::function_section(&[0]),
        fixtures::export_section(&[("validate_ok", 0)]),
        fixtures::section(8, &[0x00]),
        fixtures::code_section(&[&[0x0b]]),
    ]);
    assert!(lint_module(&start_module, &DnaLintPolicy::default()).is_ok());
    let runtime_error = match RuntimePolicy::instantiate(&start_module, &DnaLintPolicy::default()) {
        Err(error) => error,
        Ok(_) => panic!("start section must be rejected"),
    };
    assert_eq!(
        runtime_error.variant_name(),
        DnaLintError::RuntimePolicyViolation {
            reason: String::new()
        }
        .variant_name()
    );
}

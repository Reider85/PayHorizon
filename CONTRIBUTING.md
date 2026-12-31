# Contributing to PayHorizon

Thanks for helping make PayHorizon better. This document is the single source of truth for how contributions are made here: environment setup, workflow, commit conventions, review bar, and the rules that keep the wire format deterministic and canonical.

---

## Table of contents

1. [Ways to contribute](#ways-to-contribute)
2. [Read this first](#read-this-first)
3. [Development setup](#development-setup)
4. [Workflow](#workflow)
5. [Commit conventions](#commit-conventions)
6. [Checks before you push](#checks-before-you-push)
7. [Code style](#code-style)
8. [Determinism rules](#determinism-rules)
9. [Consensus and protocol changes](#consensus-and-protocol-changes)
10. [Pull request checklist](#pull-request-checklist)
11. [Security](#security)
12. [License](#license)

---

## Ways to contribute

- **Bug reports and feature requests** — open a GitHub issue. Include Rust version, OS, and reproduction steps for bugs.
- **Pull requests** — see the workflow and checklist below.
- **Security vulnerabilities** — do **not** open a public issue. Follow [`SECURITY.md`](SECURITY.md) and use GitHub private vulnerability reporting.
- **Spec reviews** — critiques of [`analytics/ARCHITECT.md`](analytics/ARCHITECT.md) and the ADRs are explicitly welcome; the security and liveness numbers only get better by being attacked.

---

## Read this first

| Document | Why |
|----------|-----|
| [`analytics/ARCHITECT.md`](analytics/ARCHITECT.md) | Target architecture v2.1: Horizon Consensus, crypto contour, economics |
| [`analytics/ROADMAP.md`](analytics/ROADMAP.md) / [`analytics/BACKLOG.md`](analytics/BACKLOG.md) | Stage plan and backlog |
| [`docs/ADR/`](docs/ADR/) | All accepted architectural decisions (PH-0001 – PH-0009) |
| [`docs/SPEC/wire-format-v1.md`](docs/SPEC/wire-format-v1.md) | The canonical wire format; the source of truth for `ph_chain` |
| [`SECURITY.md`](SECURITY.md) | Reporting policy and scope |

**Rule of thumb:** if your change touches architecture, consensus, cryptography, or the wire format, there must be an ADR — either an existing one you follow, or a new one you propose *before* the code.

---

## Development setup

**Prerequisites:** stable Rust 1.70+ (Linux, macOS, Windows).

```bash
git clone https://github.com/Reider85/PayHorizon.git
cd PayHorizon
cargo check
cargo test --workspace
```

The only runtime dependency of `ph_chain` is `sha2`; dev-dependencies are `hex`, `serde`, `serde_json`. There is no database, no network stack, and no async runtime — the crate is deliberately small and auditable.

---

## Workflow


1. **Fork** and create a feature branch off `main`.
2. **Decide the artifact class:**
   - Architecture / consensus / crypto change → **ADR first** (`docs/ADR/`; accepted ADRs are immutable — they are superseded, never edited).
   - Protocol-level change (wire format, committee rules, finality) → **PHIP** (PayHorizon Improvement Proposal) with an activation epoch; no silent rule changes, ever.
   - Bug fix → reference the issue id if one exists.
3. **Write code** following the style and determinism rules below.
4. **Run checks** (see next section) — all green before pushing.
5. **Open a PR** against `main` with: motivation, design summary, ADR/PHIP references, and test evidence (commands you ran + results).
6. **Respond to review** — each review round should be a new commit or a clearly described force-push (state it in the PR).

### Documentation updates

`README.md`, `CONTRIBUTING.md`, and `SECURITY.md` are updated **only in the same commit as the artifact they describe**. Non-locally-verifiable facts must be marked as "not verified locally + why", never silently omitted.

---

## Commit conventions

**Format:** `[<stage-id>] <area>: <summary>`

```
[PH-S0-S04] wire: forbid trailing garbage in PHX1 decode
[PH-S0-S03] tests: pin witness overhead SLO (284 <= 300)
docs: link SECURITY.md from README
```

- `<stage-id>` is the stage id from `analytics/ROADMAP.md` (`[PH-S0-S01]`..`[PH-S0-S04]`, …), or no id for docs/chore commits.
- **One logical change = one commit.** Do not mix an ADR, unrelated refactors, and a feature in one commit.

### Releases and versioning

Every green push to `main` automatically gets an annotated SemVer tag and a GitHub Release
(`.github/workflows/release.yml`, triggered after the `CI` workflow succeeds). The version bump is
derived from Conventional Commit prefixes in the commits since the last `v*` tag (the first release
is `v0.1.0`):

- `BREAKING CHANGE:` / `BREAKING-CHANGE:` footer or `!` before `:` (e.g. `feat!:`) → **minor** while
  the major version is `0.x`, **major** from `1.0.0`;
- `feat:` / `feat(scope):` → **minor**;
- anything else (`fix:`, `docs:`, `ci:`, `chore:`, `metrics:`, ...) → **patch**.

Releases are created with auto-generated notes and source archives only; crate versions in
`Cargo.toml` are not rewritten by the release workflow.

---

## Checks before you push

Run exactly these:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --workspace
```

A PR that changes encoding behavior must also regenerate the golden vectors and show the diff:

```bash
cargo run -p ph_chain --example gen_vectors
git diff docs/SPEC/vectors/wire-format-v1.json
```

If the golden bytes change, the spec [`docs/SPEC/wire-format-v1.md`](docs/SPEC/wire-format-v1.md) and the vector file must change **in the same commit**, and the PR must say why the change is not a hard-fork risk.

---

## Code style


- **Rust edition 2021.** Format with `cargo fmt`; no style debates in review.
- **`#![forbid(unsafe_code)]` stays.** The whole crate is safe Rust; this is non-negotiable.
- **No comments unless explaining *why*** (trade-offs, deviation from the spec, invariant rationale). Code should be self-documenting.
- **Minimize dependencies.** New dependencies must be MIT/Apache-2.0 and actively maintained; anything on the encode/decode/validation path must be justified in the PR.
- **Errors:** explicit `WireError` variants for every rejection reason — never a bare `panic!` in decode paths; unknown/future fields are skipped per the spec, malformed *known* fields are errors.

---

## Determinism rules

The wire format must be byte-identical for all implementations. Every change must satisfy:

1. **No floats, no wall clock, no randomness** in encoding, decoding, tx-id computation, or validation. Time enters only through explicit fields (`beacon_round`).
2. **No map-order dependence** — iteration order must never affect output bytes.
3. **Fixed-width, big-endian encodings** for integers, so lexicographic order equals numeric order.
4. **Canonical round-trip:** `decode(encode(x)) == x`, and rejected inputs are rejected for a stated reason.
5. **Reproducibility:** the golden vectors in `docs/SPEC/vectors/wire-format-v1.json` pin the exact bytes; any intentional change is a PHIP.

Violations of these rules are review-blocking.

---

## Consensus and protocol changes

- The **spec is the truth**; `ph_chain` is its reference implementation. Where they disagree, the PR resolves the disagreement explicitly — either fix the code, or fix the spec with an ADR/PHIP in the same commit.
- **Wire compatibility:** unknown extension tags are skipped, never rejected; changing canonical bytes of an existing message type is a hard fork.
- **Test vectors use dummy keys only** — never put live keys into vectors, examples, or docs.

---

## Pull request checklist

Reviewers run this:

```
[ ] Safe Rust only (#![forbid(unsafe_code)] untouched)
[ ] Determinism rules satisfied (no floats / wall clock / randomness / map order)
[ ] Golden vectors regenerated in the same commit as any byte change
[ ] ADR for architectural decisions, PHIP for protocol changes
[ ] Decode paths reject with explicit WireError variants (no panics)
[ ] Overhead SLO not regressed (witness overhead <= 300 bytes per tx)
[ ] New behavior has a test; fixed bug has a regression test
[ ] cargo fmt / clippy -D warnings / test --workspace green locally
[ ] Docs updated in the same commit as the artifact, or not at all
```

---

## Security

- **No secrets in code, examples, or test vectors.** The golden vectors use dummy keys only.
- **Report vulnerabilities privately** per [`SECURITY.md`](SECURITY.md) — use GitHub private vulnerability reporting; do not open a public issue.

---

## License

By contributing, you agree your contributions are licensed under the **Apache License, Version 2.0** (see [`LICENSE`](LICENSE)).

---

## Questions

Open a GitHub issue for design discussion. For anything security-sensitive, use the private channel in [`SECURITY.md`](SECURITY.md).

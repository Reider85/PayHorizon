# PayHorizon — Implementation Guide

[![CI](https://github.com/Reider85/PayHorizon/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Reider85/PayHorizon/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](../LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.97.1-DEA584?logo=rust&logoColor=white)](../rust-toolchain.toml)
[![Spec](https://img.shields.io/badge/spec-v2.1-blueviolet)](ARCHITECT.md)
[![Stage](https://img.shields.io/badge/stage-0--1%20implemented-2EA44F)](#status-at-a-glance)
[![UI](https://img.shields.io/badge/UI-static%20prototype%20%7C%20WCAG%20AA%20gates-9CF)](#stage-4b-ui-foundation-and-prototype)
[![Workspace](https://img.shields.io/badge/workspace-18%20crates-1F6FEB)](#workspace-map)
[![Tests](https://img.shields.io/badge/tests-309%20passing-brightgreen)](#engineering-tests-and-ci)
[![Honesty](https://img.shields.io/badge/honesty-no%20mock%20in%20prod%20%7C%20provenance-2EA44F)](#data-states-i18n-and-adapter)
[![Agent-first design](https://img.shields.io/badge/agent--first%20design-MCP%20%7C%20ACP%20%7C%20A2A-6F42C1)](#what-is-not-implemented-yet)
[![Status](https://img.shields.io/badge/status-testnet--only%20%7C%20no%20live%20network-FFB347)](#status-at-a-glance)
[![Demo](https://img.shields.io/badge/demo-UI%20walkthrough%20GIF-FF69B4)](../asset/demo.gif)
[![Overview](https://img.shields.io/badge/docs-short%20overview-1F6FEB)](../README.md)

[![PayHorizon UI prototype walkthrough](../asset/demo.gif)](../asset/demo.gif)

*UI prototype walkthrough (30 s, 1280×800): Explorer, Agent console, Wallet and Network health; dark/light themes, en/ru/zh and command palette. Data tiles read `unavailable` by design — the screens are fixture-driven and no live transport is wired yet.*

> **What is actually built, what is tested, and what is still a specification.**
>
> Verified against the code at commit `c9261df` on 2026-12-30 (Rust 1.97.1, Windows x86_64 local run). The target design lives in [ARCHITECT.md](ARCHITECT.md), [ROADMAP.md](ROADMAP.md) and [BACKLOG.md](BACKLOG.md).
>
> [Short overview](../README.md) · [UI demo](../asset/demo.gif) · [Architecture](ARCHITECT.md) · [Roadmap](ROADMAP.md) · [Backlog](BACKLOG.md)

> **No live network.** PayHorizon is testnet-only by policy and currently has no deployed testnet, node, token or mainnet. Do not send real value to anything claiming to be PayHorizon.

---

## Status at a glance

PayHorizon is an **architecture plus a verified Rust foundation**, not a running blockchain. Stage 0 and Stage 1 are implemented. Stage 4B has a substantive but static UI prototype. The node, network, witness protocol, agent runtime and mainnet do not exist yet.

| Stage | Scope | Status | What exists | What does not exist |
|---|---|---|---|---|
| **0** | Specification and reproducibility | ✅ Done | ADRs 0001–0011 (+ amendments), frozen wire format v1, probability model, threat model, CI contracts | An implementation of the full architecture |
| **1** | L1 crypto, wire format, WASM determinism | ✅ Done | `ph_crypto`, `ph_chain`, `ph_dna`, property tests, fuzz targets, benchmarks | Integration into a consensus or transaction runtime |
| **2** | Data and witness protocol | ⬜ Not started | Specifications only | Source-chain runtime, DHT, witness selection, witness protocol, fallback protocol, dynamic `n` |
| **3** | Countereign and testnet-alpha | ⬜ Not started | Accumulator primitive from Stage 1 | Protocol double-spend enforcement, rotation, snapshot sync, devnet, faucet, explorer backend |
| **4 / 4A** | MCP, ACP, A2A agent layer | ⬜ Not started | ADRs and UI fixture shells | MCP server/tools, ACP lifecycle and escrow, A2A, CLI, indexer, SDK |
| **4B** | UI | 🟡 Partial / static prototype | Design tokens, themes, states, 4 fixture-driven HTML screens, i18n, adapter core, QA harness | Production SPA stack, live transports, real keystore/MCP wiring, first reference-runner QA results |
| **5** | Economics and anchor bridge | ⬜ Not started | Rules appear in UI prototypes only | Bonds/slashing, fee market, BTC/ETH anchors, PHP governance |
| **6** | Hardening | ⬜ Not started | Crypto/wire/DNA property tests and fuzzing | TLA+, external audit, Prometheus exporter, agent fuzzing, UI audit |
| **7** | Mainnet gate | ⬜ Not started | Policy only | Genesis, mainnet, PHP activation decision |

**Snapshot at verification time**

- **18 workspace crates**, Rust 2021, toolchain pinned to 1.97.1; every library crate uses `#![forbid(unsafe_code)]`.
- **~35.6k lines of Rust** (including tests) and **~5.9k lines of prototype HTML/CSS/JS** under `tools/design/`.
- **309 tests passed, 0 failed** with `cargo test --workspace` on the verification run.
- **5 cargo-fuzz targets**, **6 property-test suites**, golden vectors for wire and DNA lint.
- **UI**: 4 screens, 16 data blocks, 7 data states, 3 locales, 191 keys per locale, 76 contrast pairs checked.
- **Network**: none. There is no `ph_node`, `ph_dht`, `ph_consensus`, `ph_econ`, `ph_agent` or `ph_a2a` crate in the workspace.

Counts are a point-in-time snapshot; the commands in [Reproducing the checks](#reproducing-the-checks) refresh them.

---

## How to read this guide

- ✅ **Implemented** — real code in the workspace, with tests or deterministic checks that run today.
- 🟡 **Partial / prototype** — real code with a deliberately limited role: static fixtures, contracts, generators or CI harnesses, not a live runtime.
- ⬜ **Specification only** — recorded in an ADR, a spec or the backlog, with no runtime implementation.

Two distinctions matter throughout:

1. A primitive in `ph_crypto` is **not** a working consensus. Threshold BLS, ECVRF and the accumulator exist as libraries; no committee, witness selection or protocol integrates them yet.
2. A fixture-driven UI screen is **not** a live client. The HTML prototypes render states, sources and rules; the backend indexer, MCP tools and live transports are planned for Stage 4.

---

## Stage 0: specification and reproducibility

Stage 0 is complete as a design and tooling stage: decisions are recorded, the wire format is frozen, and the numerical claims can be reproduced.

| Area | Artefacts | What they provide |
|---|---|---|
| Architecture decisions | [`../docs/ADR/`](../docs/ADR/); [ADR index](../docs/ADR/README.md) | ADRs 0001–0011 cover Horizon Consensus, the crypto contour, degradation modes G1–G10, MCP, ACP, A2A, UI design system, deferred UI stack, key isolation, library choices and WASM DNA determinism |
| Probability model | [`../crates/ph_prob`](../crates/ph_prob), [`tools/prob_model.png`](tools/prob_model.png) | Reproducible hypergeometric estimates for safety and liveness from ARCHITECT §1 |
| Threat model | [`THREAT_MODEL.md`](THREAT_MODEL.md), [`../crates/ph_threat`](../crates/ph_threat) | STRIDE analysis plus protocol, agent and UI threats (V-MCP, V-ACP, V-A2A, V-UI) |
| Wire format | [`../docs/SPEC/wire-format-v1.md`](../docs/SPEC/wire-format-v1.md), [`../docs/SPEC/vectors/`](../docs/SPEC/vectors/) | Frozen v1 transaction and witness layout with golden vectors |
| Engineering contracts | [`../docs/SPEC/ci.md`](../docs/SPEC/ci.md), [`../docs/SPEC/bench-stage1.md`](../docs/SPEC/bench-stage1.md) | CI gates, runner configuration, benchmark protocol and recorded measurements |
| UI contracts | [`../docs/SPEC/ui-screens-v0.md`](../docs/SPEC/ui-screens-v0.md), [`../docs/SPEC/design-system-v0.md`](../docs/SPEC/design-system-v0.md), [`../docs/SPEC/ui-qa-baseline.md`](../docs/SPEC/ui-qa-baseline.md) | Screen/data map, token system, QA gates and honesty rules |

`ph_prob`, `ph_threat` and `ph_ci` are specification and verification tools, not node components. The ADRs describe the target system; only the parts listed in this guide are implemented.

---

## Stage 1: cryptographic core

[`../crates/ph_crypto`](../crates/ph_crypto) implements the L1 primitives from ADR-PH-0002 and the ADR-PH-0010 amendments. It is **not a consensus engine**: there is no committee runtime, gossip, witness selection or transaction state that uses these primitives yet.

| Primitive | What is implemented | Boundary |
|---|---|---|
| **Threshold BLS12-381** | Gennaro-style JF-DKG with Feldman commitments and no trusted dealer, per-share signing, Lagrange interpolation, verification against the committee master key, and aggregate recomputation with a typed `AggregateDiscrepancy` for G8. Committee shapes: 16/11 and 64/43. Aggregate signature: 96 bytes. | The entropy-taking DKG/share paths accept caller-provided seeds; pure aggregate/verify paths are deterministic. No committee lifecycle, networking or slashing. |
| **ECVRF** | RFC 9381 `ECVRF-EDWARDS25519-SHA512-TAI`: proof generation, verification, proof-to-hash output. Input is domain-separated as `PHV1 \|\| tx_id \|\| beacon_round_be`; proof is 80 bytes. | Witness sampling by VRF output is Stage 2 (`PH-S2-N03`). |
| **Signatures and `algId`** | Ed25519 keypairs, sign/verify, `algId` parsing on wire bytes, `SignatureScheme` trait and a `Composite` extension point; unsupported algorithm IDs are rejected with typed errors. | The post-quantum slot is reserved only. No Dilithium/ML-DSA signer exists. |
| **ECC non-membership accumulator** | Canonically sorted `(sender, nonce)` record set; root is a 96-byte threshold BLS attestation over a domain-separated message. `prove_non_membership` / `verify_non_membership` reject duplicate spends with typed errors. Slice roots and an `AccumulatorCheckpoint` (Merkle root of slice roots + threshold BLS attestation) are included. Proof size is constant in record count, verification is O(1) in record count and O(t) in committee threshold. | Not wired into spending or transaction validation. Witness-set rotation, batch integration and snapshot sync are Stage 3. |
| **Beacon primitives** | Local drand verification for Pedersen BLS chained/unchained rounds through `blst`; returns `sha256(signature)` as round randomness. `select_beacon` chooses `Drand` only when a caller-supplied health snapshot is available, verified and within the caller's latency SLO, otherwise `FallbackG1`. | No drand polling loop, chain-info discovery, SLO monitor or threshold commit-reveal fallback beacon implementation. |

**Tests and tooling**

- Unit, golden-vector and error tests cover all five areas, including wire codec compatibility (`codec_compatibility.rs`) and G8 aggregate recomputation.
- Property suites cover threshold BLS, VRF, signatures, accumulator, base BLS and beacon (`crates/ph_crypto/tests/*_properties.rs`); regression seeds live in `crates/ph_crypto/regressions/`.
- Five cargo-fuzz targets in [`../fuzz/fuzz_targets/`](../fuzz/fuzz_targets) cover transaction/witness deserialization, `algId` parsing, VRF proof parsing, accumulator proof parsing and G8 recompute. CI builds them and performs a bounded 60-second run per target with seeded corpora.

**Recorded reference-runner measurements** from [`../docs/SPEC/bench-stage1-ci.json`](../docs/SPEC/bench-stage1-ci.json) (`windows-latest`, MSVC, Rust 1.97.1):

| Operation | Recorded median | SLO / target |
|---|---:|---|
| Threshold aggregate verify, n=64 / t=43 | 1.1513 ms | ~1–2 ms (ARCHITECT §1) |
| ECVRF verify, 80-byte proof | 0.1854 ms | < 1 ms |
| Non-membership verify, n=16 / t=11 | 1.5106 ms | within the ≤ 5 ms validation budget |
| Non-membership verify, n=64 / t=43 | 2.6587 ms | within the ≤ 5 ms validation budget |

These are recorded CI measurements, not a guarantee for every machine. The bench protocol, GNU-runner caveats and reproduction commands are documented in [`../docs/SPEC/bench-stage1.md`](../docs/SPEC/bench-stage1.md).

---

## Stage 1: canonical wire format

[`../crates/ph_chain`](../crates/ph_chain) implements the frozen v1 wire layer: canonical transactions (`PHX1`), witness confirmations (`PHW1`) and the validator-side nonce model used by the vectors.

- **Deterministic by construction.** Fixed domain tags, big-endian integers, bounded payloads and no floats, wall-clock values or map-order dependence. The spec is [`../docs/SPEC/wire-format-v1.md`](../docs/SPEC/wire-format-v1.md).
- **Golden vectors.** [`../docs/SPEC/vectors/wire-format-v1.json`](../docs/SPEC/vectors/wire-format-v1.json) pins encoding, replay and overhead cases; regenerate with `cargo run -p ph_chain --example gen_vectors`.
- **Nonce model, not consensus state.** `NonceLedger` classifies transactions per sender as `Accepted`, `Replay`, `DoubleSpend` or `StaleNonce`. It is an in-memory model for the test vectors, not replicated chain state.
- **Replay and double-spend cases are encoded and tested here**, but the network-level enforcement mechanism is the accumulator integrated by the witness protocol (Stage 3).

**Scope limit:** despite the historical crate description, `ph_chain` contains the wire layer only. There is **no source-chain runtime** — no storage, linearity checks, equivocation proof, snapshot or replication. That is Stage 2 (`PH-S2-D01`, Planned).

---

## Stage 1: deterministic WASM DNA

[`../crates/ph_dna`](../crates/ph_dna) provides two layers of WASM determinism policy from ADR-PH-0011:

1. **Static, fail-closed lint** using `wasmparser`: rejects floating-point types and instructions, SIMD and other forbidden opcode families, and any import outside an explicit allowlist. The policy model (`DnaLintPolicy`, `HostImport`, `HostType`) and error types are implemented.
2. **Runtime policy** using `wasmi` with `deterministic` features: floats disabled, optional WASM proposals disabled, no start function, mutable globals disabled, fuel metering, bounded stack height/recursion depth and a closed linker that registers only allowlisted imports with exact signatures.

Golden lint vectors are in [`../docs/SPEC/vectors/dna-determinism-lint.json`](../docs/SPEC/vectors/dna-determinism-lint.json); the `dna_lint` CLI can check them with `cargo run -p ph_dna --bin dna_lint -- --check docs/SPEC/vectors/dna-determinism-lint.json`. The lint algorithm and policy are described in [`../docs/SPEC/dna-determinism-lint.md`](../docs/SPEC/dna-determinism-lint.md).

**Scope limit:** allowlisted host functions are deterministic guard stubs that return “implementation pending Stage 2” — they are not real crypto or storage calls. No DNA validator is called from transactions, and no consensus runtime exists. The crate delivers the determinism boundary, not an executable application runtime.

---

## Stage 4B: UI foundation and prototype

Stage 4B items U01–U09, U12 and S10 are implemented as a **stack-independent UI foundation**. U11 — selecting and building the production rendering stack under ADR-PH-0008 — is still Planned. Treat the HTML pages as executable design prototypes, not a production SPA or a live client.

### Design system and accessibility gates

- [`../tools/design/tokens.toml`](../tools/design/tokens.toml) v1 is the single source for colour, typography, spacing, radius, motion, z-index, breakpoints, data-state tokens and contrast pairs.
- Codegen produces [`../tools/design/tokens.css`](../tools/design/tokens.css) and [`../tools/design/tokens.rs`](../tools/design/tokens.rs); generated-files CI checks for drift.
- Dark-first + light themes through `[data-theme]`, with an early bootstrap to avoid a flash of the wrong theme, `localStorage` persistence and `prefers-color-scheme` fallback.
- The `check_contrast` gate validates **76 colour pairs** against WCAG AA (≥ 4.5:1). On the verification run all 76 passed, with a minimum of **4.88:1**. The `check_color_literals` lint forbids literal colours outside generated tokens.
- Palette values and some metric names are proposals where the architecture deliberately has no numbers; they remain labelled as proposals in specs and fixtures.

See [`../docs/SPEC/design-system-v0.md`](../docs/SPEC/design-system-v0.md), [`../docs/SPEC/design-theme-v1.md`](../docs/SPEC/design-theme-v1.md) and [`../docs/SPEC/design-contrast-report.md`](../docs/SPEC/design-contrast-report.md).

### Screens and interactions

There are **4 static HTML screens** covering **16 data blocks**, each with deterministic fixtures and selectable states:

| Screen | Blocks shown | What the prototype demonstrates | Status of the data |
|---|---|---|---|
| **Explorer** | DHT map, source-chain browser, witness rounds, BTC/ETH anchors, transaction/agent detail | DHT zoom/pan and `/16` filter, source-chain drill-down, witness and anchor panels, hash links, all 6 failure states | Fixtures only; no DHT, source chain, witness proof or anchor index |
| **Agent console** | ACP inspector, A2A delegation graph, escrow timeline, MCP playground | ACP lifecycle with typed rejects, delegation DAG with filters, depth limit and drill-down to an escrow txid, escrow timeline, MCP response/signature shape | Fixtures only; no ACP, A2A or MCP runtime |
| **Wallet** | Balances, witness-fee report, agent keys | Committee classes 16/11 and 64/43, fee split 50/30/20, `unwitnessed` fee refund, `submit_tx` error paths, compile-time keystore scope split | No real wallet, balances, key storage or signing service |
| **Network health** | VRF histograms, first-attempt threshold rate, anchor lag, `/16` slot concentration | Chart layouts with table alternatives and alert rules from the specs | No metrics are collected; values are absent by default |

All four share the dark/light switcher, en/ru/zh language switcher and state selector. A separate interactivity prototype at [`../tools/design/interactivity/interactivity.html`](../tools/design/interactivity/interactivity.html) demonstrates the command palette, focus management, keyboard shortcuts, skip links and live-update/reconnect simulation (500 → 30000 ms backoff) without wall-clock dependence.

Open [`../tools/design/explorer/explorer.html`](../tools/design/explorer/explorer.html) directly in a browser, or use the other screens in `tools/design/{agent-console,wallet,network-health}/`. Append `?theme=light&lang=ru` (or `lang=zh`) to inspect other themes/locales. The state catalogue is [`../tools/design/states/states-catalog.html`](../tools/design/states/states-catalog.html).

**Honesty in the demo:** with no adapter injected, every data block renders `unavailable` — not zero, not a fake balance. This is why the [demo GIF](../asset/demo.gif) shows unavailable tiles. Fixture values are placeholders such as `<source value>`, always paired with a source.

### Data states, i18n and adapter

- **Seven data states** in [`../crates/ph_ui_states`](../crates/ph_ui_states): `Loading`, `Empty`, `Partial`, `Error`, `Offline`, `Unavailable`, `Ready`. `Unavailable` has no value field at the type level; `ValueWithSource<T>` cannot be constructed without `Provenance` (a `txid`, `round`, `anchor_id`, DHT key or Prometheus metric). See [`../docs/SPEC/ui-states-v0.md`](../docs/SPEC/ui-states-v0.md).
- **i18n** in [`../crates/ph_i18n`](../crates/ph_i18n): 18 TOML files, **191 keys per locale** (`en`, `ru`, `zh`), 3 × 191 parity verified, plus a hardcoded-string lint and deterministic number/date/byte formatter. `check_i18n_parity` reported `191/191` for every locale on the verification run. See [`../docs/SPEC/ui-i18n-v1.md`](../docs/SPEC/ui-i18n-v1.md).
- **Adapter core** in [`../crates/ph_ui_adapter`](../crates/ph_ui_adapter): a typed `DataSource<Query, T>` contract for all 16 blocks; `RealDataSource` accepts an injected MCP/GraphQL/SSE/WebSocket transport and returns `Unavailable` when none is present; `SubscriptionManager` handles event routes, reconnect and offline transitions. Dev mock data exists only behind `#[cfg(feature = "dev-mock")]`, is tagged `mock://`, and cannot be linked into the production build; `check_no_mock_in_prod` passed. See [`../docs/SPEC/ui-adapter-v0.md`](../docs/SPEC/ui-adapter-v0.md).
- **No live transports yet.** The trait boundaries are ready, but the MCP server, GraphQL indexer, SSE/WebSocket endpoints and real keystore are Stage 4 work. The adapter’s “real” path is an injection point, not a connection.

### QA harness: implemented, reference results pending

[`../tools/qa/`](../tools/qa) contains the browser QA harness and [`../tools/qa/qa-config.json`](../tools/qa/qa-config.json) pins the runner and thresholds: axe-core WCAG AA with zero violations, Lighthouse ≥ 90 performance/accessibility, pixelmatch screenshot diffs across screens/themes/states, and honesty DOM checks (unavailable badge, provenance, no private keys). CI job `ui-qa-gates` runs these as a blocking gate on `ubuntu-latest` with Node 22.19 and Playwright Chromium.

As of verification, [`../docs/SPEC/ui-qa-report.md`](../docs/SPEC/ui-qa-report.md) still says **“Awaiting first reference-runner CI run”**. PNG baselines and result JSON are produced by that CI job (bootstrapped on `main` when absent), not invented locally. This guide therefore claims a configured harness, **not** a passed accessibility or performance audit.

### Not part of this prototype

- No production SPA framework, router, shared layout or chosen rendering stack (ADR-PH-0008 amendment, PH-S4B-U11, is Planned).
- No live MCP/GraphQL/SSE/WebSocket data, no signed node responses, no connected indexer, no real wallet/keystore, no on-chain writes.
- The HTML fixtures are self-contained prototypes; they are not the final client.

---

## Engineering, tests and CI

- **Workspace:** 18 crates, Rust 2021 edition, pinned to Rust 1.97.1 in [`../rust-toolchain.toml`](../rust-toolchain.toml). Every library crate starts with `#![forbid(unsafe_code)]`.
- **Tests:** 309 tests passed, 0 failed in the verification run (`cargo test --workspace`, Windows x86_64). Adapter tests also pass with `cargo test -p ph_ui_adapter --features dev-mock`.
- **Property and fuzz coverage:** six property-test suites and five fuzz targets cover the crypto and wire trust boundaries. The agent-stack fuzz targets (`mcp_determinism`, ACP codec, A2A lifecycle) are Stage 6 work and do not exist yet.
- **Generated artefacts:** tokens, screen specs, fixtures, i18n outputs, QA config and UI specs are generated from Rust models or `tokens.toml`; CI fails on drift.
- **CI:** [`.github/workflows/ci.yml`](../.github/workflows/ci.yml) runs on pull requests and pushes to `main`:

| CI job | What it enforces |
|---|---|
| `check` | `fmt`, `clippy -D warnings`, build all targets and workspace tests on Linux x86_64, Linux arm64 and macOS; Windows is present as a non-blocking matrix entry |
| `generated-files-check` | Regenerates tokens/specs/fixtures and runs contrast, colour-literal, i18n, adapter/no-mock and generated-file checks |
| `i18n-parity-check` | en/ru/zh parity, glossary/unavailable honesty checks and hardcoded-string lint |
| `ui-qa-gates` | axe-core, Lighthouse, screenshot-diff and honesty DOM gates on the reference runner |
| `dna-determinism-check` | Golden WASM determinism lint vectors |
| `bench-stage1` | Criterion benchmarks for crypto operations; uploads and publishes recorded medians |
| `fuzz-check` | Builds all fuzz targets with nightly `cargo-fuzz` and runs each for a bounded 60 seconds |

A workflow definition and local passing tests are not proof that the latest remote CI run is green; check the [Actions page](https://github.com/Reider85/PayHorizon/actions/workflows/ci.yml) for current status.

---

## What is not implemented yet

The following is **specification and roadmap, not runtime code**. Work item status is tracked in [`BACKLOG.md`](BACKLOG.md).

| Capability | Status | Current gap |
|---|---|---|
| Running node / network binary | Stage 2, Planned | No node crate, event loop, P2P transport, peer discovery or configuration runtime exists |
| Source chains | Stage 2, Planned | No signed source-chain storage, linearity enforcement, equivocation proofs or replication; `ph_chain` is wire format only |
| DHT | Stage 2, Planned | No Kademlia routing, `/16` bucket limits, redundancy policies or record replication |
| Witness selection and protocol | Stage 2, Planned | ECVRF primitive exists, but no beacon-driven selection, committee assembly, witness rounds, retries, `unwitnessed` state or fee refunds |
| Fallback beacon | Stage 2, Planned | Local drand verification and a source-selection helper exist; no live beacon client or threshold commit-reveal beacon network |
| Dynamic committee size | Stage 2, Planned | Formula is specified; no epoch/network-size mechanism exists |
| Countereign in protocol and testnet-alpha | Stage 3, Planned | Accumulator is a library only; no transaction-level non-membership enforcement, witness rotation, batch operation, snapshot sync, devnet, faucet or explorer backend |
| Agent layer (MCP / ACP / A2A) | Stage 4 / 4A, Planned | No MCP server/tools/resources/subscriptions, ACP wire protocol or persisted lifecycle, escrow transactions, replay protection at protocol level, A2A discovery/delegation/reputation, CLI, indexer or SDK |
| Key isolation runtime | Stage 4, Planned | Compile-time keystore scope types and a compile-fail doctest exist in the wallet UI crate; real keystore, session keys and signing service do not |
| Production UI | Stage 4B U11, Planned | Rendering stack undecided; no SPA, layout/router, live transports, signed MCP responses or real QA reference results |
| Economics and bridge | Stage 5, Planned | No bonds/slashing, fee market, BTC OP_RETURN / ETH calldata anchors, light-client bridge or PHP governance |
| Hardening and mainnet | Stage 6 / 7, Planned | No TLA+ model, external audit, Prometheus monitoring, UI audit, mainnet genesis or activation process |

**Primitive vs product — do not confuse these pairs:**

- threshold BLS in `ph_crypto` ↔ a running committee or consensus;
- ECVRF proofs ↔ VRF-based witness selection;
- accumulator proofs ↔ protocol-level double-spend rejection;
- `ph_chain` serialization and `NonceLedger` ↔ a source-chain runtime or mempool;
- DNA lint and runtime policy ↔ live WASM DNA execution and host functions;
- UI fixtures, adapter traits and keystore scopes ↔ a live indexer, MCP client, wallet or signing service.

---

## Reproducing the checks

Run from the repository root with the pinned Rust toolchain:

```bash
# Full workspace suite (309 tests at the verified commit)
cargo test --workspace

# Adapter tests with dev-only mock data enabled
cargo test -p ph_ui_adapter --features dev-mock

# Formatting and lint gates used by CI
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# Deterministic gates verified for this guide
cargo run -p ph_design --bin check_contrast
cargo run -p ph_i18n --bin check_i18n_parity
cargo run -p ph_ui_adapter --bin check_no_mock_in_prod
cargo run -p ph_dna --bin dna_lint -- --check docs/SPEC/vectors/dna-determinism-lint.json

# Regenerate the frozen wire-format golden vectors
cargo run -p ph_chain --example gen_vectors
```

**Inspect the UI without a backend:** open `tools/design/explorer/explorer.html` in a browser; the other prototypes are `tools/design/agent-console/agent-console.html`, `tools/design/wallet/wallet.html`, `tools/design/network-health/network-health.html` and `tools/design/interactivity/interactivity.html`. Add `?theme=light&lang=ru` to test the light theme and Russian locale.

**CI-only reference checks:** the browser QA results, benchmark publication and full fuzz runs are executed by GitHub Actions; their local configuration and commands are documented in [`../docs/SPEC/ui-qa-baseline.md`](../docs/SPEC/ui-qa-baseline.md), [`../docs/SPEC/bench-stage1.md`](../docs/SPEC/bench-stage1.md) and [`../docs/SPEC/ci.md`](../docs/SPEC/ci.md).

---

## Workspace map

| Crate | Role | Status |
|---|---|---|
| [`ph_crypto`](../crates/ph_crypto) | Threshold BLS, ECVRF, Ed25519/`algId`, ECC accumulator, drand verification | ✅ Stage 1 |
| [`ph_chain`](../crates/ph_chain) | Canonical `PHX1`/`PHW1` wire format, nonce ledger model, vectors | ✅ Stage 0/1 |
| [`ph_dna`](../crates/ph_dna) | WASM determinism lint and `wasmi` runtime policy | ✅ Stage 1 |
| [`ph_prob`](../crates/ph_prob) | Reproducible probability estimates and chart data | ✅ Stage 0 tooling |
| [`ph_threat`](../crates/ph_threat) | Threat-model data and generator | ✅ Stage 0 tooling |
| [`ph_ci`](../crates/ph_ci) | CI workflow/gate validation | ✅ Stage 0 tooling |
| [`ph_design`](../crates/ph_design) | Design tokens parser, CSS/Rust codegen, contrast and colour-literal checks | ✅ Stage 0/4B |
| [`ph_ui_screens`](../crates/ph_ui_screens) | Typed map of 4 screens, 16 blocks, sources, events and commands | ✅ Stage 0 model |
| [`ph_i18n`](../crates/ph_i18n) | en/ru/zh catalogues, formatter, parity and hardcode lint | ✅ Stage 0/4B |
| [`ph_ui_states`](../crates/ph_ui_states) | `DataState`, `Provenance`, unavailable badges, state catalogue | ✅ Stage 4B |
| [`ph_ui_explorer`](../crates/ph_ui_explorer) | Explorer model, fixture generator and static HTML screen | 🟡 Prototype |
| [`ph_ui_agent_console`](../crates/ph_ui_agent_console) | Agent console model, DAG validation, fixture generator and static HTML screen | 🟡 Prototype |
| [`ph_ui_wallet`](../crates/ph_ui_wallet) | Wallet model, keystore scope split, fixture generator and static HTML screen | 🟡 Prototype |
| [`ph_ui_network_health`](../crates/ph_ui_network_health) | Network health model, fixture generator and static HTML screen | 🟡 Prototype |
| [`ph_ui_interactivity`](../crates/ph_ui_interactivity) | Command palette, focus manager, keyboard layer and live-update simulation | 🟡 Prototype |
| [`ph_ui_adapter`](../crates/ph_ui_adapter) | Transport-agnostic data adapter, subscriptions, dev-mock, no-mock gate | 🟡 Contracts + mock; no live transports |
| [`ph_ui_stack`](../crates/ph_ui_stack) | Criteria matrix for the deferred rendering-stack ADR | ✅ Stage 0 tooling |
| [`ph_ui_qa`](../crates/ph_ui_qa) | QA baseline, runner config, result validation and report generator | ✅ Harness; reference results pending |

**Not present as crates:** `ph_node`, `ph_dht`, `ph_consensus`, `ph_econ`, `ph_agent`, `ph_a2a`, `ph_explorer`, `ph_indexer`, `ph_faucet`, `ph_cli`, `ph_wallet` and SDK crates from [ARCHITECT.md](ARCHITECT.md) §4.

---

## Roadmap

- **Done:** Stage 0 and Stage 1; Stage 4B stack-independent foundation.
- **Next on the critical path:** Stage 2 — source-chain runtime, DHT, VRF witness selection, witness protocol, fallback beacon and dynamic `n`. This is what turns the crypto primitives and wire format into a testable protocol.
- **Then:** Stage 3 (countereign integration and testnet-alpha), Stage 5 (bonds/slashing, fee market, anchors, PHP), Stage 6 (formal methods, audit, monitoring) and Stage 7 (mainnet gate).
- **Agent layer and production UI:** Stage 4 / 4A, and Stage 4B U11, wait on the Stage 4 API surface and the ADR-0008 rendering-stack decision.

The full sequence, dependency graph and KPIs are in [`ROADMAP.md`](ROADMAP.md); work-item-level status is in [`BACKLOG.md`](BACKLOG.md).

---

## Documentation map

- **Architecture:** [`ARCHITECT.md`](ARCHITECT.md) — Horizon Consensus, crypto contour, degradation modes, economics, MCP/ACP/A2A/UI sections, invariants and SLOs
- **Planning:** [`ROADMAP.md`](ROADMAP.md), [`BACKLOG.md`](BACKLOG.md)
- **Decisions:** [`../docs/ADR/`](../docs/ADR/) and [ADR index](../docs/ADR/README.md)
- **Specs:** [`../docs/SPEC/wire-format-v1.md`](../docs/SPEC/wire-format-v1.md), [`../docs/SPEC/dna-determinism-lint.md`](../docs/SPEC/dna-determinism-lint.md), [`../docs/SPEC/ui-screens-v0.md`](../docs/SPEC/ui-screens-v0.md), [`../docs/SPEC/ui-adapter-v0.md`](../docs/SPEC/ui-adapter-v0.md), [`../docs/SPEC/ui-qa-baseline.md`](../docs/SPEC/ui-qa-baseline.md), [`../docs/SPEC/ci.md`](../docs/SPEC/ci.md)
- **Security and economics:** [`THREAT_MODEL.md`](THREAT_MODEL.md), [`ECONOMICS.md`](ECONOMICS.md), [`ECONOMICS_RUS.md`](ECONOMICS_RUS.md), [`../SECURITY.md`](../SECURITY.md)
- **QA evidence:** [`../docs/SPEC/bench-stage1.md`](../docs/SPEC/bench-stage1.md), [`../docs/SPEC/bench-stage1-ci.json`](../docs/SPEC/bench-stage1-ci.json), [`../docs/SPEC/ui-qa-report.md`](../docs/SPEC/ui-qa-report.md)
- **Demo:** [`../asset/demo.gif`](../asset/demo.gif) — static UI prototype walkthrough

---

## Contributing, license and star

PayHorizon is early and deliberately explicit about it. High-leverage contributions right now are Stage 2 protocol work, additional property/fuzz tests around the existing primitives, and hardening the UI foundation before the rendering stack is chosen. Start with [`BACKLOG.md`](BACKLOG.md), then read [`../CONTRIBUTING.md`](../CONTRIBUTING.md).

Licensed under the **Apache License 2.0** — see [`../LICENSE`](../LICENSE). The licence covers source code; the project is testnet-only by policy and has no live network.

If you want to see an agent-centric, no-global-chain settlement layer move from spec to testnet, **[star PayHorizon](https://github.com/Reider85/PayHorizon/stargazers)**, fork it, or pick a Stage 2 work item.

**[⭐ Star PayHorizon](https://github.com/Reider85/PayHorizon/stargazers) · [Short overview](../README.md) · [Roadmap](ROADMAP.md) · [Backlog](BACKLOG.md) · [Contributing](../CONTRIBUTING.md)**

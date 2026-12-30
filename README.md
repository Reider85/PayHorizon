# PayHorizon

**An agent-centric cryptocurrency architecture with no global blockchain: every agent owns a signed source chain, ECVRF-selected witnesses validate under Horizon Consensus, and finality anchors in BTC/ETH. MCP / ACP / A2A-native by design.**

[![PayHorizon UI prototype walkthrough](asset/demo.gif)](asset/demo.gif)

*UI prototype walkthrough: Explorer, Agent console, Wallet and Network health; dark/light themes, en/ru/zh and command palette. The data tiles intentionally read `unavailable` — these screens are fixture-driven and no live transport is wired yet.*

[![CI](https://github.com/Reider85/PayHorizon/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/Reider85/PayHorizon/actions/workflows/ci.yml)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.97.1-DEA584?logo=rust&logoColor=white)](rust-toolchain.toml)
[![Stage](https://img.shields.io/badge/stage-0--1%20implemented-2EA44F)](analytics/README.md#status-at-a-glance)
[![Spec](https://img.shields.io/badge/spec-v2.1-blueviolet)](analytics/ARCHITECT.md)
[![UI](https://img.shields.io/badge/UI-static%20prototype%20%7C%20WCAG%20AA%20gates-9CF)](analytics/README.md#stage-4b-ui-foundation-and-prototype)
[![Agent-first design](https://img.shields.io/badge/agent--first%20design-MCP%20%7C%20ACP%20%7C%20A2A-6F42C1)](analytics/README.md#what-is-not-implemented-yet)
[![Status](https://img.shields.io/badge/status-testnet--only%20%7C%20no%20live%20network-FFB347)](analytics/README.md#status-at-a-glance)
[![Docs](https://img.shields.io/badge/docs-full%20implementation%20guide-1F6FEB)](analytics/README.md)
[![GitHub stars](https://img.shields.io/github/stars/Reider85/PayHorizon?style=social)](https://github.com/Reider85/PayHorizon/stargazers)

> **Where it stands:** Stage 0–1 (specification, cryptographic primitives, wire format, deterministic WASM rules) are implemented and tested in Rust; the UI is a static prototype. There is no node, live network, token or agent runtime yet. **[Read the full implementation guide →](analytics/README.md)**

---

## What works today

18 workspace crates, ~35.6k lines of Rust and 309 tests (`cargo test --workspace`). Everything below is real code — and none of it is presented as a finished network.

- **Threshold crypto that runs** — Gennaro-style DKG for threshold BLS12-381, Lagrange aggregation, RFC 9381 ECVRF, Ed25519 with an `algId` extension slot, ECC non-membership accumulator, and local drand verification with a fallback selector. These are L1 primitives, not a consensus runtime.
- **Canonical wire format v1 (frozen)** — `ph_chain` implements deterministic `PHX1` transaction and `PHW1` witness-confirmation encoding, a validator-side nonce ledger for replay/double-spend cases, and pinned golden vectors. No source-chain runtime yet.
- **Determinism enforced at the WASM boundary** — `ph_dna` fails closed on floats, forbidden instructions and non-allowlisted imports, and defines a `wasmi` runtime policy with fuel metering and no start function. Host calls remain Stage 2 stubs.
- **A UI foundation with honesty built in** — design tokens, dark/light themes, 76 WCAG contrast pairs, 7 data states with mandatory provenance, i18n in en/ru/zh (191 keys per locale), four static screens, a command palette and a no-mock-in-production adapter gate.

**Not there yet:** source chains, DHT, witness selection and consensus, transaction integration of the accumulator, MCP/ACP/A2A runtimes, escrow, wallet service, indexer, economic layer, anchor bridge and mainnet. The [full guide](analytics/README.md#what-is-not-implemented-yet) separates every implemented primitive from the protocol that still has to use it.

## The architecture it is building toward

- **No global blockchain** — each agent keeps its own signed source chain; random ECVRF-selected witnesses validate transactions, so there is no global ledger to reorder and nothing to mine.
- **Horizon Consensus** — threshold BLS committees (`t = ⌊2n/3⌋ + 1`), an external drand beacon with a 30-second round and fallback, an ECC accumulator for spent nonces, and checkpoints anchored in BTC/ETH every 10 minutes.
- **Agent-first settlement** — MCP tools for models, ACP negotiate → task → settle with escrow, A2A discovery, delegation chains and verifiable reputation.

The design — threat model, degradation modes, economics and agent protocols — is in [`analytics/ARCHITECT.md`](analytics/ARCHITECT.md). It is the target, not a description of a running system.

## Quick start

```bash
git clone https://github.com/Reider85/PayHorizon.git
cd PayHorizon
cargo test --workspace                       # 309 tests
cargo run -p ph_chain --example gen_vectors  # regenerate wire-format v1 golden vectors
```

The UI prototype needs no backend: open [`tools/design/explorer/explorer.html`](tools/design/explorer/explorer.html) in a browser (add `?theme=light&lang=ru` for the light theme and Russian). The other screens are in `tools/design/{agent-console,wallet,network-health}/`.

## Learn more

**The full implementation guide — module by module, with tests, evidence, limitations and exact scope — lives in [`analytics/README.md`](analytics/README.md).**

[Architecture](analytics/ARCHITECT.md) · [ADRs](docs/ADR/) · [Wire format v1](docs/SPEC/wire-format-v1.md) · [Test vectors](docs/SPEC/vectors/) · [Roadmap](analytics/ROADMAP.md) · [Backlog](analytics/BACKLOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md)

> **Testnet-only by policy — and not live yet.** There is no node, testnet, genesis allocation, token or mainnet to interact with today. Do not send real value to anything claiming to be PayHorizon.

**[⭐ Star PayHorizon](https://github.com/Reider85/PayHorizon/stargazers) · [Fork it](https://github.com/Reider85/PayHorizon/fork) · [Read the spec](analytics/ARCHITECT.md) · [Build on the design](analytics/README.md).**

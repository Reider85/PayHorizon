# SECURITY.md — PayHorizon Security Policy

**Version:** 1.0
**Date:** 2026-12-13
**Status:** Active

---

## 1. Security Contacts

We take security seriously. If you discover a security vulnerability, please report it responsibly.

**Contact methods:**

- **GitHub Security Advisories (preferred):** [Report via GitHub](https://github.com/Reider85/PayHorizon/security/advisories)
- **GitHub issue:** only for non-sensitive design discussion — never for vulnerability reports

> There is no project email channel yet; until one is published here, GitHub private vulnerability reporting is the only supported channel.

---

## 2. Supported Versions

| Version | Status | Support |
|---------|--------|---------|
| `main` (design spec v2.1 / `ph_chain` 0.1.x) | ✅ Current | Full support |
| Older `ph_chain` pre-releases | ❌ Unsupported | No support |

PayHorizon is **testnet-only**; the genesis key is burned and mainnet activation is a separate decision. Do not send real value.

---

## 3. Reporting a Vulnerability

### How to report

1. Use GitHub's **private vulnerability reporting**: https://github.com/Reider85/PayHorizon/security/advisories
2. Report privately — do not open a public issue or PR that exposes the details

### Required information

- **Description** of the vulnerability and affected component (`ph_chain` wire format, spec docs, …)
- **Steps to reproduce** or a proof of concept
- **Expected vs actual behavior**
- **Impact** assessment
- **Environment:** OS, Rust version, `ph_chain` version

### Response time

- **Critical:** within 24 hours
- **High:** within 48 hours
- **Medium:** within 72 hours
- **Low:** within 1 week

### Safe harbor

Good-faith research within the documented scope is protected. We will not pursue legal action against reporters who follow this policy, avoid privacy violations, and give us reasonable time to respond.

---

## 4. Security Scope

### In scope

- The canonical wire format implementation (`crates/ph_chain`: encoding, decoding, tx-id computation, nonce ledger)
- The wire format specification itself (`docs/SPEC/wire-format-v1.md`) — including cross-implementation ambiguities that could cause consensus divergence
- Determinism violations (floats, wall clock, randomness, map ordering in validation paths)
- The golden test vector generation pipeline (`examples/gen_vectors.rs`, `docs/SPEC/vectors/`)
- Repository hygiene: leaked credentials, live keys in vectors or docs, unsafe code bypassing `#![forbid(unsafe_code)]`

### Out of scope
- The descendant projects [strangecoin](https://github.com/Reider85/strangecoin) and [UltraFasterCoin](https://github.com/Reider85/UltraFasterCoin) — they carry their own security policies
- Third-party dependencies (unless a defect in them breaks `ph_chain` correctness)
- Operating system and network infrastructure vulnerabilities
- Vulnerabilities in hypothetical deployments of the design that are not present in this repository

---

## 5. Security Best Practices

### For users

- Treat the network as **testnet-only**; do not send real value
- Verify the golden vectors (`cargo test --workspace`) when building from source
- Never place live keys into test vectors, examples, or documentation

### For developers

- Keep `#![forbid(unsafe_code)]` — the crate is safe Rust only
- Keep the dependency surface minimal (`sha2` runtime-only); justify any new dependency touching encode/decode paths
- Reject malformed input with explicit `WireError` variants; never panic in decode paths
- Regenerate golden vectors in the same commit as any byte-level change

---

## 6. Incident Response

1. **Containment** — pin affected versions, mark vectors/examples that must not be used
2. **Investigation** — determine root cause and whether the spec or the implementation is at fault
3. **Mitigation** — fix, with a regression test and regenerated vectors
4. **Communication** — publish a GitHub Security Advisory with a patched release
5. **Prevention** — add the vector class to the golden test set

---

## 7. Resources

- [Architecture and threat reasoning](analytics/ARCHITECT.md)
- [Architecture Decision Records](docs/ADR/)
- [Wire format specification](docs/SPEC/wire-format-v1.md)
- [Contributing guidelines](CONTRIBUTING.md)

---

*Last updated: 2026-12-13*

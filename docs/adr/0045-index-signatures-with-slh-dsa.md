# ADR-0045 — The package index is signed with SLH-DSA in Minisign 2's format

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-21.

- **Status:** Proposed. Decided by @greluc on 2026-12-21; on acceptance it supersedes the words
  "in minisign's hashed signature format; legacy signatures are refused" of
  [ADR-0024](0024-packages-pinned-by-hash-in-a-signed-index.md) rule 5
- **Date:** 2026-12-21
- **Deciders:** @greluc
- **Related:** O-29 · R-EXT-19 · R-SEC-2 · ADR-0024 · [04](../plan/04-architecture.md) §6.1, §10 ·
  [Remaining crate candidates of 04 §10 at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/195)

## Context

ADR-0024 rule 5 signs only the package index, in minisign's hashed Ed25519 format, verified with
`minisign-verify` and signed with the `minisign` crate. Minisign 2.0.0 (2026-12-05) added
signatures with SLH-DSA-SHA2-128s, a stateless hash-based scheme standardised as FIPS 205 that
stays secure against quantum computers. Its keys and signatures are separate files
(`minisign2.pub`, `<file>.minisig2`); Minisign 0.12 and older cannot verify them. `minisign` 0.11.0
(2026-12-10) makes SLH-DSA its default key algorithm, and `minisign-verify` 0.3.2 (2026-12-10)
verifies both formats and still has no dependencies (read at source on 2026-12-21).

The index key lives for years and cannot be replaced in installed copies without a release, so a
signature that a future quantum computer could forge would undo the rollback and integrity rules
of ADR-0024.

## Decision

1. The index is signed with SLH-DSA-SHA2-128s in Minisign 2's format, in a file named like the
   index with `.minisig2` appended. The key is created and held as ADR-0024 rule 8 states.
2. The app verifies with `minisign-verify` 0.3.2 or later and refuses an Ed25519 signature, hashed
   or legacy, and a signature of any other algorithm.
3. The index build signs with the `minisign` crate 0.11.0 or later, in the Rust build step of
   ADR-0024 rule 5; no tool joins the set of O-12.

## Consequences

- The index stays trustworthy if Ed25519 is broken; its signature is about 7.9 kB instead of
  about 100 bytes, which is negligible next to the index.
- Third parties can check the signature only with Minisign 2 or a library that reads its format.
- An index of others (ADR-0024 rule 9) is signed this way too; the user adds its Minisign 2
  public key.
- Minisign 2's format is documented in its release notes and source; whether a separate
  specification is published was not found on 2026-12-21, so the M8b check reads it again.

## Alternatives considered

- **Ed25519 as before** — small signatures that every minisign version verifies, but not secure
  against a quantum computer for the lifetime of the key.
- **Both signatures side by side** — doubles the key handling without a benefit for the app,
  which only needs one format it verifies.

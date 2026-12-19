# ADR-0036 — The `PATH` helper under @greluc's account and the VirusTotal account shared with p4kx

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-19.

- **Status:** Accepted on 2026-12-19 by @greluc; supersedes ADR-0035 rule 2 on where the shared
  `PATH` helper lives and ADR-0035 rule 6 on who creates the VirusTotal account and key
- **Date:** 2026-12-19
- **Deciders:** @greluc
- **Related:** R-SEC-6 · O-12 · O-25 · ADR-0035 · [04](../plan/04-architecture.md) §8, §11 ·
  [05](../plan/05-roadmap.md) M0b

## Context

ADR-0035 left two things to be set up outside this repository:

- The shared `PATH` helper of the Windows MSI was to live in an organisation of its own, which
  @greluc creates (rule 2).
- The VirusTotal scan of the release pipeline needed an account and an API key, which @greluc
  creates (rule 6).

Later on 2026-12-19 @greluc settled both. `greluc` is a personal GitHub user account, not an
organisation (GitHub API, checked 2026-12-19). He already uses a VirusTotal account for p4kx. The
public API allows 4 requests a minute and 500 a day (ADR-0035, context).

## Decision

1. **The `PATH` helper** lives in a repository of @greluc's personal GitHub account `greluc`, which
   he creates. Its name and version are recorded in 04 §11 at its first release. Spurwerk relies
   only on its releases on crates.io. The rest of ADR-0035 rule 2 stands: licence, publication,
   pinning, review, the `PATH` cases, and the MSI waiting for the first release.
2. **The VirusTotal scan** uses the account @greluc uses for p4kx. He adds its API key as a secret
   of Spurwerk's `release` environment, and checks the current terms of use. The rest of ADR-0035
   rule 6 stands: the scan runs on release tags only and never stops a release.

## Consequences

- No organisation has to be created for the helper. If the repository moves later, only its
  address changes; Spurwerk's builds name the crate on crates.io.
- Spurwerk and p4kx share the API limits. When both release at once, a scan can run out of requests
  and the release notes show its result as missing; the release itself goes ahead.
- One API key serves both projects. If it leaks, revoking it stops the scans of both until a new
  key is set in both.

## Alternatives considered

- **An organisation of its own for the helper** — chosen in ADR-0035, replaced by @greluc on the
  same day.
- **A VirusTotal account of its own for Spurwerk** — not chosen by @greluc, who already uses one for
  p4kx.

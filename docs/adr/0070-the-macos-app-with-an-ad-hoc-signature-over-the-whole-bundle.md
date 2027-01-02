# ADR-0070 — The app for macOS carries an ad hoc signature over the whole bundle

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-26.

- **Status:** Accepted on 2026-12-26 by @greluc; supersedes "with the linker's ad hoc signature" in
  ADR-0035 rule 3
- **Date:** 2026-12-26
- **Deciders:** @greluc
- **Related:** O-11 · O-74 · R-NF-13 · R-SEC-12 · ADR-0017 · ADR-0035 ·
  [04](../plan/04-architecture.md) §8, §12

## Context

On Apple Silicon the linker gives every program an ad hoc signature: one without a certificate, that
names nobody. ADR-0035 rule 3 left it at that. Such a signature covers the program file, not the
bundle around it. In the release workflow of 2026-12-25 `codesign --verify` refused the app with
"code has no resources but signature indicates they must be present".

The user guide sends users of macOS to "Open Anyway" in the settings (O-11). The documentation of
the Godot engine describes both cases for downloaded apps
([Running Godot apps on macOS](https://docs.godotengine.org/en/stable/tutorials/export/running_on_macos.html),
read on 2026-12-26): an app with an ad hoc signature opens through "Open Anyway", while one whose
program alone was signed by the linker needs a command in the terminal that takes the quarantine
mark away. No statement of Apple on the difference was found, and nobody has tried it on a Mac.

## Decision

1. `cargo xtask package macos-app` signs `spurwerk-headless` and then the bundle with Apple's
   `codesign` and the identity `-`. The signature covers every file of the app.
2. The release workflow checks the unpacked app, and the app after it has run, with `codesign
   --verify --deep --strict`, and fails on any finding.
3. O-11 stays: no certificate, no account with Apple and no notarisation. The signature proves only
   that the app is unchanged since it was built; who built it is proven by the project's own
   signature (R-SEC-6).

## Consequences

- The app should open the way the guide describes. O-74 keeps the check on a Mac.
- A file changed or added inside the app breaks its signature, so the program writes nothing there.
- Both builds still have to be identical (R-SEC-12), although they sign on different versions of
  macOS. The release workflow compares them.

## Alternatives considered

- **Keep the signature of the linker and explain the terminal command** — asks every user to switch
  a protection of macOS off by hand.
- **Leave it until someone has tried it on a Mac** — the guide would describe a way that probably does
  not exist.
- **Developer ID and notarisation** — excluded by O-11.

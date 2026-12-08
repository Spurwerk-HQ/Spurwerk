# ADR-0007 — Components behind extension points, composed explicitly in the binary

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-08.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-EXT-1 to R-EXT-4 · R-NF-9 · R-NF-11 · R-UI-13 · ADR-0002 · ADR-0003 · ADR-0008 ·
  ADR-0011 · [04](../plan/04-architecture.md) §3 · [07](../plan/07-modularity-and-extensibility.md) §2, §3

## Context

ADR-0002 cuts the workspace into crates by bounded context in five layers. It does not say how a
new hardware backend, importer, exporter, check rule or workspace joins the application, how the
UI learns what is there, or how a user or a build leaves a part out. The scope keeps growing by
such parts: full native hardware parity alone means more than forty backends (ADR-0003, O-19), and
every reference tool brings its own formats and checks. @greluc asked on 2026-12-07 for the
modularity, the module system and the extensibility to be worked out. `AGENTS.md` rules out a
dependency-injection container and a global service registry, and asks that a single part can be
replaced without touching the rest. A headless runtime (R-NF-9) and a browser build (R-NF-11) need
builds without some parts.

## Decision

We will build the application from **components behind extension points**:

1. **Extension points.** Every kind of pluggable function has exactly one port: a trait with its
   types in the lowest layer that can name them.
   - `hal` for hardware; the `ports-*` crates of layer 1 for components and UI contributions
     (`ports-component`), platform services (`ports-platform`), connections (`ports-connection`),
     storage and installed content (`ports-storage`) and importers, exporters and assistants
     (`ports-interchange`).
   - `plan-check` for check rules, `rules` for event-rule conditions and actions,
     `vehicle-dynamics` for simulation models, `server` for client protocols.
   - The list is in [07](../plan/07-modularity-and-extensibility.md) §3.1.
2. **Descriptors.** Every implementation carries a descriptor (stable ID, version, name as a
   message ID, what it offers, its settings as a declarative form), so the UI lists and configures
   implementations without naming any of them.
3. **Explicit composition.** `app` builds, at start, one value with the enabled implementations per
   extension point and hands its parts to their users by constructor. No global registry, no
   registration at link time, no container.
4. **Optional at build and run time.** `app` has one Cargo feature per optional component; CI
   builds the sets `full` (default), `headless` and `minimal`. At run time the user switches
   optional components in a component list; a component that is off is not constructed. The
   safety core and the domain model are never optional. The safety core includes the
   emergency-stop path with its latch, its lanes and its inputs (ADR-0011 rule 6), so no build set
   or component list removes a stop input.
5. **Contract suites.** Every extension point has a contract test suite in `testkit` that every
   implementation passes.
6. **Crate metadata.** Every crate declares its layer and kind in `[package.metadata.spwk]`; a
   crate that implements two extension points, such as `interchange-omrif`, declares both
   implementation kinds (07 §2.2). The architecture test of ADR-0002 reads the metadata and checks
   the rules by layer and kind, among them that no crate of an implementation kind depends on
   another, and that only `app`, and test support such as `testkit`, depend on implementations.

## Consequences

- A new backend, importer, exporter or check rule touches its own crate, the feature list and
  composition in `app` and the documents that list implementations, and nothing else; the
  `minimal` build proves that the optional parts are optional.
- Extensions (ADR-0008) plug into the same ports, so built-in and external implementations look
  the same to the UI and are held to the same contract suites.
- Ports become a stable surface: changing one means changing every implementation in the same
  commit, and, once extensions can implement it, the extension interface version.
- The architecture test needs no change when a crate is added, only the crate's metadata.
- Descriptors, generated settings forms and contract suites are work in M0 and grow with each
  extension point; three build sets lengthen CI.

## Alternatives considered

- **Hard-wired calls from the UI to each implementation** — simplest at first, but every new
  backend or format touches the UI and the composition in several places.
- **Registration at link time** (crates such as `inventory` or `linkme`) — no composition code, but
  hidden global state and platform-specific linker behaviour; contrary to the rule against a global
  registry.
- **A dependency-injection container** — ruled out by `AGENTS.md`; constructor injection in `app`
  does the same job visibly.
- **Dynamic loading of native libraries as plug-ins** — Rust has no stable ABI, native plug-ins
  would bypass the sandbox and the native-code rules, and would not run in a browser build;
  external code goes through ADR-0008 instead.

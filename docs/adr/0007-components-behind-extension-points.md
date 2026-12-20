# ADR-0007 — Components behind extension points, composed explicitly in the binary

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc, with its rules aligned on acceptance with
  ADR-0025, ADR-0026, ADR-0029 and ADR-0031, the `headless` set separated from the server variant
  and switching at run time added (rule 7)
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-EXT-1 to R-EXT-4 · R-COL-11 to R-COL-13 · R-NF-9 · R-NF-11 · R-NF-12 · R-UI-13 ·
  O-86 · O-87 · ADR-0002 · ADR-0003 · ADR-0008 · ADR-0011 · ADR-0014 · ADR-0025 · ADR-0026 ·
  ADR-0029 · ADR-0031 · [04](../plan/04-architecture.md) §3 ·
  [07](../plan/07-modularity-and-extensibility.md) §2, §3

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

By its acceptance, later decisions had changed four points that the first wording of this record
did not state:

- Native parity in hardware is a goal after 1.0. Before 1.0 the backends are the Z21 and JMRI
  (ADR-0031), Spurwerk Link (ADR-0026) and the virtual layout (ADR-0025).
- Spurwerk Link's crate `link` has a crate kind of its own, `protocol`, which only backends,
  connections, test support and fuzz targets use (ADR-0026).
- Spurwerk Depot needs an internal port, closed to extensions, with one adapter that serves the
  desktop and a headless build before 1.0 (ADR-0029, O-86). That headless build has no window and
  no `server`. The server variant, after which the `headless` set was first named, comes after 1.0
  (ADR-0025, R-NF-9).
- Depot, installed extensions and the beginner profile (R-UI-13) change the enabled components
  while the app runs, which composition at start alone does not cover.

Decided by @greluc on 2026-12-20: the rules below state these points, define the `headless` set as
every build without a crate of kind `ui`, add switching at run time to composition (rule 7) and keep
the core of the first wording.

## Decision

We will build the application from **components behind extension points**:

1. **Extension points.** Every kind of pluggable function has exactly one port: a trait with its
   types in the lowest layer that can name them.
   - `hal` for hardware; the `ports-*` crates of layer 1 for components and UI contributions
     (`ports-component`), platform services (`ports-platform`), connections (`ports-connection`),
     storage and installed content (`ports-storage`) and importers, exporters, assistants and the
     Depot inventory exchange (`ports-interchange`). The Depot port is internal and closed to
     extensions (ADR-0029).
   - `plan-check` for check rules, `rules` for event-rule conditions and actions,
     `vehicle-dynamics` for simulation models, `server` for client protocols.
   - The list is in [07](../plan/07-modularity-and-extensibility.md) §3.1.
2. **Descriptors.** Every implementation carries a descriptor: a stable ID as a newtype, a
   version, its name and description as message IDs, what it offers, its origin and licence, for an
   extension the capabilities granted, and its settings as a declarative form. The UI lists and
   configures implementations through it without naming any of them. A descriptor is readable
   without constructing its component, so the component list shows components that are off
   (R-EXT-4).
3. **Explicit composition.** `app` builds, at start, one value that holds per extension point the
   descriptor and the constructor of every component in the build and the implementations that are
   enabled, and hands its parts to their users by constructor. No global registry, no registration
   at link time, no container.
   - A component is constructed only when it is enabled, a backend only when a configured
     connection uses it.
   - A component that fails at construction is reported in the component list with its reason and
     left out; the app starts without it.
4. **Optional at build time.** `app` has one Cargo feature per optional component, and CI builds
   three sets:
   - `full`, the default: every component.
   - `headless`: every build without a crate of kind `ui`. Before 1.0 it holds the model thread
     with its stores, `data-root`, `backup`, `platform-native`, `l10n`, the Depot adapter and the
     local console of the headless Depot workflow (O-87), and no backend. The
     server variant adds the backends, `server` and its client protocols after 1.0 (R-NF-9,
     ADR-0025).
   - `minimal`: the Plan workspace and what it needs, which proves that every other component is
     optional.

   The safety core and the domain model are in every set and never optional. The safety core
   includes the emergency-stop path with its latch, its lanes and its inputs (ADR-0011 rule 6), so
   no build set or component list removes a stop input. The built-in check rules, event-rule
   conditions and actions and simulation models stay in the engines that hold their ports
   (`plan-check`, `rules`, `vehicle-dynamics`) and are in every build; only crates of an
   implementation kind are optional at build time. The contents of the sets are in
   [07](../plan/07-modularity-and-extensibility.md) §2.4.
5. **Contract suites.** Every extension point has a contract test suite in `testkit` that every
   implementation passes.
6. **Crate metadata.** Every crate declares its layer and kind in `[package.metadata.spwk]`; a
   crate that implements two extension points, such as `interchange-omrif`, declares both
   implementation kinds, and the Depot adapter has an implementation kind of its own (07 §2.2). The
   architecture test of ADR-0002 reads the metadata and checks the rules by layer and kind, among
   them that no crate of an implementation kind depends on another, that only `app`, and test
   support such as `testkit`, depend on implementations, and that a crate of kind `protocol` is
   used only by backends, connections, test support and fuzz targets (ADR-0026).
7. **Switching at run time.** The user switches every optional component in the component list,
   the sets of built-in check rules, conditions and actions and simulation models among them, and
   the switch takes effect at once: `app` constructs a component switched on, or shuts down one
   switched off, and sends its users the changed lists over their channels.
   - A component that is off starts no thread, opens no connection and shows no UI.
   - A component being switched off takes no new call and goes off once its running calls end.
     The component list shows it as being switched off, with its running calls, each of which the
     user can cancel; a cancelled call applies nothing. Switching off never ends a call by force;
     the sandbox's limits still end an extension's call (R-EXT-9).
   - A backend whose connection is open is switched off only after the user disconnects it.
   - An extension that directs trains loses them as its switch-off begins: the runtime stops the
     trains it directed at once (R-SAFE-7).
   - Quitting the app treats running calls the same way, then shuts the components down in the
     reverse order of construction.
   - None of this reaches the emergency-stop path or the safety core.

## Consequences

- A new backend, importer, exporter or check rule touches its own crate, the feature list and
  composition in `app` and the documents that list implementations, and nothing else; the
  `minimal` build proves that the optional parts are optional.
- Extensions (ADR-0008) plug into the same ports, so built-in and external implementations look
  the same to the UI and are held to the same contract suites.
- Ports become a stable surface: changing one means changing every implementation in the same
  commit, and, once extensions can implement it, the extension interface version.
- The users of a port receive its implementations as a list that changes while the app runs, over
  a channel, never by reading shared state. Every call of a port that can run long can be
  cancelled; an implementation that does not check for cancellation delays only its own
  component's switch-off.
- The `headless` set grows: the Depot workflow before 1.0, the server variant after it. Where the
  headless build is installed before 1.0, and how it is packaged, is decided with ADR-0014.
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
- **A set `server` of its own next to a `headless` set for Depot** — four sets in CI for builds
  that differ only by `server` and the backends.
- **Switching at the next start only** — composition would stay at start, but Depot, installed
  extensions and the beginner profile would each need an exception.
- **Cancelling running calls when a component is switched off** — quicker, but an import, an export
  or a Depot request would end without its result; waiting, with a cancel for each call, leaves
  that choice to the user.
- **The built-in check rules, conditions and actions and simulation models in crates of their
  own** — optional at build time, at the cost of three more implementation kinds for sets that are
  switched at run time anyway.

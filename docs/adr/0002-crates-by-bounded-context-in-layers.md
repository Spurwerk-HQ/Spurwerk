# ADR-0002 — Crates by bounded context in five layers, one layout model

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc, with its rules aligned on acceptance with
  [04](../plan/04-architecture.md) §3.1 and [07](../plan/07-modularity-and-extensibility.md) §2.2
  and §3.1
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-7, O-8 · [01](../plan/01-review.md) F4, F5, F6, F7 · [04](../plan/04-architecture.md)
  §3, §4, §5.4 · [07](../plan/07-modularity-and-extensibility.md) §2.2, §3.1 · ADR-0001 · ADR-0007 ·
  ADR-0026

## Context

The initial plan has five crates: `core-geometry`, `core-electrical`, `core-simulation`,
`bridge-jmri` and `app-ui`. The scope of an all-in-one tool adds the Catalogue and Collection,
benchwork, scenery, control configuration, interlocking, automation, operations, persistence,
importers and exporters, several hardware backends and a network server. Five crates would grow
into god crates; and without one shared model, each crate would keep its own copy of the same
turnout.

By its acceptance, 04 §3 and 07 §2.2 had refined the cut in five points that the first wording of
this record did not state: the virtual layout is a backend in layer 2; the ports of check rules,
event-rule conditions and actions and simulation models live in the engines that own their types,
and the client-protocol port in `server`; a crate exports `api::model` beside `api`; Spurwerk
Link's crate `spwk-link` sits in layer 0 and its types cross crate boundaries (ADR-0026 rule 13);
and layers 0–2 read time only through `Clock` and build for `wasm32-unknown-unknown`. Decided by
@greluc on 2026-12-20 (O-7): the rules below state these points; the cut itself is unchanged.

## Decision

We will cut the workspace into small crates by bounded context (domain) and by technology
(adapters), in five layers with dependencies pointing one way ([04](../plan/04-architecture.md)
§3.1):

1. **Layers.** 0 shared kernel → 1 domain model and ports → 2 engines → 3 adapters and backends →
   4 application. Dependencies point to the same or a lower layer, never upwards, with no cycles.
   Layer 0 holds `shared-kernel` and `spwk-link`, a crate of kind `protocol` that builds without
   `std`, depends on no other crate of the workspace and is published for device firmware
   (ADR-0026 rule 13).
2. **One layout model:** every object has one stable ID, and every module's data about it is a
   facet that references that ID; derived data is recomputed, never persisted as a second truth.
3. **Commands:** every edit is a command on its aggregate (the Project, the Collection or the
   Catalogue) with undo and redo; the model thread owns the three aggregates (04 §4.5, §5.1,
   §5.4).
4. **Ports.** Ports live in layer 1, in the `ports-*` crates and in `hal` for hardware. An
   extension point whose types belong to an engine keeps its port in that engine: check rules in
   `plan-check`, event-rule conditions and actions in `rules`, simulation models in
   `vehicle-dynamics`; the client-protocol port lives in `server` (07 §3.1). Crates of an
   implementation kind never depend on each other and receive what they need through ports, by
   constructor; only `app`, and `support` crates in tests, depend on them (07 §2.2, ADR-0007).
5. **Backends.** Adapters and backends live in layer 3. The virtual layout is a backend in
   layer 2, so it stays under the rules of rule 7 like the engines it drives.
6. **Exports.** Each crate exports only an `api` module, with `api::model` for the types others
   must name; the rest is `pub(crate)`. Technology types (JSON DTOs, wire frames, egui types)
   never cross a crate boundary, except the types of a crate of kind `protocol`, which reach only
   the crates ADR-0026 rule 13 names.
7. **Platform-free core.** Layers 0–2 use no UI, file-system, network, process, environment,
   async-runtime or FFI API, read time only through `Clock`, and build for
   `wasm32-unknown-unknown` in CI, which keeps a later browser version possible (O-8).
8. **Architecture test.** An `xtask` test over `cargo metadata` enforces these rules from M0,
   reading each crate's layer and kind from `[package.metadata.spwk]` (07 §2.2).

## Consequences

- A module (a backend, an importer, the 3D view) can be replaced or added without touching the
  rest, and the domain is testable without a window or hardware.
- More crates mean more manifests and longer cold builds; workspace dependencies and
  `[lints] workspace = true` keep them uniform.
- A new context needs its crate's metadata (ADR-0007 rule 6), not a change to the architecture
  test.
- An implementation of a port that lives in an engine depends on that engine; it stays in the
  same or a higher layer, so the direction of rule 1 holds.
- The wasm32 build checks that the virtual layout and the engines use no platform API, so the
  simulation runs the same in tests, on every platform and in a later browser version.

## Alternatives considered

- **The five crates of the initial plan** — too coarse for the scope; no place for operation
  logic, persistence or the shared model.
- **One crate with modules** — simplest to start, but visibility rules alone do not stop the core
  from growing UI and I/O dependencies.
- **Every port in layer 1** (the first wording of this record) — the ports of check rules, event
  rules and simulation models would need crates of their own in layer 1, and the types they name
  would move down out of the engines; rejected on acceptance.

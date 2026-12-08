# ADR-0002 — Crates by bounded context in five layers, one layout model

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-08.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-7 · [01](../plan/01-review.md) F4, F5, F6, F7 · [04](../plan/04-architecture.md)
  §3, §4 · ADR-0007

## Context

The initial plan has five crates: `core-geometry`, `core-electrical`, `core-simulation`,
`bridge-jmri` and `app-ui`. The scope of an all-in-one tool adds the Catalogue and Collection,
benchwork, scenery, control configuration, interlocking, automation, operations, persistence,
importers and exporters, several hardware backends and a network server. Five crates would grow
into god crates; and without one shared model, each crate would keep its own copy of the same
turnout.

## Decision

We will cut the workspace into small crates by bounded context (domain) and by technology
(adapters), in five layers with dependencies pointing one way: shared kernel → domain model and
ports → engines → adapters and backends → application ([04](../plan/04-architecture.md) §3.1).

- One layout model: every object has one stable ID, and every module's data about it is a facet
  that references that ID; derived data is recomputed, never persisted as a second truth.
- Every edit is a command on its aggregate (the Project, the Collection or the Catalogue) with
  undo and redo; the model thread owns the three aggregates (04 §4.5, §5.1).
- Each crate exports only an `api` module; technology types never cross a crate boundary.
- Ports live in layer 1 in the `ports-*` crates (and in `hal` for hardware); crates of an
  implementation kind never depend on each other ([07](../plan/07-modularity-and-extensibility.md)
  §2.2, ADR-0007).
- Layers 0–2 use no UI, file-system, network, process, environment, async-runtime or FFI API.
- An `xtask` test over `cargo metadata` enforces the direction from M0.

## Consequences

- A module (a backend, an importer, the 3D view) can be replaced or added without touching the
  rest, and the domain is testable without a window or hardware.
- More crates mean more manifests and longer cold builds; workspace dependencies and
  `[lints] workspace = true` keep them uniform.
- A new context needs its crate's metadata (ADR-0007 rule 6), not a change to the architecture
  test.

## Alternatives considered

- **The five crates of the initial plan** — too coarse for the scope; no place for operation
  logic, persistence or the shared model.
- **One crate with modules** — simplest to start, but visibility rules alone do not stop the core
  from growing UI and I/O dependencies.

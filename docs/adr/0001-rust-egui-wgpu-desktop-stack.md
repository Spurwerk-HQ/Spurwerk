# ADR-0001 — Rust with egui/eframe and wgpu, no game engine

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-09.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-7, O-8, O-16, O-28, O-34, O-37, O-76 · [01](../plan/01-review.md) F12, F16, F21 ·
  R-NF-1, R-NF-4 · ADR-0012 · ADR-0014

## Context

The initial plan chooses "100 % Rust" with `egui` (`eframe`) and `egui_dock` for the UI, `wgpu`
for graphics and `lyon` for tessellation, and an optional WebAssembly build from the same code
base. The application is a dense engineering tool (CAD canvas, inspectors, control panel) that must
run natively on Windows, Linux and macOS on Apple Silicon (R-NF-4, ADR-0014), talk to serial, TCP
and UDP hardware, and stay maintainable by a small team. The template repositories p4kx and
Tallyline use the same UI stack successfully.

## Decision

We will build a native desktop application in Rust (edition 2024, stable toolchain pinned in
`rust-toolchain.toml`, minimum Rust version 1.101 as `rust-version`, decided by @greluc on
2026-12-08 and raised from 1.100.1 on 2026-12-09, O-76) with:

- `eframe`/`egui` on the wgpu backend for the UI, with native Wayland and X11, AccessKit and the
  clipboard enabled (default features, or an explicit list that keeps them);
- a docking crate chosen in an M0 spike (`egui_dock` or `egui_tiles`, O-16);
- our own wgpu pipelines inside egui paint callbacks for the 2D canvas (retained buffers, `lyon`
  tessellation) and the 3D view; no game engine;
- "our own code is Rust only": native code in a dependency (`libzstd` for the Project file, TLS
  crypto provider, bundled SQLite, serial-port system libraries) is allowed only as a registered
  exception ([04](../plan/04-architecture.md) §11);
- no browser build as a 1.0 goal (O-8), but a later browser version with the full feature set
  stays possible: the domain and engine crates stay free of platform APIs, and platform services
  are reached through ports ([04](../plan/04-architecture.md) §8).

## Consequences

- One language and toolchain for core, UI, backends and tools; strong typing and the workspace
  lints catch whole classes of defects.
- Immediate-mode UI keeps view code simple, but undo, redo and change tracking live in the model
  ([04](../plan/04-architecture.md) §4.5), and a large plan needs retained GPU buffers instead of
  re-tessellating every frame (§7.2).
- egui and wgpu release often with breaking changes; upgrades are planned work (one pull request
  per egui release, with the docking crate in step).
- The custom 3D pipeline costs more effort than an engine for scenery features (terrain, lighting,
  assets) and is accepted for a smaller, stable dependency tree.

## Alternatives considered

- **Bevy** — a full engine gives scenery and 3D for free, but brings a large, fast-moving
  dependency tree and an ECS architecture that does not fit a document-centred CAD tool.
- **Slint, Iced or a web front end (Tauri)** — retained-mode toolkits suit forms better than a
  canvas-heavy tool; Tauri adds a second language and a web runtime.
- **Qt (C++ or bindings)** — mature CAD widgets, but a second language and native code as the
  core, against the Rust-only rule.

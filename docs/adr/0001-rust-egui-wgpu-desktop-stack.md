# ADR-0001 — Rust with egui/eframe and wgpu, no game engine

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-19.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-7, O-8, O-16, O-28, O-34, O-37, O-76 · [01](../plan/01-review.md) F12, F16, F21 ·
  R-NF-1, R-NF-4 · ADR-0009 · ADR-0012 · ADR-0014 · ADR-0015 · ADR-0033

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
- `egui_tiles` for the docking layout, with floating panel windows of our own, chosen in the M0
  docking spike (ADR-0033, O-16);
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
- **Godot** (checked at the source on 2026-12-18: Godot 4.8-stable of 2026-12-10 under MIT, its
  Rust binding `godot` 0.5.6 under MPL-2.0) — a mature 3D renderer and scene editor would save
  work on scenery (R-SCN-2 to R-SCN-6, R-SCN-10), but it fits this application badly:
  - It adds nothing to the 2D canvas, whose geometry, snapping and level of detail are our own
    ([04](../plan/04-architecture.md) §7.2), and the domain work of the 3D view stays ours with
    any renderer: track extruded along the centre line, terrain from track heights, grade edits
    as commands, live trains.
  - Embedding needs LibGodot. Its core, Godot as a library in a host program, is in Godot 4.6
    and later ([godotengine/godot#110863](https://github.com/godotengine/godot/pull/110863)),
    but rendering into a surface the host provides exists only for Apple platforms, in a pull
    request open since 2024-04
    ([godotengine/godot#90510](https://github.com/godotengine/godot/pull/90510)). On Windows and
    Linux the 3D view would need a window of its own or a copy of every frame through main
    memory, and the app two GPU devices, two renderers and two shader languages.
  - With Godot as the host program instead, our code becomes a library that Godot loads
    (GDExtension, `cdylib`), and the UI, the design system and the checks of O-34 and O-37,
    the emergency-stop key included, are redone in Godot, whose screen-reader support arrived
    in 4.5 as experimental.
  - The binding needs `unsafe impl ExtensionLibrary` in our own crate, against
    `unsafe_code = forbid`.
  - The engine is C++ with 68 third-party folders in its `COPYRIGHT.txt`, built outside
    crates.io, `Cargo.lock`, `cargo-deny` and the SBOM: one large entry in the native-code
    register ([04](../plan/04-architecture.md) §11).
  - Its user data and logs go to `user://`, by default `Godot/app_userdata/<project>` in the
    platform's data folder; whether everything it writes can be kept under the data root of
    ADR-0015 is not verified.
  - It adds a second upgrade cycle next to egui and wgpu: feature releases four to seven months
    apart, and a binding at 0.x that expects occasional breaking changes.

  The 3D view spike met its target without an engine (O-7). Godot stays usable outside the app,
  on the glTF export (R-SCN-8) or as a companion program (ADR-0009). It is reconsidered if the
  3D view has to reach presentation quality, or once LibGodot renders into a host surface on
  Windows and Linux.
- **Slint, Iced or a web front end (Tauri)** — retained-mode toolkits suit forms better than a
  canvas-heavy tool; Tauri adds a second language and a web runtime.
- **Qt (C++ or bindings)** — mature CAD widgets, but a second language and native code as the
  core, against the Rust-only rule.

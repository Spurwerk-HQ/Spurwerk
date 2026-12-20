# ADR-0001 — Rust with egui/eframe and wgpu, no game engine

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc, with the results of the M0a spikes, the known
  limits and the condition for reconsidering it added on acceptance
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-7, O-8, O-16, O-28, O-34, O-36, O-37, O-76, O-83, O-89 ·
  [01](../plan/01-review.md) F12, F16, F21 · R-NF-1, R-NF-4, R-NF-21 · ADR-0002 · ADR-0009 ·
  ADR-0011 · ADR-0012 · ADR-0014 · ADR-0015 · ADR-0033

## Context

The initial plan chooses "100 % Rust" with `egui` (`eframe`) and `egui_dock` for the UI, `wgpu`
for graphics and `lyon` for tessellation, and an optional WebAssembly build from the same code
base. The application is a dense engineering tool (CAD canvas, inspectors, control panel) that must
run natively on Windows, Linux and macOS on Apple Silicon (R-NF-4, ADR-0014), talk to serial, TCP
and UDP hardware, and stay maintainable by a small team. The template repositories p4kx and
Tallyline use the same UI stack successfully.

The M0a spikes tried this stack, with egui and eframe 0.38 and wgpu 30, on the reference hardware
in the reference profile and in the Linux test virtual machine (03 §4.17):

- **Plan canvas** (R-NF-1), 2026-12-18: a synthetic A3 layout of 5,000 track pieces panned and
  zoomed with 95 % of the frames within 2.44 ms, four times that layout within 4.41 ms, against
  16.7 ms, from retained GPU buffers in an egui paint callback ([04](../plan/04-architecture.md)
  §7.2).
- **3D view** (R-NF-21), 2026-12-18: the same layout extruded on three levels with terrain,
  900 stand-in houses and 11,250 trees kept 95 % of the frames within 8.65 ms, and within
  15.75 ms with a shadow map in every frame, from a wgpu pipeline of our own without an engine
  (04 §7.3).
- **Docking** (O-16), 2026-12-19: `egui_tiles` chosen, floating panel windows as eframe viewports
  of our own, restored exactly on Windows and X11; under Wayland the winit release that eframe
  0.38.1 uses neither places a window nor drops a panel between windows (O-88, ADR-0033).
- **Text layout and themes** (O-28, O-34), 2026-12-09: complex scripts are shaped and system fonts
  found, but egui 0.38.0 has no bidirectional text; visuals, fonts and text sizes switch at run
  time, while eframe passes on only the light or dark preference, and only on Windows (O-83).
- **Accessibility** (O-37), 2026-12-09 and 2026-12-18: NVDA and Narrator on Windows and Orca on
  Linux read every canvas node and both announcements; egui's widgets leave gaps in roles, names
  and values that `ui-kit` fills, and the selected state of a canvas object goes into its
  description (design system [08](../design/system/08-component-format.md) §2); on Windows
  Shift+Escape reaches the app from every focus tried. Open: a drop-down list's choice and value texts under
  Orca, an input method composing text, and VoiceOver, which waits for a Mac (O-74).
- **Emergency stop** (O-45), 2026-12-19: with the UI thread blocked and full queues, every stop
  reached its fake peer within 11 ms of the input (ADR-0011).

Decided by @greluc on 2026-12-20 (O-7): the stack is accepted on these results. The open items of
O-37 are verifications for `ui-kit` and no longer hold up this decision (ADR-0012 rule 7).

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
  are reached through ports ([04](../plan/04-architecture.md) §8);
- **reconsidering:** a finding that neither `ui-kit` nor an approved row of the register of egui
  deviations (design system [08](../design/system/08-component-format.md) §2) can absorb, and
  that puts the conformance target (O-36, ADR-0012 rule 3) or a rule of ADR-0011 out of reach, is
  answered by a new ADR that supersedes this one.

## Consequences

- One language and toolchain for core, UI, backends and tools; strong typing and the workspace
  lints catch whole classes of defects.
- Immediate-mode UI keeps view code simple, but undo, redo and change tracking live in the model
  ([04](../plan/04-architecture.md) §4.5), and a large plan needs retained GPU buffers instead of
  re-tessellating every frame (§7.2).
- egui and wgpu release often with breaking changes; upgrades are planned work (one pull request
  per egui release, with the docking crate in step), and each egui update checks the register of
  egui deviations again.
- The custom 3D pipeline costs more effort than an engine for scenery features (terrain, lighting,
  assets) and is accepted for a smaller, stable dependency tree.
- egui's widgets leave gaps in roles, names, values and states that `ui-kit` fills for every
  component (ADR-0012 rule 5); what it cannot fill is a row of the register of egui deviations,
  approved by @greluc.
- egui has no bidirectional text, so language packs in right-to-left scripts wait until it does
  (R-L10N-9, ADR-0006).
- eframe passes on neither high contrast nor text scaling, caret width or reduced motion, so
  `platform-native` reads them itself (O-83).
- Under Wayland the compositor places floating panel windows, and a panel moves between windows
  through "Move to…" (ADR-0033 rule 7); what R-UI-2 promises there is O-89.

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

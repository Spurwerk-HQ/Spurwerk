# Review of the initial plan

> **Doc type:** Historical record — review of 2026-12-07. Last reviewed: 2026-12-08.

Subject: the owner's initial plan "Projektplan: Modulares Open-Source Modellbahn-CAD,
Elektrik-Simulation & JMRI-Bridge" ([00](00-initial-plan.de.md)). The review checks it against the
goal stated by @greluc on 2026-12-07: **one tool that offers the complete functionality of
XTrackCAD, LiveRail and JMRI, extended by sensible features of other planning, management and
control programs, so that planning, simulation, building, operation and control of a layout are
in one hand.** Inputs: the plan, the tool survey ([02](02-tool-survey.md)), current crates.io
data, the Google Rust Style Guide (read 2026-12-07) and the conventions of the owner's repositories
basetool, p4kx and Tallyline. Corrections to this record are added as new dated sections.

## 1. Verdict

The plan has a sound core: Rust with egui and wgpu, a UI-free domain core, parser hardening,
local-first privacy and supply-chain care are all right and stay. As a plan for the stated goal
it is incomplete in scope and too coarse in structure:

- It covers **planning and electrical checking** well, the reference tools' other areas hardly:
  of JMRI only "turnouts, sensors, signals and throttles through a bridge", of XTrackCAD only the
  parameter-file import, of operation nothing beyond a train-physics crate.
- It has **no shared layout model**, **no operation logic** (blocks, routes, interlocking,
  automation), **no persistence design** and **no hardware abstraction**; hardware is reachable
  only through a separately running JMRI.
- Several **configuration details are wrong or outdated** (F16), and some security measures do
  not fit the protocols they are meant to protect (F17).

What changed is listed in §4; the open decisions are in the [register](../open-points.md).

## 2. Scope against the goal

| Area of the goal | Initial plan | Gap |
|---|---|---|
| Track planning (XTrackCAD) | 2D CAD, flex track, layers, parameter-file import, BOM as CSV/JSON | Layout import (`.xtc`), turnout designer, easement control, elevations and profile, helix, printing at 1:1, DXF/SVG/PDF, text and notes, background images, structures, train run mode and car inventory of XTrackCAD (see 02) |
| Electrical design (LiveRail) | Polarity, shorts, dead sections, reversing loops, boosters | Three-rail AC and catenary, DC components (diodes, switches), feedback sections, wiring and feeder lists, address plan, commissioning; "LiveRail" itself is not identified (F2) |
| Hardware and operation (JMRI) | JMRI bridge for turnouts, sensors, signals, throttles | Decoder programming and roster (DecoderPro), control panel (PanelPro), blocks, routes, signal logic, automation (Dispatcher, Warrants, LogixNG), operations (OperationsPro), timetables, fast clock, handheld throttles (WiThrottle), scripting |
| Simulation | Train physics on splines coupled to the electrics | Simulation as a first-class activity: virtual hardware, decoder behaviour, operating sessions, mixed real and simulated hardware, replay (added on the owner's request, 2026-12-07) |
| Building | BOM export | Shopping list against the Collection, prices, benchwork and roadbed, cut lists, 1:1 templates, wiring documentation, build tasks — a gap no existing tool fills (02) |
| Management | – | Rolling-stock Collection, decoders and CV backups, maintenance |
| Other tools' features | – | Plan checks with fixes, OMRIF, helix assistant, terrain, 3D printing exports, German signal systems, shadow stations, multiple command stations, booster management, and more (02, 03) |

## 3. Findings

Severity: **critical** (blocks the goal), **high** (major rework later if not fixed now),
**medium**, **low**.

### Scope

| ID | Severity | Finding | Change |
|---|---|---|---|
| F1 | critical | "Complete functionality" of three tools is not defined. JMRI alone is a 25-year-old suite with seven applications and dozens of hardware systems; the plan covers a small part of the three. Without a definition the goal can neither be planned nor reached | Feature parity per area with priorities in [03](03-requirements.md); the long tail of JMRI's hardware through the JMRI backend (O-19) |
| F2 | high | "LiveRail" is not identified in the plan; the survey could not establish which product is meant, so its features cannot be checked | O-18; the electrical requirements are derived from the goal stated in the plan |
| F3 | critical | Building, managing, operating and simulating are missing as activities; the tool would end where the reference tools JMRI and the control programs begin | Five activities on one Project ([04](04-architecture.md) §1.2); requirements R-BLD, R-COL, R-DEC, R-CTL, R-AUT, R-OPS, R-SIM |

### Architecture

| ID | Severity | Finding | Change |
|---|---|---|---|
| F4 | critical | No shared layout model: geometry, electrics, simulation, bridge and UI each describe the same turnout without a common identity | One layout model with stable IDs and facets (ADR-0002, 04 §1.2) |
| F5 | high | Five crates are too coarse for the scope; there is no place for the Project document, persistence, the Catalogue and Collection, control configuration, interlocking, automation, importers, exporters or the server | Crates by bounded context in five layers (ADR-0002, 04 §3) |
| F6 | medium | The plan attributes undo and redo to egui's immediate mode; immediate mode does not provide undo | Every edit is a command on the Project aggregate (04 §4.5) |
| F7 | critical | `core-simulation` mixes train physics with operation, and operation logic (blocks, routes, signals, interlocking, automation, timetables) is missing | `vehicle-dynamics`, `interlocking`, `automation`, `runtime`, `operations` (04 §3.4) |
| F8 | high | Hardware only through JMRI: every user must run JMRI (Java) in parallel; JMRI's JSON API offers no decoder programming and no control of Dispatcher or Warrants; German signal systems are barely defined in JMRI; an extra hop costs stopping accuracy. Every new open-source control project (Traintastic, DCCExpressHub, Trainmaster, JCS) uses its own hardware abstraction | Hardware ports with backends: Virtual layout, JMRI, then direct backends (ADR-0003) |
| F9 | high | The simulation is not behind the hardware interface, so automation cannot be tested exactly as it will run | The Virtual layout implements `hal` (ADR-0003, 04 §5.3) |
| F10 | high | "Physically correct current flow" promises circuit simulation but describes a connectivity check; the model covers neither three-rail AC, catenary, DC components (diodes, switches), feedback sections nor turnout-position-dependent faults, and reversing detection depends on turnout states | Conductor model; topological analysis live, quantitative analysis separate; reversing detection on the topology over all positions (04 §4.2) |
| F11 | medium | `glam` defaults to `f32`; at layout scale (tens of metres, tenths of a millimetre) accumulated transforms break connection closure | `f64` in the model, `f32` only on the GPU relative to a local origin (04 §4.1) |
| F12 | medium | The WebAssembly goal conflicts with `tokio`/`tokio-tungstenite`, serial ports and raw UDP/TCP, which browsers do not offer | Not a 1.0 goal; layers 0–2 stay wasm-clean (O-8) |
| F13 | medium | Tessellating with `lyon` every frame through egui's painter does not scale to large layouts; no spatial index for snapping and hit-testing | Retained GPU buffers per tile, level of detail, R*-tree (04 §7.2) |

### Technology and configuration

| ID | Severity | Finding | Change |
|---|---|---|---|
| F14 | medium | `cargo-fuzz` runs its sanitizers on a nightly toolchain; this conflicts with the stable-only rule of the owner's projects | O-15 |
| F15 | medium | A WebAssembly sandbox for scripts is named without a runtime; a full runtime (`wasmtime`) is a large dependency, and scripts must not bypass the interlocking | O-10; scripts act only through the runtime's API (04 §3.4) |
| F16 | high | `Cargo.toml`: `resolver = "2"` with edition 2024 (should be `"3"`); no `rust-version`; members do not opt into `[workspace.lints]`; `eframe` with `default-features = false` and only `wgpu`, `default_fonts` drops Wayland, X11 (no window on Linux), clipboard and AccessKit; every version is outdated (eframe 0.31 → 0.38, egui_dock 0.16 → 0.23, glam 0.29 → 0.34, petgraph 0.7 → 0.8, winnow 0.7 → 1.0, tokio-tungstenite 0.26 → 0.30); no `clippy.toml` allowing `unwrap`/`expect`/`panic` in tests; the lint set lacks `missing_docs`, `pedantic`, `indexing_slicing`, `print_*`, `dbg_macro` of the owner's other Rust repositories | Corrected in `AGENTS.md` "Rust conventions" and 04 §10; the workspace is created in M0 |
| F17 | high | TLS 1.3 with `rustls-tls-webpki-roots` cannot verify a LAN reverse proxy with a private certificate; JMRI's web server has no native TLS (to be re-verified in M3); the direct protocols (Z21, LocoNet over TCP, DCC-EX) have no authentication or encryption at all, so "TLS everywhere" cannot hold | Threat model with "trusted LAN segment", OS trust store or pinned certificate where TLS exists (04 §9.1) |
| F18 | low | Sigstore signatures do not replace operating-system code signing (Authenticode, Apple notarisation); without those, users meet warnings | O-11 |
| F19 | critical | Operational safety is not addressed: emergency stop, connection loss, unconfirmed commands, automatic track power | R-SAFE-*, 04 §5.2, §9.2 |
| F20 | high | Project format undecided ("JSON or SQLite"); no data scopes, schema versioning, migrations, atomic save or autosave | Data scopes (04 §2), ADR-0005 |
| F21 | medium | "100 % Rust" is not achievable for the binary (TLS crypto providers, bundled SQLite, system graphics and serial libraries) | "Our own code is Rust only", native code by registered exception (ADR-0001, 04 §11) |

### Process and roadmap

| ID | Severity | Finding | Change |
|---|---|---|---|
| F22 | high | Phases are cut by layer (core without UI, then solver, then UI); the first usable result comes in phase 3 | Vertical milestones with a usable result each ([05](05-roadmap.md)) |
| F23 | medium | No internationalisation, accessibility (polarity overlays by colour alone), printing, help or user guide | R-L10N, R-UI, 04 §7 |
| F24 | high | No requirement IDs, ADRs, open-point register, definition of done or test strategy | Adopted from basetool, p4kx and Tallyline: `AGENTS.md`, `docs/adr/`, `docs/open-points.md`, 03 with IDs, TDD, property, snapshot and fuzz tests |
| F25 | medium | Interchange limited to XTrackCAD parameter files | XTrackCAD layouts, OMRIF, JMRI roster and decoder definitions, timetable formats, CSV (R-IO) |
| F26 | high | `MIT OR Apache-2.0` is compatible with the goal, but the plan does not say how GPL data (XTrackCAD parameter files, JMRI decoder definitions, which are GPL-2.0-only) is handled; bundling them would be a licence violation | Licence analysis ([06](06-licence-analysis.md)) and ADR-0004: reimplement ideas, GPL material only at arm's length |
| F27 | medium | The name "RailCraft" collides with "Railcraft", a widely known Minecraft mod | O-1 |
| F28 | medium | 3D and clearance checks come last; clearance with real vehicle envelopes is a 2D computation that planners need early | R-CHK in the planning milestones; 3D later |
| F29 | medium | The build phase ends at a CSV parts list; wiring, feeder, cable and address lists, benchwork cut lists and build tracking are a gap in the whole market (02) and a chance to stand out | R-BLD |
| F30 | low | "Localhost only by default" for JMRI fits few real setups; JMRI often runs on a Raspberry Pi at the layout | Connections only to configured hosts, LAN by explicit choice (04 §9) |
| F31 | low | The Google Rust Style Guide is not referenced; the plan's `deny` on `panic` and `expect` is stricter than the guide, which the guide allows ("some codebases avoid panics entirely") | Adopted in `AGENTS.md` "Rust conventions" |

### Market findings that shape priorities

- **TrainController ends.** Freiwald Software stopped sales on 2026-06-30 and closed its business;
  version 10 and later need an online licence check. Many paying users look for a successor; an
  import path from TrainController layouts (format unverified) and familiar concepts (blocks with
  brake and stop markers, speed profiling) are worth prioritising.
- **German signal systems** are barely covered by JMRI (only an unfinished "DB HV 1969"); signal
  systems as data are a clear advantage in German-speaking countries.
- **Building support** has no competitor.
- **No mature Rust control application** exists; the niche is free.

## 4. What changed

| Initial plan section | Now in |
|---|---|
| §1 vision | `README.md`, 03 "Goal", 04 §1 |
| §2 technology | ADR-0001, 04 §10 |
| §3 crates and `Cargo.toml` | ADR-0002, 04 §3; `Cargo.toml` follows in M0 with the corrections of F16 |
| §4 security and privacy | `AGENTS.md` privacy gate and supply-chain rules, 04 §9 |
| §5 phases | [05](05-roadmap.md) |
| §6 local setup | `AGENTS.md` "Commands" (from M0) |

## 5. Open

All open decisions and verifications are in the [register](../open-points.md), in particular O-1
(name), O-4 (licence, default applied), O-7 (stack), O-18 (LiveRail) and O-19 (meaning of
"complete").

## 6. Corrections

- **Corrected 2026-12-07 (F2):** the completed survey identifies LiveRail as the product at
  liverail.io (planning, wiring, power-flow simulation and 3D; proprietary, first released in
  September 2026); its features are inventoried in [02](02-tool-survey.md) §1.2 and covered by
  R-ELC, R-SIM, R-SCN and R-BLD. O-18 now carries this as its default; @greluc confirms it.
- **Corrected 2026-12-07 (F17):** the JMRI backend is delivered in M5 of [05](05-roadmap.md), not
  M3, and the survey found no native TLS in JMRI's web server or its WebSocket JSON interface
  (02 §1.3); the measure of F17 stands.
- **Corrected 2026-12-07 (§5, F1, F12, F18, F26, F27):** @greluc decided the open points of §5 and
  others (register): the name is Spurwerk, short form SPWK (O-1, F27); the licence is
  GPL-3.0-or-later, so code from GPL-3.0-compatible sources may be ported after a check per source
  and only JMRI's GPL-2.0-only material stays at arm's length (O-4, F26); "complete" means full
  native parity in hardware, not the long tail through the JMRI backend (O-19, F1, R-HW-18); a
  browser version with the full feature set stays possible after 1.0 (O-8, F12); there is no
  operating-system code signing, only signed artefacts (O-11, F18). O-7 (stack) is decided after
  an M0 spike.
- **Corrected 2026-12-08 (F2, §5):** @greluc decided O-18 on 2026-12-07: LiveRail is the product
  at liverail.io (03 A6). The correction of F2 above and §5 still describe it as awaiting his
  confirmation.

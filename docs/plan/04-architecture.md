# System architecture

> **Doc type:** Living spec — binding (ADR-0001, ADR-0002, ADR-0003, ADR-0007 and ADR-0011,
> accepted on 2026-12-20). Last reviewed: 2027-01-02.

This document replaces §2–§3 of the initial plan ([00](00-initial-plan.de.md)); the reasons are
in the [review](01-review.md). Requirement IDs refer to [03](03-requirements.md), open points to
the [register](../open-points.md).

## 1. Overview

### 1.1 Quality goals

| Priority | Goal | Measured by |
|---|---|---|
| 1 | **Safe operation:** no automatic action that can crash trains or bypass the interlocking; the emergency stop works under all circumstances, on a path of its own that nothing can impede (hard requirement, ADR-0011) | R-SAFE-*; tests of the interlocking and the runtime against the virtual layout; the emergency-stop fault-injection suite and latency budget (R-SAFE-11) |
| 2 | **Correct analysis:** the electrical and geometric checks never report a faulty design as fine | property tests, a corpus of known wiring faults (R-ELC-*) |
| 3 | **Modular and replaceable:** one component or backend can be replaced without touching the rest; users extend the app with packages and, later, sandboxed extensions and companion programs ([07](07-modularity-and-extensibility.md), [08](08-extension-system.md)) | architecture test over crate metadata; narrow `api` modules; contract suites per extension point; the `minimal` build (R-EXT-1 to R-EXT-3) |
| 4 | **Responsive:** the plan canvas stays fluid on large layouts; the UI never waits for I/O | R-NF-1, R-NF-2; benchmarks |
| 5 | **Durable data:** Projects written today open in every later version | schema versions, migration tests from every released format (R-NF-6) |
| 6 | **Local-first and private:** no account, no cloud, no telemetry | privacy gate, data-flow inventory (§9) |
| 7 | **Usable and accessible:** one design system, built on researched UI and UX practice and accessibility standards; usable with keyboard, screen reader, high contrast and large text | R-UI-21 to R-UI-28; accessibility-tree tests, screen-reader tests, conformance statement (§7.8) |

### 1.2 Life cycle in one model

The tool serves five activities on **one Project** (`GLOSSARY.md`), not five applications:

```mermaid
flowchart LR
    Plan["Plan<br/>track, heights, 3D,<br/>electrical design"] --> Simulate["Simulate<br/>test runs, electrics,<br/>operations, capacity"]
    Simulate -- "design faults" --> Plan
    Simulate --> Build["Build<br/>lists, benchwork,<br/>templates, commissioning"]
    Build --> Operate["Operate & control<br/>panel, throttles,<br/>automation, operations"]
    Manage["Manage<br/>collection, decoders,<br/>maintenance"] --> Operate
    Manage --> Simulate
    Operate -. "feedback: faults,<br/>run hours" .-> Manage
    Operate -. "changes on the layout" .-> Plan
```

**Simulation is a first-class activity**, not a demo mode: a layout can be run, wired, signalled,
automated and timetabled before a single piece of track is bought, and the same control
configuration then drives the real layout unchanged (§5.3).

**One layout model, many facets.** A turnout is one object with one stable ID. Its geometry
(track plan), its conductors and frog switching (electrical design), its article (parts list),
its accessory address and motor (control configuration), its body (3D) and its industry spur
(operations) are facets that reference that ID. No crate keeps a private copy of another crate's
data; derived data (topology, electrical analysis, findings) is recomputed from the model and
never persisted as a second truth.

## 2. Data scopes

| Scope | Holds | Lifetime | Storage (proposed) |
|---|---|---|---|
| **Catalogue** | Track articles and the track systems they belong to (ADR-0030), turnout motors, signals and accessory decoders (R-LIB-11), manufacturers, scales and gauges, vehicle types, vehicle articles and set articles (ADR-0039), decoder definitions, signal systems, rule tables (NEM, NMRA), operator styles; every entry with its origin and licence, every value of our own data with its source and the date checked, every article without a price or a delivery status (ADR-0028, ADR-0055) | Shared by all Projects; read-only to a Project; updated by imports and own entries | JSON data sets (ADR-0054), through `store-catalogue`: the starter set next to the program, own entries and imports in the data root (§8.1); imported from XTrackCAD parameter files, JMRI decoder definitions, OMRIF, packages and user-made definitions |
| **Prices** | The prices the user enters or imports per brand and article number (R-BLD-1, R-BLD-14); never in the Catalogue (ADR-0028 rule 5) or a Project. Added 2026-12-24 (@greluc) | One set per user, shared by all Projects | Data root (§8.1), one JSON file with a schema version, through `store-prices` |
| **Collection** | The user's vehicles, decoders and CV backups, spare articles, photos, documents, purchase data, maintenance records, speed profiles, the camera tied to a vehicle (ADR-0044) | One per user, shared by all Projects | Data root (§8.1), through `store-collection`; a container of JSON parts with its photos and documents beside it, saved explicitly (ADR-0023, ADR-0041) |
| **Project** | One layout: track plan, heights, benchwork, electrical design, control configuration, scenery, timetables and operations data, references to Collection items, references to cameras at places on the plan (ADR-0044), the facets and objects of extensions (§4.6) | One file per layout | `.spwk`: ZIP container with versioned, Zstandard-compressed JSON parts (§6), through `format-project` |
| **Settings** | Preferences, hardware connections, cameras with their pinned certificates (ADR-0044), the folders and recording length for camera snapshots and recordings (ADR-0048), Depot connection settings (ADR-0029), window layout (the layout model of ADR-0033) | Per user and installation | TOML in the data root (§8.1), through `store-settings` |
| **Secrets** | Spurwerk Link private key (ADR-0026), pairing tokens of `server` clients and companion programs, Depot credentials and the signing key of each Depot pairing (ADR-0029 rule 6, ADR-0050), camera credentials (ADR-0044) | Per user and installation | Apart from the settings in the data root, through `store-secrets`; never in a backup (R-NF-17) or a log (R-NF-22) |
| **Package registry** | Installed packages and versions, the active version, granted capabilities, quarantine state, the hashes checked at activation, and the indexes the user added with their keys and the highest version accepted from each (ADR-0024) | Per user and installation | JSON in the data root, through `store-registry` |
| **Local state** | Autosave rings (R-NF-7), session recordings and session logs (R-SIM-9, R-OPS-6), the safety copies taken before an update or a restore, logs (R-NF-22), caches | Per user and installation | Data root, through `store-autosave`, `store-recording`, `backup` and the logging of `app` |

The Project embeds a snapshot of every Catalogue entry it uses, so it opens identically on a machine
without that Catalogue entry and survives Catalogue updates. Entries of third-party data are the
exception (O-23, ADR-0020 rule 1): the Project holds only a reference to each, with its origin,
article and version, and the Catalogue in the data root keeps every version that a Project on this
machine uses. On a machine without such an entry, each piece that uses it shows as a placeholder at
its place with its connections, and the app offers to import the entry from the user's installation
or a download the user starts at the original source. A Project references Collection items by ID; a
missing item degrades to a placeholder, never to an error. Added 2026-12-24 (@greluc, ADR-0061): a
track piece of an imported layout that matches no Catalogue article, or only one of another shape, is
stored in the Project as free track with its own geometry from the layout file and its origin; a
building without a matching article is stored as a drawing of its outline in its colours in the same
way.

**Spurwerk Depot.** Both the desktop and headless builds must support two-way exchange with
Spurwerk Depot before 1.0 (O-86, R-COL-11 to R-COL-13). The design
([ADR-0029](../adr/0029-spurwerk-depot-inventory-interface.md)) keeps the Collection usable
offline. Depot owns shared stock quantities and movements. The Collection links local items to
records by Depot instance, inventory, record kind and stable ID. A Catalogue article describes
a product. Planning with it neither creates an owned item nor moves stock. A Project opens
without Depot and contains no Depot connection details. @greluc decided the data flow and its
storage under O-87 on 2026-12-20 (§9.3 D7), and its TLS provider and verifier with O-14 and O-54
on 2026-12-21 (ADR-0046), and accepted ADR-0029 the same day.

**Provenance.** Every Catalogue entry records its origin (bundled, own, a package with its ID, or a
third-party installation such as XTrackCAD or JMRI) and its licence. An entry of third-party data,
imported from another tool's installation or download or taken from a package of third-party data,
is never embedded: a Project and every file that carries definitions (a Catalogue export, a package,
another program's layout format) keep only the reference, while documents that show the layout (PDF
plans, images, parts lists, DXF drawings) show its pieces like any drawing and name the origin of
their articles. Changed 2026-12-10 by @greluc (O-23): such entries were embedded with their licence
notice before. It is left out of the packages the app builds (07 §4.5) and of submissions to the
open article database (R-LIB-9, ADR-0020). Our own entries also record, per value, the kind of
source (a manufacturer with consent, the product, its packaging, its instructions, a product page,
a range overview, a measurement, derived), the source, the date checked and whether the value is
still `provisional` (ADR-0028 rule 1, ADR-0030 rule 5); the app shows a provisional value as such
(ADR-0030 rule 7).

## 3. Crates (Cargo workspace)

Crates are cut by bounded context (domain crates) and by technology (adapters). Every crate name
carries the prefix `spwk-` (O-1), for example `spwk-geometry`; the names below omit it. The binary
is `spurwerk`.

### 3.1 Layers and dependency direction

```mermaid
flowchart TB
    subgraph L4["4 Application"]
        app["app (binary, composition root)"]
        ui["ui, ui-canvas, ui-view3d, ui-panel, ui-kit,<br/>ui-translator-tools, ui-theme-tools"]
    end
    subgraph L3["3 Adapters and backends"]
        store["zip-reader, format-article, format-container, format-project,<br/>store-collection, store-catalogue,<br/>store-prices, store-settings, store-secrets, store-registry,<br/>store-recording, store-autosave, backup, data-root"]
        io["l10n, theme, document-layout, platform-native, audio,<br/>input-stop-devices, input-controllers"]
        ix["import-xtrackcad, import-wintrack, import-anyrail,<br/>import-rocrail, import-jmri,<br/>import-csv, import-dxf, interchange-omrif, export-print,<br/>export-cad, export-lists, export-image"]
        depot["Spurwerk Depot adapter"]
        ext["packages, extension-host"]
        hw["backend-z21, backend-jmri, backend-link,<br/>link-device-sim, transport;<br/>after 1.0: further backend-*"]
        srv["after 1.0: server, server-withrottle,<br/>server-z21, server-web, server-integration"]
    end
    subgraph L2["2 Engines"]
        eng["runtime, interlocking, emergency-stop,<br/>automation, vehicle-dynamics, virtual-layout,<br/>plan-check, layout-import, list-import, rules, session-log,<br/>document-builder, image-decoder, assistant-*"]
    end
    subgraph L1["1 Domain model and ports"]
        dom["attachment, geometry, catalogue, track, electrical,<br/>benchwork, scenery, control, rolling-stock,<br/>collection, operations, document, project"]
        ports["hal (hardware ports), ports-component,<br/>ports-platform, ports-connection,<br/>ports-storage, ports-interchange"]
    end
    subgraph L0["0 Shared kernel"]
        kernel["shared-kernel: IDs, units, Clock, Outcome, events"]
        link["link (spwk-link): Spurwerk Link,<br/>kind protocol"]
    end
    L4 --> L3 --> L2 --> L1 --> L0
    L4 --> L2
    L4 --> L1
    L3 --> L1
```

Rules (enforced from M0 by an `xtask` test over `cargo metadata`, which reads each crate's layer
and kind from `[package.metadata.spwk]` ([07](07-modularity-and-extensibility.md) §2.2), by
`pub(crate)` visibility and by `cargo-deny` bans):

- Dependencies point to the same or a lower layer, never upwards; no cycles; no dependency between
  two crates of an implementation kind (07 §2.2), such as two backends or two stores.
- Layers 0–2 use no UI, file-system, network, process, environment, async-runtime or FFI API, and
  read time only through `Clock`. They compile for `wasm32-unknown-unknown`, which keeps a later
  browser version with the full feature set possible (O-8, §8).
- Each crate exports only an `api` module (and `api::model` for types others must name); the rest
  is `pub(crate)`. No technology types (JSON DTOs, SQL rows, wire frames, egui types) cross a crate
  boundary. The one exception is a crate of kind `protocol` (07 §2.2): the types of Spurwerk Link
  reach `backend-link`, `link-device-sim`, `link-conformance` and the fuzz targets, and nothing
  else ([ADR-0026](../adr/0026-spurwerk-link-for-our-own-devices.md) rule 13).
- `app` is the only crate that creates threads, async runtimes and pools (§5.4), and the only one
  that depends on implementations of extension points (the implementation kinds of 07 §2.2:
  backends, connections, storage, platform services, importers, exporters, the Depot adapter,
  assistants, client protocols) and on `extension-host`. It composes them explicitly at start
  (ADR-0007, 07 §2.3).

### 3.2 Layer 0 — shared kernel

| Crate | Responsibility |
|---|---|
| `shared-kernel` | Stable object IDs, unit newtypes (`Length` in mm as `f64`, `Angle`, `Grade`, `Scale`, `Gauge`, `Voltage`, `Current`, `ScaleSpeed`, `DccAddress`, `AccessoryAddress`), the unit in which the user reads lengths, the CV number and value types, `Clock`, `Outcome` (new state plus events, or a refusal), the domain event base. Nothing used by fewer than two contexts. |
| `link` (`spwk-link`) | Spurwerk Link (ADR-0026), kind `protocol`: message types, the CBOR codec and the frame codec with their limits, versions and features, the Noise handshake, and the state machines of the session, the stop lane and the firmware update. `no_std`, no allocator, no I/O and no dependency on another crate of the workspace; built for `wasm32-unknown-unknown` and `thumbv8m.main-none-eabihf` and published on crates.io for device firmware. |

### 3.3 Layer 1 — domain model and ports

| Crate | Responsibility | Depends on |
|---|---|---|
| `geometry` | Curves in the plane: line, arc, clothoid, cubic Bézier; arc-length parametrisation, offset curves (rails, sleepers and roadbed edges are offsets of the centre line), transforms, bounding boxes, intersections. `f64` throughout. | kernel |
| `catalogue` | Model of Catalogue entries: track articles (geometry template, endpoints, conductors and their switching per turnout position, clearance data), vehicle types (length, bogie centres, overhangs, current draw), vehicle articles (manufacturer, article number or set article and position, vehicle type, each value known or unknown), set articles (their contents: vehicle articles, track articles and parts named only), accessory articles (turnout motors, signals, accessory decoders with their outputs, addresses and what they report), decoder definitions (CVs, functions), signal systems, rule tables, operator styles; each entry with its origin and licence (§2). The Catalogue aggregate: additions and edits (imports, the Catalogue editor, the turnout designer, `catalogue.add` of 08 §7) as commands with undo and redo. Pure model; importers and the reader of the Catalogue format live in layer 3. | geometry, kernel |
| `track` | The track plan: placed track pieces, endpoints and connections, layers, drawing objects and notes, heights and grade profiles, helices; the **topology graph** (paths through pieces, per turnout position) used for routing, block derivation and reversing detection. Editing operations as commands. | geometry, catalogue |
| `attachment` | A file that belongs to an object of the user's: named by the SHA-256 of its content, with its media type; an image without its metadata except orientation and colour profile, taken out without encoding it again (ADR-0005 rule 3, ADR-0041); the limits of a file. No I/O. | kernel |
| `electrical` | The electrical design and its analysis: conductor network derived from the track plan, insulated joints, feeders and wires, power sources (command station outputs, boosters, DC throttles, auto-reversers, frog polarisers, circuit breakers), feedback sections, power districts; analyses in §4.2. | track, catalogue |
| `benchwork` | Frames, legs, cross members and roadbed derived from the track plan; cut lists and sheet nesting input. | track, geometry |
| `scenery` | Terrain height field, structures and their placement, tunnels and portals; clearance obstacles. | track, geometry |
| `control` | Control configuration: blocks, signals and their signal system, routes (generated from the topology and edited), interlocking rules, accessory addresses and outputs, the object-to-backend map by connection ID (R-HW-12; the connections themselves are settings, and one unknown on this installation is shown for the user to assign), the control panel diagram. | track, electrical, catalogue |
| `rolling-stock` | Vehicles, decoders, CV sets with history, function mapping, speed profiles, trains and consists, maintenance records. In M1a it holds vehicles with their basic data (ADR-0069 rule 4). | catalogue |
| `collection` | The Collection aggregate: composes `rolling-stock` with spare articles, further item types, photos and purchase data (R-COL-*); holds its command history (undo and redo) and emits change events. Run hours and distances from operation arrive as commands (R-COL-3). In M1a it holds vehicles, which are added, changed and removed, several of them as one edit; the ID of a vehicle is never given again. | rolling-stock, catalogue |
| `document` | The typed document model (ADR-0013 rule 5): title, language, sections, headings, paragraphs, lists, tables, legends, figures with vector drawings or images and alternative texts (message IDs, the text the user stored with an image of their own, or the mark "decorative"), page templates, scale; and the export check of a document, whose findings (a missing title or language, a figure without an alternative text) each carry their fix (ADR-0013 rules 9 and 10). Knows nothing of PDF, SVG or egui. | geometry, kernel |
| `operations` | Fast clock, timetables, stations and tracks for operations, industries, waybills and car orders, train make-up rules; lighting scenes that follow the fast clock (R-CTL-17) and the passenger information derived from timetables (R-OPS-8). | track, control, rolling-stock |
| `prices` | The prices of the user (§2): exact amounts in a currency per brand and article number, reading them with either decimal sign, sums per currency, and changes with undo and redo (R-BLD-1). Knows no article and no Project. | kernel |
| `project` | The Project aggregate: composes the facets above and the facets and objects of extensions (§4.6), holds the command history (undo and redo), runs validation, derives the parts that the layout needs (R-BLD-1), compares them with a list from a file (R-IO-7) and emits change events for incremental recomputation. | the domain crates above except `collection` and `document` |
| `hal` | **Hardware ports** (ADR-0003): typed commands, events and capability descriptors for track power, emergency stop (the priority lane of ADR-0011 and the stops the hardware holds and reports, ADR-0032), locomotive control, accessories, feedback (occupancy, RailCom, transponders, vehicles identified per section, shown signal aspects and lamp faults), booster state, programming (service mode, programming on the main), fast clock, the command station's connection watchdog (ADR-0011 rule 7) and the protocol monitor (R-HW-20). Names vehicles and decoders by ID and uses kernel newtypes only. No I/O. | kernel |
| `ports-component` | The component descriptor, the declarative form model and the declared-view and contribution model shared by every extension point: views (forms, tables, trees, charts, text, images, overlays in layout coordinates), canvas-tool interaction primitives, commands with menu places, panels, inspector sections, control panel elements and throttle layouts ([07](07-modularity-and-extensibility.md) §2.1, [08](08-extension-system.md) §8). `ui-kit` renders it; `extension-host` adapts extensions to it. | kernel |
| `ports-platform` | Platform services: the file service (open and save through the platform's dialog or portal, atomic save as a temporary file and a rename, §6), the data root resolved once at start (§8.1), the platform's accessibility settings and their changes (§7.8), the native menu bar from a description of the menus with command IDs, texts, states and shortcuts (ADR-0056 rule 2), workers, timers and audio output. | kernel |
| `ports-connection` | The connection port: byte streams to a configured peer, reconnect and timeout events, and a priority write path that bypasses the connection's queue for the emergency stop (§5.2). | kernel |
| `ports-storage` | The storage port: persistence of one scope of §2 as byte streams through the file service, with schema version and migrations; and the installed-content port through which `packages` hands the content of one package kind to its reader (07 §2.3). | project, collection, catalogue, kernel |
| `ports-interchange` | Importer, exporter and assistant ports with their descriptors (file types, parameter forms). The Depot port exchanges typed queries, records, revisions and outcomes (07 §3.1). | project, collection, catalogue, document, ports-component |

The `ports-*` crates are the other **extension points** (ADR-0007, [07](07-modularity-and-extensibility.md) §3),
cut by extension point so that an implementation depends only on what its port names: traits and
types only, no I/O.

### 3.4 Layer 2 — engines

| Crate | Responsibility |
|---|---|
| `plan-check` | Rule-based checks of a Project (radius, grade, clearance with real vehicle envelopes, track centres, aisle width, height clearance, table edges, unconnected endpoints, joints, vertical alignment, building and operational design) against rule tables from the Catalogue; every finding carries a reason code, a severity and, where possible, a proposed fix; the findings the user ignored are kept with their locations in the Project (R-CHK-*). |
| `vehicle-dynamics` | Train movement along topology paths: acceleration and braking from speed profiles, train length, coupling. Deterministic for a given seed and time step. Holds the port of the simulation-model extension point (vehicle, decoder, component and fault models; 07 §3.1) with the built-in vehicle and decoder models. |
| `virtual-layout` | The **Virtual layout**: a hardware backend (kind `backend` in layer 2) that implements `hal` by moving simulated vehicles (`vehicle-dynamics`) on the track plan, powering them according to the electrical design (dead sections stop them, a short trips the booster) and reporting simulated feedback; the built-in fault models (R-SIM-10). Simulation models run within a deadline per step, and its stop lane works apart from its time step (§5.3). |
| `interlocking` | Route state machine (requested, set, locked, occupied, released section by section), conflict and flank protection, overlaps, signal aspect derivation; built-in operating-rule sets per interlocking type (R-CTL-21), among which an operator-style package only selects (07 §4.2). The safety core of operation; no I/O, exhaustively tested. |
| `emergency-stop` | The emergency-stop latch (idle, triggered with the input that triggered it, per backend sent, confirmed or lost, released by the user) and the decision logic of the watchdogs over the UI and runtime heartbeats (ADR-0011, R-SAFE-8 to R-SAFE-11). Hands the stop to every backend's priority lane through a slot of its own per lane, never waiting on one lane before the next, and publishes its state on a latest-value channel (§5.2). Part of the safety core; depends on no other engine; no I/O, exhaustively tested. |
| `automation` | Block-based automatic train control for the trains in automatic or timetable mode, and protection for trains in manual-with-protection mode (§4.3, mixed operation): route requests, stopping at the right point from speed profiles and feedback, shadow-station management, timetable execution. Requests go through `interlocking`; it never commands a turnout or signal directly. |
| `runtime` | The **operation runtime**: the event loop that owns the live state of the layout (occupancy, turnout positions, aspects, train locations, the fast clock and its synchronisation with command stations, R-CTL-12), feeds hardware events into `interlocking` and `automation`, routes their commands to the backends by the object-to-backend map (R-HW-12) and publishes state snapshots. It is the only holder of the backends: decoder programming (R-DEC-2), commissioning steps (R-BLD-8) and speed-profile measurement runs (R-DEC-6) are its public commands. It follows the latch's state and refuses driving and track power while a stop is latched. It emits its event log for `session-log`. Runs without a window. |
| `rules` | Event rules and sequences without programming (R-AUT-8): conditions, actions and timers as data, evaluated on runtime events, acting only through the runtime's public commands, subject to the interlocking. Its conditions and actions are an extension point; user scripts (R-AUT-9) implement it as extensions run by `extension-host` (ADR-0057). A condition that a script answers is asked without waiting: its answer arrives as an event, the built-in conditions are checked again, and without an answer in time the rule does not act (ADR-0059 rule 11). |
| `session-log` | The session log and statistics from the runtime's event log: punctuality, run hours and distances per vehicle, which go as commands to the Collection (R-OPS-6, R-COL-3); the recording of a session that `store-recording` keeps and replay feeds back to the runtime (R-SIM-9, R-SIM-15). |
| `image-decoder` | Pixels of the JPEG and PNG images that the user attached: as stored for a PDF, and small and upright for the screen. Pure computing on untrusted input, with a fuzz target. |
| `layout-import` | Turns the layout that an importer read into a Project: finds the article of each piece by manufacturer, number, scale and shape, makes free track of every other piece with its origin (ADR-0061), keeps joints, layers, drawings and notes, and tells the preview what became of what (R-IO-2, R-IO-17). |
| `list-import` | What the columns of a list from a file hold, as recognised and as the user corrects it; finds the article of each row under any of its numbers, and tells the preview which prices are new, replaced, unmatched or unreadable; reads the parts of a list in the same way, with one entry per article and the text of the file for an unknown one (R-IO-7, R-IO-17). |
| `document-builder` | Builds the `document` of every printable kind of R-IO-12 from the Project, the Collection and the analyses: lists, tables, plans and 1:1 templates, data sheets, timetable documents, reports, with alternative texts as message IDs (ADR-0013). |
| `assistant-*` | One crate per built-in assistant behind the assistant port: helix (R-TRK-8), automatic connection (R-TRK-23), benchwork outline (R-TRK-24) and pier ramps (R-TRK-25), M2; turnout designer (R-TRK-9) and benchwork (R-BLD-3), M8. Each returns commands and never edits directly. |

### 3.5 Layer 3 — adapters and backends

| Crate | Responsibility |
|---|---|
| `format-article` | The JSON form of an article, which the Project format and the Catalogue's data sets share (ADR-0054 rule 12): numbers, names, sources, track systems, measures and geometry, with the unit in the name of every field. |
| `format-container` | The container that the Project and the Collection share (ADR-0005, ADR-0023 rule 1): the archive of stored entries, the Zstandard frame of each part, the owners and schema versions of the parts, forward-only migrations and the limits for untrusted input. It works on byte streams and knows no scope; each format has its own manifest and its own parts. |
| `zip-reader` | Opens ZIP archives from others for the readers that need Deflate, such as the importer of XTrackCAD's `.xtce` (added 2026-12-26): it checks the number of files before it keeps their directory, refuses two files with one name and an archive with a second directory, and counts what comes out of a file. |
| `format-project` | The Project format (§6, ADR-0005): the manifest, the parts with their schema versions and migrations, and the attachments, in the container of `format-container`; also reads Project templates from packages. Works on byte streams only; atomic save is the file service's (`ports-platform`). |
| `store-collection` | Persistence of the Collection: the container of JSON parts, the photos and documents beside it and the removal of unreferenced files (ADR-0023, ADR-0041). In M1a the container has the part `vehicles`, in the file `collection/collection.zip` of the data root. A file that is damaged, that another version wrote or that cannot be read is never replaced on its own: the Collection can then only be read. When the user asks for it, the newest version that can be read takes the place of a damaged file, which stays beside it as `collection.unused.zip`, further ones with a number. |
| `store-catalogue` | The Catalogue's data sets (ADR-0054): reads the starter set next to the program, reads and writes own entries and imports in the data root, each import a file of its own with every version kept until the user removes it; and the reader of every Catalogue package kind (07 §4.2), with limits for untrusted input; keeps each entry's origin and licence (§2). |
| `store-prices` | The prices of the user as one JSON file in the data root, each amount as text so that no reader rounds it (R-BLD-1). A file it cannot read is kept as `prices.unused.json` when the next save replaces it; one of a newer schema version is never replaced. |
| `store-settings` | The settings as TOML in the data root. A file it cannot read or convert leaves the defaults in force and is kept as `settings.unused.toml` when the next save replaces it; a file of a newer schema version is never replaced. Entries it does not know survive a save. |
| `store-secrets` | Secrets (§2) apart from the settings; never in a backup or a log. Depot credentials are protected by the operating system: DPAPI, the Keychain, the Secret Service or the Flatpak's secret portal; on Linux without a keyring a file only the user can read, after the user confirms it; otherwise persistent pairing is refused (ADR-0029 rule 6). The signing key of a Depot pairing is protected the same way; `store-secrets` signs with it and never hands it out (ADR-0050 rule 4). |
| `store-registry` | The package registry (§2): installed packages and versions, the active version, granted capabilities, quarantine state, the hashes checked at activation (07 §4.3, 08 §9.2), and the indexes the user added with their keys and the highest version accepted from each (ADR-0024). |
| `store-recording` | Session recordings and session logs in the data root (R-SIM-9, R-OPS-6). |
| `store-autosave` | The autosave ring per Project and that of the Collection, and the offer after a crash (R-NF-7, §6). |
| `backup` | Backup archives (R-NF-17, R-NF-18, §6): writes the chosen parts through the storage port of each store, which `app` passes it, leaves secrets out, reads an archive as untrusted input with limits and a fuzz target and checks every checksum before it unpacks a part into the folder that `app` gives it. `data-root` exchanges the folders at the next start and keeps the replaced ones as the safety copy (§6). |
| `data-root` | The layout of the data root and its schema version (§8.1); the order of the stores' migrations, run through the storage port, at the first start after an update, after the safety copy of the affected parts (R-NF-16); the removal command where no uninstaller of ours exists (R-NF-15). |
| `user-packs` | The theme and language packs that a user puts into the data root (§7.6, §7.7): reads them from a folder or a ZIP file with the limits and path rules of ADR-0005 rule 5, installs, replaces and removes them, and leaves the earlier version in place if a step fails; writes a template into a new folder; finds the font of a language among the system's and looks through every font before the UI draws with it. What a pack says is the business of `theme` and `l10n`. |
| `platform-native` | The native platform services of `ports-platform`: the file service with atomic save (temporary file and rename; in the Flatpak in the folders the file-chooser portal granted, verified with O-49), the data root from the known-folder API, the XDG paths, the bundle folder or the portable marker and the `SPWK_` override (§8.1), the accessibility settings from WinRT `UISettings` and `AccessibilitySettings` on Windows, the XDG settings portal on Linux and `NSWorkspace` on macOS (§7.8, O-83), the menu bar of macOS with `muda` (ADR-0056), the dialogs for files (`rfd` on Windows and macOS, the desktop portal on Linux), workers and timers. A browser build adds a second implementation (§8). |
| `audio` | Audio output for announcements and simulated sound (R-CTL-14, R-SIM-14) behind `ports-platform`; a native-code candidate (§11). |
| `input-stop-devices` | Dedicated emergency-stop devices (R-SAFE-10, O-69): USB push buttons and foot switches at the computer from M5, and buttons of game controllers assigned as a stop from M8b. `app` runs it on a thread of its own, and it puts every trigger, and the loss of an enabled device, on its own channel to the latch, never through the runtime or the UI (ADR-0011). A device that types a key counts only where this thread reads it. |
| `input-controllers` | Game controllers and USB joysticks as throttles (R-CTL-20), sending throttle commands to the runtime; a button assigned as a stop reaches the latch through `input-stop-devices`, never through the runtime. |
| `l10n` | UI languages (§7.6, ADR-0006): typed message IDs, the bundled `en-GB` and `de-DE` packs, loading, checking and installing language packs with limits for untrusted input, per-message fallback, formatting conventions, template export. Used by the UI and by `document-layout`. |
| `document-layout` | Sets a `document` on pages in the words of one language, in the print style of `theme`: line and page breaks, table header rows that repeat, the title block, and the structure that a file carries beside its marks. The writers of `export-print`, `export-image` and the print preview in `ui` all draw its result, and an export writes the very document that its preview showed, so that they cannot differ (ADR-0013 rule 5). |
| `theme` | Themes (§7.7, ADR-0010): typed design-token IDs, the bundled theme packs with the commented default theme, loading, checking and installing theme packs with limits for untrusted input, inheritance along the base chain, contrast checks with the safety-token fallback, template export, token aliases across schema versions; the tokens of the print style, which no theme changes (rule 11). Used by every UI crate and by `document-layout`. |
| `packages` | Packages (ADR-0008, ADR-0024, 07 §4): manifest and envelope checks with the archive limits of ADR-0005, verification of the index signature, the index version and the hash of every package, install, update with the previous version kept, removal, the index client over a connection (R-LIB-8). Hands installed content to the readers only through the installed-content port of `ports-storage`, which `app` wires (07 §2.3); packages the app builds leave out Catalogue entries imported from a third-party installation (§2, 07 §4.5). |
| `extension-host` | Extensions (ADR-0008, ADR-0057, [08](08-extension-system.md)): runs each in the sandbox, `wasmtime` with its Pulley interpreter, in a process of its own with limits (the app's own program in another role, connected over a local socket, ADR-0058), starts and ends these processes on demand, reads their messages as untrusted input, checks interface version, granted capabilities and everything they return, and adapts each extension to the port it implements (check rule, importer, exporter, assistant, rule condition or action, simulation model, UI contribution), to the facets and object kinds it defines (§4.6) and to the services it offers other extensions. Never on the UI or runtime thread. Split before extension stage 1 (08 §15) into the sandbox with its limits, the crate that loads the bundled interpreter's bytecode (the only `unsafe` of our crates, ADR-0058 rule 3; no crate but these two names `wasmtime`), the handling of the processes, the capability broker with the services between extensions, and one adapter crate per extension point. |
| `import-xtrackcad` | XTrackCAD parameter files to Catalogue entries; XTrackCAD layouts to Projects (R-IO-1, R-IO-2). |
| `import-wintrack` | WinTrack plans to Projects (R-IO-8a, ADR-0060, ADR-0062, ADR-0064). |
| `import-anyrail` | AnyRail plans to Projects, and the articles of their track to Catalogue entries (R-IO-8b, ADR-0068). |
| `import-rocrail` | The locomotives and cars of Rocrail plans to vehicles for the Collection, with the count of everything else (R-IO-11). |
| `import-jmri` | JMRI decoder definitions, roster entries and signal systems from the user's JMRI installation (R-IO-4). |
| `import-csv` | CSV imports of lists and the Collection (R-IO-7, R-COL-2), and JSON imports of rolling-stock data (R-COL-7). |
| `import-dxf` | DXF imports of a room outline and of manufacturer turnout templates (R-IO-6). |
| `interchange-omrif` | OMRIF import and export (R-IO-3). |
| `export-print` | Renders a `document` from `document-builder` to PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF, with a writer of its own on `pdf-writer` (ADR-0034), the bundled fonts embedded as subsets, only while the export check finds nothing open; and to SVG of one page, whose texts stay texts and name the bundled fonts without embedding them, with the title, the language and the alternative texts (ADR-0013 rules 9 and 12); plans and 1:1 templates on tiled pages with alignment marks (ADR-0013, §6.1). The print preview in `ui` renders the same `document`. |
| `export-cad` | DXF for roadbed, benchwork and panel fronts (CNC and laser), STL and 3MF for 3D printing (R-BLD-11), glTF of the layout (R-SCN-8). |
| `export-lists` | Parts, shopping, wiring, feeder, address and cut lists as CSV and JSON, and as CSV a parts list from a file and its comparison with the plan, each published in `docs/spec/`; their printable form is a `document`. |
| `export-image` | PNG of the plan (R-IO-5), which the crate draws itself from the page of `document-layout` at 300, 150 or 96 pixels per inch as the user chooses, on large paper with at most 40 million pixels, without a graphics card and with the same bytes for the same document; and image sequences of the 3D view (R-SCN-6), from the raster images the 3D view renders; with the title and the alternative text as `iTXt` chunks (ADR-0013 rule 12). Corrected 2026-12-24: the plan does not come from the raster image of the 2D view, because every writer draws the document that the preview shows (ADR-0013 rule 5). |
| Further importers and exporters | One crate each when built: timetables (FPLedit, XPLN, CSV, JMRI; R-IO-9), JMRI and Rocrail panel files (R-IO-10), JMRI roster export and operations files (R-IO-16), glTF of own structures (R-SCN-8); projects of other control programs and command-station vehicle lists (R-IO-11) and other planning programs' layouts (R-IO-8) only where the format is documented or after O-21. |
| `transport` | The native connections behind `ports-connection`: UDP for the Z21 and WebSocket for JMRI from M5, with TLS once O-14 is decided (ADR-0031); USB through `nusb` with bulk endpoints for the main lane and interrupt endpoints for the stop lane, and TCP, for Spurwerk Link (ADR-0026); after 1.0 serial and MQTT to brokers the user enters (R-HW-16); reconnect and timeouts. Every connection has a priority write path for the emergency stop: a lane thread outside the shared I/O runtime that takes the connection from the queue writer at the next frame boundary (§5.2). mDNS discovery queries run only while the connection dialog is open (R-HW-15, §9.3 D5). |
| `backend-link` | Spurwerk Link behind `hal` (ADR-0026): translates between the protocol and the hardware ports, runs the Noise session over IP and the pairing over USB, writes the stop lane and the heartbeat through the priority write path, and offers the protocol monitor (R-HW-20). Real hardware before 1.0 is reached through it and the Z21 and JMRI backends (ADR-0031). |
| `link-device-sim` | A Spurwerk Link device in memory, kind `connection`: serves the protocol over an in-memory connection and drives the `hal` implementation `app` gives it, in M4 the virtual layout, so that `backend-link` and the conformance suite run against it unchanged (ADR-0026). |
| `link-conformance` | The conformance suite of Spurwerk Link, kind `support`: greeting, versions and features, stop, heartbeat and watchdog, reconnect, firmware update and limits, against `link-device-sim` in CI and against a device through `SPWK_HARDWARE_TEST` (ADR-0026). |
| `backend-*` | One crate per protocol family behind `hal` (ADR-0003): `backend-z21` (R-HW-4) and `backend-jmri` over JMRI JSON (R-HW-3) in M5 (ADR-0031, ADR-0067); after 1.0 (ADR-0025) direct backends for the other systems JMRI supports (R-HW-18) by the order in [05](05-roadmap.md), and a generic backend for self-built nodes over MQTT and a documented serial text protocol (R-HW-16). Each receives its connection by constructor, translates between its wire protocol and `hal` and nothing else (anti-corruption layer), and offers a protocol monitor (R-HW-20). Its priority lane writes the emergency stop through the connection's priority write path; it keeps at most the frames its peer processes in 20 ms below the app; after a stop it drops queued drive and track-power frames and refuses new ones until the latch is released (ADR-0011). |
| `server` | The core of the optional network services for other clients: listeners, binding (off by default, loopback until the user enables the LAN, R-SEC-5), pairing, rate limits, TLS, and the client-protocol port. Each listener recognises a client's stop message on its own thread before any parsing queue or rate limit and puts it on its own channel to the latch; stop messages are exempt from rate limits (§5.2). The mDNS advertisement of each service, with a switch of its own, off by default, and only while the service is reachable on the LAN (§9.3 D6, O-53). The interface of the server variant (§8). |
| `server-withrottle` | After 1.0 (ADR-0025): a WiThrottle-compatible server for handheld throttle apps (R-CTL-3). |
| `server-z21` | After 1.0 (ADR-0025): a server for the Z21 app and the WLANmaus (R-CTL-4). |
| `server-web` | The web interface of the server variant and the web control panel (R-CTL-13), serving several operating positions at once (R-CTL-25); its technology is O-48. |
| `server-integration` | The integration API for companion programs (R-EXT-20, ADR-0009, O-33). |

Corrected 2026-12-21. ADR-0029 is accepted. The **Depot adapter** implements the dedicated port in `ports-interchange`. It initiates
authenticated HTTPS requests to the configured Depot service, including requests for changes
made there, and transfers photos and documents in pieces (ADR-0029 rule 8). It opens no
network listener. Both builds use the same implementation; in the headless build the operator
works with it through `spurwerk-headless console` (§8). Only this adapter handles the Depot wire
format. It has no access to the operation runtime, `hal` or the
emergency-stop path. The general integration API for companion programs remains after 1.0
(O-33). The restriction on third-party programs and command stations in ADR-0025 stands, apart
from the Z21 and JMRI backends of ADR-0031.

Corrected 2026-12-17: M5 uses `store-secrets` for the computer's Spurwerk Link private key
(ADR-0026 rule 9). Pairing for clients of `server` comes after 1.0 (ADR-0025).

### 3.6 Layer 4 — application

| Crate | Responsibility |
|---|---|
| `ui-kit` | Implements the design system (§7.8, R-UI-23) with Flieder UI styling. Keep existing controls, including table and tree, until their Flieder variants cover the contracts (§10). Supplies the resolved theme, icons, object identities and accessible names. Renders the declared views and contributions of `ports-component`. Draws the menu bar in the window on Windows and Linux from the same description that `platform-native` turns into the macOS menu bar (ADR-0056). |
| `ui-translator-tools` | The language selector with each language's completeness, template export, pack check and reload (R-L10N-6 to R-L10N-8), on top of `l10n`. |
| `ui-theme-tools` | The theme selector, gallery, theme check and theme editor (R-UI-17, R-UI-18), on top of `theme`. |
| `ui-canvas` | The 2D plan viewport (§7.2): wgpu paint callback, retained tessellation, level of detail, spatial index, tools and overlays. |
| `ui-view3d` | The 3D view (§7.3). |
| `ui-panel` | Control panel and throttles; usable with touch. |
| `ui` | The workbench: docking layout with its floating panel windows and layout model (ADR-0033), the five activity workspaces (Plan, Simulate, Build, Manage, Operate), inspectors, dialogs, workflows, the print preview of a `document` (ADR-0013 rule 5), and the notice of §5.2 while no stop input outside the UI thread is enabled. Views are functions of an owned state value; commands go through channels. |
| `app` | The binary: composition root with one Cargo feature per optional component (feature sets `full`, `headless`, `minimal`; 07 §2.4), the threads and runtimes of §5.4, backend selection, startup self-test, logging into the data root in the line format of §6, rotated, size-limited and free of personal data and secrets (R-NF-22). |

Support crates: `testkit` (fakes of every port, the contract suite of every extension point,
builders for test layouts, the virtual layout in fast-forward), `xtask` (repository checks), `article-tool`
(the program `spurwerk-articles`, which computes and checks the data sets of the article database with
the code of `catalogue` and `store-catalogue`, ADR-0054 rule 7; released for that repository, not part
of a package), fuzz
targets (§12), and `path-helper`, whose two binaries are the Windows MSI's `PATH` helpers on
msi-path-guard, one per installer ID, without `unsafe` of their own (§8, §11, ADR-0043 rule 1).

### 3.7 Components and extension points

Backends, connections, stores, platform services, importers, exporters, check rules, assistants,
event-rule conditions and actions, simulation models, client protocols and UI contributions are
**components behind extension points** (ADR-0007): each implements one port, carries a descriptor
the UI lists it by, passes its extension point's contract suite, and is composed explicitly by
`app`; optional components can be left out of a build and switched off at run time. Users extend
the app with **packages** of data and with **sandboxed extensions** (stage 1 and user scripts in
1.0, further kinds after it, O-32) that implement the
same ports, add facets and object kinds to the model and offer services to each other (ADR-0008),
and with **companion programs** over the integration API (ADR-0009). Components, extension points
and packages: [07](07-modularity-and-extensibility.md); the extension system with its sandbox,
capabilities and protection against failure and data corruption: [08](08-extension-system.md).

## 4. Domain model (key decisions)

### 4.1 Track geometry and topology

- Coordinates are millimetres in layout space as `f64`. Positions on the GPU are `f32` relative to
  a local origin per tile, so precision does not depend on the layout size. An endpoint holds
  position, direction and height; a connection joins two endpoints whose position and direction
  agree within a tolerance from the settings.
- A Track piece is an instance of a Catalogue article (template plus transform) or a free piece
  (flex track, a custom turnout). The template is the geometry stored with the article, endpoints and
  paths; `catalogue` computes it from the maker's measures when an article is created or checked,
  never while planning (ADR-0054 rule 7). Clothoids are evaluated exactly (Fresnel integrals) and
  converted to arcs or Béziers only for rendering and export.
- The **topology graph** has one node per connection and one edge per path through a track piece;
  a turnout's paths carry the position that enables them. Routing, block derivation, height
  profiles along a route and the reversing detection (§4.2) all run on this graph, never on the
  drawing.
- `track` derives the signed grade from the height profile (R-TRK-7). For a constant grade,
  use `100 × change in height / horizontal distance` in the same units. Measure distance along
  the centre line in plan, following every curve and turn of a helix. Where grade varies, use
  the local slope so a short steep stretch remains visible even between ends at the same height.
  With missing heights or zero horizontal distance, report the grade as unavailable.
  Working out the heights between the set ones makes at most 1,000,000 links between joints, one for
  each joint on a line and three at a turnout, and stops at a joint with more than 200 neighbours;
  ends beyond that have no height.
- `plan-check` compares the magnitude of the unrounded grade with each applicable maximum
  (R-CHK-1, R-CHK-1a). If no gauge limit applies, report that gap and still check the Project
  maximum. Keep the curve allowance of R-CHK-13 separate from the geometric grade.

The definition of grade follows [FRA report DOT/FRA/ORD-23/21](https://railroads.dot.gov/sites/fra.dot.gov/files/2023-08/Track%20Geometry%20Report%20Lit%20Survey.pdf#page=18),
p. 8 (August 2023). The [MOROP standard NEM 101](https://www.morop.org/images/NEM_register/NEM_E/nem101_en_2025.pdf),
2025 edition, §2, gives recommendations by standard or narrow gauge and by track use (main line,
branch line or station). Apply a recommendation only where both match and label it as a
recommendation (ADR-0021 rule 2). Both sources checked on 2026-12-17.

### 4.2 Electrical design and analysis

- Every track piece has **Conductors** from its article (two rails; centre studs for three-rail
  AC; catenary where present) and internal switching that depends on the turnout position (frog
  polarity, point contacts). A connection joins matching conductors unless an insulated joint
  interrupts one. Feeders, wires and components (power sources, switches, diodes, relays,
  auto-reversers, circuit breakers, current detectors) complete the network.
- **Topological analysis (live, R-ELC-3 to R-ELC-8):** for the current turnout positions, a
  union-find with parity assigns every conductor segment a polarity terminal of its source.
  A parity contradiction is a short circuit, a segment without a source is dead, and a conductor
  reached by two sources is a district boundary that must be insulated. Analysis is incremental:
  an edit recomputes only the affected components.
- **Reversing detection (R-ELC-6)** runs on the topology graph over all turnout positions: a cycle
  that maps the left rail onto the right rail is a reversing figure. The design is then checked for
  a reversing section that is insulated at both ends, switched by an auto-reverser or a turnout
  contact, and longer than the longest train that will use it.
- **Position-dependent checks (R-ELC-7):** each turnout position is evaluated for frog shorts and
  dead sections; combinations are explored per component, bounded by the settings, and reported
  with the positions that cause the fault.
- **Quantitative analysis (R-ELC-10):** nodal analysis over wire and rail resistance with
  Vehicle current draw from the Collection gives voltage drop and booster load. It is a separate
  step, because the topological analysis must stay real-time.
- The same model drives the **Virtual layout** (a vehicle bridging an insulated joint between
  different Polarities trips the booster) and the **commissioning** of the real layout
  (R-BLD-8: test each power district and feedback section in turn and compare with the design;
  assign feedback channels from the wiring plan and check them with a run of a RailCom vehicle).

### 4.3 Control

- A **Block** is derived from feedback sections and signals and can be edited. **Routes** are
  generated from the topology between signals or block boundaries and then edited.
- The **Interlocking** checks conflicts (shared turnouts or crossings in different positions,
  opposing routes, flank protection, overlaps) before it sets a route, locks it, and releases it
  section by section behind the train.
- **Signal systems** are Catalogue data (aspects, rules, speed meanings), so German Hp/Vr, Ks,
  Hl, Sh and Zs signals as well as other countries' systems are definitions, not code.
- **Reported state.** A feedback section reports the vehicles identified in it, wagons included,
  or that it is occupied, not identified (R-HW-23); the runtime groups identified vehicles into
  the train that holds the Block. A signal reports its shown aspect and failed lamps (R-HW-24);
  the interlocking compares that report with the commanded aspect and treats a mismatch, a missing
  report or a failed lamp as a fault, with the signal at its most restrictive aspect.
- **Mixed operation.** Every train has a control mode that can change while it runs: **manual** (a
  throttle drives it, the runtime only tracks it), **manual with protection** (a Throttle drives it,
  the runtime stops it before a signal at danger or an occupied block), **automatic** (block to
  block, by destination or at random), **timetable** (automatic, driven by the timetable) and
  **script** (a user script that has taken the train over drives it, always with the protection of
  "manual with protection", ADR-0059 rule 9). The runtime tracks every train in every mode from
  feedback and Throttle commands; automatic trains treat blocks held by manual trains as occupied
  and never route into them. A hand-over between modes happens only at a standstill or at a block
  boundary the interlocking accepts, so a train is never controlled by two of a throttle, the
  automation and a script. The user can take a train back from a script at any time: a stop works at
  once, the hand-over at the next such point.

### 4.4 Rolling stock and operations

- A Vehicle has a type (dimensions, bogie centres, overhangs, current draw), at most one
  mobile decoder (definition, address, CV values with their history) and a speed profile.
  Store model dimensions in millimetres with source, measuring points and configuration
  (R-COL-10). A Vehicle can override its type without changing another Vehicle. Keep the
  fitted couplings, pantograph positions and working contact wire height with the measurements.
- The required clearance envelope records left and right offsets by height relative to the
  track centre line and rail head, with a stated direction. Keep straight and curved profiles
  distinct. For each radius and curve direction, account for inward body throw, outward end
  swing and margins once. Compare the selected envelope with the actual opening in the Project.
  Missing data cannot establish a fit.
  Vehicle dimensions feed the clearance check (§3.4 `plan-check`) and train lengths feed the
  reversing-section and Block-length checks.
- Operations data (fast clock, timetables, industries, waybills) references track locations and
  Vehicles by ID.

### 4.5 Editing

Every change to a Project is a command on the `project` aggregate that returns an `Outcome`: the
new state plus events, or a refusal with a reason. The command history provides undo and redo
across all facets, and the events drive the incremental recomputation of derived data. Immediate
mode in egui does not provide undo; the model does.

The Collection and the Catalogue are aggregates of their own with the same command model
(`collection`, `catalogue`): edits in the Manage workspace, imports, the Catalogue editor, the
Turnout designer and extensions with `collection.edit` or `catalogue.add` (08 §7) are commands
with undo and redo, and the run hours that `session-log` derives arrive as commands too. All three
aggregates are owned by the model thread (§5.1); no other thread changes them.

The user confirms each Depot match and any partial mapping after reviewing omitted fields.
For example, a Vehicle can take at most one mobile decoder (§4.4). Further modules remain
in Depot. Exchange only authorised fields that both sides understand. Preserve other values
and the provenance rules of §2. Keep operational addresses, CV snapshots and speed profiles
under Spurwerk's control. Incoming edits are validated, undoable commands that leave the
Collection unsaved. Unlinking stops exchange for that link and leaves both records intact.

### 4.6 Model extension

The domain leaves room for the facets and object kinds of extensions (R-EXT-14, 08 §4), so the
Project format and the aggregate need no rework when they come:

- **Facets.** The `project` aggregate keeps, per extension package ID, a store of schema-checked
  data keyed by stable object ID. The domain stores it, validates it against the declared schema
  and size limits, and never interprets it. It is the part `ext/<package-id>.json.zst` (§6). A
  facet is removed with its object in the same command, so undo restores both, and is copied with it.
  One command removes all facets of one package.
- **Object kinds.** One built-in object kind, the extension object, carries the kind's ID, a
  transform, geometry from the app's primitives (points, lines, arcs, Béziers, polygons, endpoints,
  terminals) and its facets. It takes part in selection, snapping, layers, undo, printing and the
  3D view like built-in objects. Its endpoints join the topology graph (§4.1), and its terminals
  with their connections per state, declared as data, join the live electrical analysis (§4.2), so
  neither runs extension code.
- **Without its extension** an extension object stays in the Project, drawn from its stored
  geometry, and cannot be edited until the extension is back.

## 5. Runtime view

### 5.1 Planning

The Project, Collection and Catalogue aggregates are owned by the **model thread**. Every edit,
from the UI, an assistant, an extension, the Depot workflow, the integration API or
`session-log`, arrives as a command on its channel. After each applied command the model
thread publishes an immutable snapshot for the UI, the workers, autosave, the runtime and
`server`. The UI thread owns only the view state. Several Projects can be open at once, each with its
own undo history and unsaved changes; commands of the UI go to the one that is shown (R-TRK-20).
Derived data (topology, electrical analysis, findings, tessellation) is recomputed from snapshots
on a bounded worker pool and returned by channel, followed by a repaint request. A recomputation
that is overtaken by a newer edit is cancelled. In the server variant the same model thread runs
without a window.

### 5.2 Operation

```mermaid
flowchart LR
    MT["model thread"] -- "snapshots" --> RT["runtime<br/>interlocking · automation"]
    UI["UI (egui)"] -- "commands" --> RT
    RT -- "state snapshots" --> UI
    RT -- "hal commands" --> BE["backends<br/>(Z21, JMRI, Spurwerk Link, virtual layout)"]
    BE -- "hal events" --> RT
    BE -- "frames" --> WIRE["connections to<br/>command stations"]
    BE -- "reported stops,<br/>connection loss,<br/>own channels" --> ESTOP
    SRV["server listeners, after 1.0<br/>(WiThrottle, Z21 app, web)"] -- "commands" --> RT
    SRV -- "stop messages,<br/>own channels" --> ESTOP["emergency-stop latch<br/>(own thread)"]
    IN["UI control, keyboard,<br/>quit and disconnect,<br/>stop devices, watchdogs,<br/>extensions, companions"] -- "own channels" --> ESTOP
    ESTOP -- "one slot per lane" --> LANE["priority lane per backend<br/>(lane thread of its own)"]
    LANE -- "stop, ahead of<br/>every queued frame" --> WIRE
    ESTOP -. "latch state" .-> RT
    ESTOP -. "latch state" .-> UI
    ESTOP -. "latch state" .-> SRV
```

- The runtime runs on its own thread; the protocol work of the backends and of `server` runs on
  the shared I/O runtime, and each backend's priority lane on a thread of its own outside it
  (§5.4). The UI only renders snapshots and sends commands. A slow frame never delays a stop.
- **Emergency stop** (hard requirement, ADR-0011): every input has its own channel into the
  emergency-stop latch, which runs on a thread of its own, past the UI, the runtime, the
  automation, the extension host and `server`. The inputs are the on-screen control and the
  keyboard shortcut on the UI thread, the stop devices (`input-stop-devices`), the stops the
  hardware holds and reports, the watchdogs, the end of supervision (R-SAFE-13), the stop requests
  of extensions, and after 1.0 the stop messages of `server`'s clients and the stop requests of
  companion programs (O-48, O-33). Each `server` listener recognises a stop message
  on its own thread before any parsing queue or rate limit and puts it on its own channel to the
  latch; stop messages are exempt from rate limits. Each backend's stop-report reader recognises a
  stop that its hardware holds and Spurwerk did not send before any queue of the shared I/O
  runtime and puts it on its own channel to the latch; a short circuit the hardware clears by its
  own retries is only reported (ADR-0032). Losing an enabled stop device triggers the stop (O-69).
  A stop request of an extension or a companion program has a channel of its own and can only
  trigger, never release.
- **Priority lanes:** the latch hands the stop to every backend's priority lane through a slot of
  its own per lane, without blocking, and never waits on one lane before the next. Each lane is a
  thread of its own, not a task on the shared I/O runtime, that writes through the connection's
  priority write path of `transport`: the backend's queue writer marks every frame while it writes
  it and never waits while it holds the mark, and the lane takes the connection from it at the
  next frame boundary, ahead of every queued frame, through atomic flags without a lock. It
  repeats the stop until feedback confirms it or the connection counts as lost and reports to the
  latch, which shows the outcome per backend. The latch and lane threads run above normal
  priority, and the latch waits for its deadlines on a high-resolution timer (ADR-0011 rule 3).
- **Frames below the app:** a stop cannot overtake frames that are already in the operating
  system's buffers or at the peer, so every backend keeps at most as many frames there as its peer
  processes in 20 ms: a window from the peer's acknowledgements, or on a serial line the time the
  line takes to send them (ADR-0011 rule 4, O-45).
- **After a stop** each backend drops its queued drive and track-power frames and refuses new
  ones until the latch is released. A backend that connects while the latch is triggered sends
  the stop before any other frame. The latch publishes its state on a latest-value channel to the
  runtime, `server`, the extension host and the UI; automation and extensions in operation stop on
  it.
- **Reachability:** the handheld throttles, stop devices, stops the hardware reports and watchdogs
  keep the stop reachable when the UI thread hangs; a UI heartbeat missed for 3 s or a runtime
  heartbeat missed for 1 s triggers it, and where Spurwerk sets a command station's connection
  watchdog, the latch thread drives its heartbeat, so the command station stops the layout when the
  latch thread hangs (R-SAFE-8 to R-SAFE-11, O-38, O-45). On the desktop, while track power is on
  and no stop input outside the UI thread (a handheld throttle, a stop device, or a device or
  command station that counts under ADR-0032 rule 6) is enabled, the UI shows a persistent notice;
  the UI watchdog still stops the layout if the UI thread hangs.
- **Configuration during a session:** the runtime takes the control configuration from a model
  snapshot when an operating session starts. An edit during a session reaches it as a new snapshot,
  which it adopts only where no route is locked and no train is affected; the rest waits and is
  shown as pending.
- **End of supervision** (R-SAFE-3, R-SAFE-13, ADR-0011 rule 11): while track power is on or
  unknown at a backend other than the virtual layout, quitting, disconnecting that backend and a
  lost connection to it trigger the emergency stop for the whole layout. Quitting and
  disconnecting ask once first; quitting triggers it before the running calls end (07 §2.3), and
  the latch and the lanes end last. A connection counts as lost when its peer has not answered
  for 3 s (O-45); the backend's stop-report reader recognises the loss and puts it on its own
  channel to the latch, and the lost backend receives the stop when its link returns, also after
  a release in between. Nothing resumes driving on its own.
- **Confirmation by feedback:** automation treats a command as done only when feedback confirms
  it, or after a timeout as a fault (R-SAFE-4).
- **Timing from feedback:** a `hal` event carries the time from `Clock` at which its backend
  received it, and automation times brake and stop commands from that time, not from the moment
  the runtime handles the event, so a reaction within R-NF-20 still stops within R-NF-19 (O-52).
- **Headless:** the same model thread, runtime and latch run without a window as the server
  variant (for example on a Raspberry Pi next to the layout) with `server` and its protocols as
  the interface (R-NF-9, R-NF-12, §8, after 1.0). The headless build before 1.0 has no backend
  and serves only the Depot workflow ([07](07-modularity-and-extensibility.md) §2.4).
- **Several operating positions** (R-CTL-25 to R-CTL-27, R-SAFE-12): in the server variant every
  paired page of the web interface is an operating position. The runtime is the one authority
  between them: it takes the commands of every position, handheld throttle and the automation one
  after another, keeps who holds the dispatcher role, each operator area, train and route as part
  of its state, refuses a command that breaks a hold with its reason, and publishes the holds in
  its state snapshots, so every position shows the same. The latch records which input triggered a
  stop and accepts a release only from that position, or from any position after a confirmation
  where R-SAFE-12 allows it; this narrows the release and never touches a trigger.

### 5.3 Simulation

Simulation reuses the production code paths: the operation runtime, the interlocking and the
automation cannot tell the virtual layout from real hardware, because both sit behind `hal`. What
runs in simulation is exactly what will later run on the layout.

| Level | What is simulated | Crates | Used for |
|---|---|---|---|
| S1 Electrical | Power flow with vehicles on the track: wheelsets bridging insulated joints, frogs under a train, boosters tripping, reversing sections switching | `electrical`, `virtual-layout` | Checking a wiring design before it is built (R-SIM-2) |
| S2 Vehicle | Train movement from speed profiles, train mass and grade; decoder behaviour from its CVs (speed table, momentum, start voltage), so a virtual run brakes like the real model | `vehicle-dynamics`, `rolling-stock` | Stopping-point accuracy, block lengths, test runs (R-SIM-3, R-SIM-4) |
| S3 Visual | Trains running on the 2D plan and in 3D, cab view, camera follow | `ui-canvas`, `ui-view3d` | Seeing the layout in motion, clearance in motion (R-SIM-5) |
| S4 Operation | Full operating sessions: routes, signals, automation, timetables and car forwarding on the virtual layout, with fast clock and fast-forward | `runtime`, `interlocking`, `automation`, `operations` | Testing control configurations and timetables, capacity and conflict analysis, training of operators (R-SIM-6, R-SIM-7) |
| S5 Mixed | Real hardware for part of the layout and simulation for the rest (missing feedback, unbuilt sections, a hidden staging yard) | `runtime`, `virtual-layout`, backends | Commissioning in stages, testing on a half-built layout (R-SIM-8) |
| S6 Replay | Recorded event logs of real or simulated sessions replayed against the same configuration | `runtime`, `testkit` | Fault analysis, regression tests (R-SIM-9) |

- The virtual layout runs a fixed time step on its own thread with time from `Clock`. It is
  deterministic for a given seed, so tests run it in fast-forward and compare results exactly.
- Simulation models, built in or from extensions (07 §3.1), run within a deadline per step. On a
  missed deadline a fallback model stops the affected train and the case is reported. The Virtual
  layout's stop lane does not depend on its time step, and the fault-injection suite includes a
  hanging model (R-SAFE-11).
- Fault injection (a stuck turnout, a lost feedback message, a dirty track section, a decoder that
  ignores a command) is part of the virtual layout, so the safety behaviour of R-SAFE-* is tested
  in simulation before it meets hardware (R-SIM-10).
- Simulated hardware advertises capabilities like a real backend (for example a simulated Spurwerk
  Link command station with RailCom detectors), so a configuration can be tried against the
  hardware the user intends to build.

### 5.4 Threads and channels

`app` creates every thread, pool and runtime (§3.1). The channels between them are message
channels; no state is shared behind a lock between UI, model thread, runtime and backends.

A library crate may start threads of its own only where this section names it, decided by
@greluc on 2026-12-21: the crate's handle is created by `app` through a constructor and dropped or
shut down by it, its threads never run the emergency-stop path or share a thread, lock or queue with
it (ADR-0011), and they talk to our code only through the crate's channels or callbacks. Named:
`nusb` 0.2.9 (a global event-loop thread started when the first device is opened, and a thread
pool of its Windows backend) and `mdns-sd` 0.23.1
(one daemon thread, started only while the connection dialog is open or the advertisement of D6 is
switched on, bound to the interfaces chosen there). Every other dependency is checked for threads of
its own when it is pinned.

Each active extension runs in a process of its own (ADR-0057, 08 §6). The threads of that process,
among them the one that ends calls whose time is up, are outside this table; it shares no memory
with the app and reaches it only through the reader and worker threads named here, over the two
connections of ADR-0058 rule 5.

| Thread or pool | Runs | Receives | Sends |
|---|---|---|---|
| UI thread (eframe) | `ui` crates; reads the emergency-stop shortcut first in every frame | Snapshots of the model thread, the runtime and the latch (latest value); worker results | Commands to the model thread and the runtime; stop triggers (control, shortcut, a confirmed quit or disconnect, the operating system's logoff or shutdown) on its own channel; heartbeat |
| Model thread | The `project`, `collection` and `catalogue` aggregates (§5.1) | Commands from the UI, Depot workflow, console endpoint, workers, `extension-host`, `server` and `session-log` | Immutable snapshots (latest value) and change events |
| Project file thread | Reading and writing Project files through `format-project` and the file service, their earlier versions through `store-autosave`, exports through the exporters, imports through the importers, files that are to belong to notes, the Catalogue's data sets through `store-catalogue`, the prices of the user through `store-prices` and the Collection with its earlier versions through `store-collection` and `store-autosave`, one job after another, and the images of a preview once no other job waits; the model thread says when a version is due. When a fault ends this thread, the model thread learns it at once and tells the user instead of waiting | Jobs of the model thread, with an immutable snapshot to write | What was read or written, which versions there are and an immutable snapshot of the Catalogue, to the model thread |
| Thread of the plan checks, part of the worker pool below | `plan-check` with its built-in rules on the newest snapshot; it skips snapshots that a newer one has overtaken, ends its work with the program, and reports at most 10,000 findings of a rule and that there are more; the check for overlaps has a bound for its work and reports when it ended there | Snapshots of the model thread | The findings, to the model thread, which drops them if the Project has changed since |
| Worker pool, bounded | Derived data, imports, exports, the planning calls of extensions with a share each (08 §6) | Jobs, cancelled when overtaken | Results by channel |
| Dialog thread | The dialogs for files, one after another; it may outlive the window, as a dialog may | Questions from the UI, once the window exists | The chosen file, by channel |
| Settings writer | Writing the settings file through `store-settings` | Changed settings from the UI; it writes the newest one waiting | Saved or not, by channel |
| Browser thread, one per page, ended by the platform's answer | `Opener` of `ports-platform`: handing a page of the guide or of the web to the browser, which some platforms answer only once the browser ends | The page | Taken or not, by channel |
| File place thread, one per path the user enters, ended by the disk's answer | `FileService::find`: whether a path names a file, a folder or nothing, for the dialog of design system 13 §14; a network folder may take its time | The path | What is there, by channel |
| Pack thread, one per request of the dialog of design system 13 §19 and one at the start | `user-packs` with `theme` and `l10n`: reads, checks, installs and removes themes and languages, writes templates, looks for fonts | The request and what the packs held when they could last be used | The packs, the findings and the fonts, by channel |
| Backup thread, one per request of the dialogs of design system 13 §23 | `backup` with the folders of `data-root`: looks for Projects, saves, checks and restores backups | The request and the backup that is open; a sign to cancel | The answer, by channel; how far the work is, as a number that the UI reads |
| Removal thread, one per request of the dialogs of design system 13 §24 | `data-root`: finds the folders with data of Spurwerk and deletes the chosen ones, each under its lock | The request | The answer, by channel |
| Linux settings portal helper threads (O-83) | One `zbus` executor for the settings connection. The `async-io` driver and `blocking` worker pool are shared with AccessKit. | Local session bus I/O and blocking jobs | Settings and change notifications to the platform look thread. No operation or emergency-stop work. |
| Platform look thread | `LookSource` of `ports-platform`: the platform's settings for light or dark, contrast, motion, text scale and text cursor (§7.8); the program does not wait for it when it ends | Asks of the UI to read again, on focus gain; signals of the platform | Each change by channel, and a wake-up to the UI |
| Runtime thread | `runtime`, `interlocking`, `automation`, `rules` | `hal` events, commands (rate-limited per extension and client), latch state, model snapshots | `hal` commands, state snapshots (latest value), event log, heartbeat |
| I/O runtime (async) | The protocol work of the backends, `transport`, the `server` protocols, the index client of `packages` | Frames, client messages, `hal` commands | `hal` events, client replies |
| Depot background task, when enabled | Bounded, cancellable HTTPS requests outside the UI and operation runtime: at start, every 5 minutes, before each send and on the user's command (ADR-0029 rule 11) | Authorised queries and approved changes from saved state | Validated results and conflicts for the desktop or headless workflow |
| Console endpoint, headless build only, while `serve` runs | The local socket or named pipe of `spurwerk-headless console`: the same operating-system user only, one client at a time, a bounded and versioned internal protocol (ADR-0029 rule 13) | Console requests | Commands to the model thread; snapshots and Depot results to the console |
| Priority lane thread, one per backend, above normal priority | The stop write on the connection's priority write path, taking the connection from the queue writer at the next frame boundary | Its stop slot from the latch | The stop frame; the outcome to the latch |
| Stop-report reader, one per backend | Reading the connection and recognising a stop the hardware holds (ADR-0032) and the loss of the connection after 3 s without an answer (R-SAFE-13) | Frames from the connection; for Spurwerk Link its stop lane | Stop triggers to the latch; everything else to the protocol on the I/O runtime |
| Latch thread, above normal priority | `emergency-stop` | One channel per input; heartbeats; lane outcomes; its deadlines from a high-resolution timer | The stop into each lane's slot; the latch state (latest value); the heartbeat for command-station connection watchdogs |
| Latch timer thread, where the platform's timed wait ends only at a tick of the system timer | Waking the latch at its next deadline with a high-resolution sleep | The latch's next deadline | A wake-up to the latch |
| Listener thread, one per `server` protocol | Accepting clients, recognising stop messages | Client bytes | Stop messages to the latch; everything else to the protocol on the I/O runtime |
| Stop-device thread | `input-stop-devices` | Device events | Triggers to the latch |
| Virtual-layout thread | `virtual-layout`: the fixed step and its simulation models with their deadline | `hal` commands | `hal` events; its lane is separate |
| Extension operation worker, one per extension | Operation calls of that extension, handed to its process (08 §9.1) | Runtime events (the latest state when it falls behind); the answers of the process | Calls to the process; commands to the runtime (rate-limited) |
| Extension stop reader, one per process of an extension in operation | Reading the stop requests of that process on their own channel, and nothing else (ADR-0057 rule 4) | Stop requests | Stop triggers to the latch |
| Log thread | Writes the log of `app` (R-NF-22) | Events over a bounded channel; one that finds no room is dropped and counted, and the count is logged | Lines in the log files |
| Background tasks | Automatic backups, recording writes | Snapshots, events | Files through the file service |

- A channel into a consumer that can hang holds the latest value or is bounded with a stated drop
  rule; a producer on the UI thread, the runtime thread or the safety path never waits on a full
  channel: the send is refused and reported.
- Nothing on the emergency-stop path (inputs, latch, lane writers) shares a thread, lock, queue or
  rate limit with other work (R-SAFE-9); this table is the evidence the fault-injection suite
  checks (R-SAFE-11).

## 6. Persistence and formats

- **Project file** (ADR-0005): a ZIP container with the extension `.spwk` and stored entries only.
  - Its first entry is an uncompressed `manifest.json`. It holds the format ID, the container's
    schema version and the writing app version, one entry per part (name, schema version, and owner:
    core, or package ID and version) and one per attachment (name, media type, size).
  - Each facet and the embedded Catalogue snapshot is a part: JSON in one Zstandard frame
    (`<part>.json.zst`, written with `libzstd`, O-24). The parts of extensions lie under
    `ext/<package-id>.json.zst`.
  - Attachments (background images, documents) are named by the SHA-256 of their content. An image
    loses its embedded metadata except orientation and colour profile; another file stays byte for
    byte, and the app says so.
  - Embedded Catalogue entries keep their origin and licence; an entry of third-party data appears
    only as a reference (§2).
  - The archive and its frames follow the profiles of ADR-0005 rules 5 and 6: UTF-8 names, no
    encryption, ZIP64 only where needed, every entry dated 1980-01-01 00:00; one frame per part with
    its size and checksum, no dictionary, a window of at most 8 MB.
  - The reader refuses a file that breaks them or holds an entry the manifest does not name. It
    opens a Project with a damaged core part read-only and offers to save a copy without that part. A
    damaged part of an extension is kept with the CRC-32 that its entry names, so a save does not hide
    the damage.
  - A JSON Schema per part is generated from the code, compared in CI with the schema of the
    specification in `docs/spec/`, and published (ADR-0016 rules 2 to 4).
  - Before 1.0.0 a pre-release opens only Project files whose manifest names its own app version
    (O-70).
  - Its media type is `application/vnd.spurwerk.project+zip`, registered with IANA. The format ID
    is the manifest's first member, so that Linux can tell a Project from other ZIP files by its
    content. Its identifiers on each platform are in ADR-0038 (O-91).
  - The specification is in [`docs/spec/project/`](../spec/project/1/README.md). It fixes the first
    member as `format` with the value `org.spurwerk.project`, and the limits: 256 MiB per file,
    1,024 entries, 64 MiB per part and 128 MiB for all parts, decompressed. They lie below what ZIP64
    is needed for. The compression level is 3: measured on 2026-12-24 with 5,000 free arcs
    (2.5 MB of JSON), level 3 took 8 ms for 508 kB and level 15 took 224 ms for 474 kB.
- **Atomic save:** `format-project` and the stores read and write byte streams only. Saving is a
  service of the platform port's file service, which writes a temporary file and renames it; in
  the Flatpak it writes both in the folder of the file the file-chooser portal granted, which the
  M0a spike verified (O-49).
- **Other persisted parts:** every scope of §2 in the data root has its store crate (§3.5), a schema
  version, forward-only migrations with tests from every released version, limits when it is read,
  and atomic writes through the file service; so has the layout of the data root (§8.1). Before
  1.0.0 every pre-release keeps the data root in a folder of its own named by its version and
  migrates nothing from another pre-release (O-70).
- **Collection** (ADR-0023): one container built like the Project file, with one JSON part per
  item type in one Zstandard frame each, and the photos and documents as files beside it, named by
  the SHA-256 of their content. A photo loses its embedded metadata except orientation and colour
  profile; a document stays byte for byte; formats and sizes are those of ADR-0041. The user saves
  it with a command of its own or with a Project; changes from
  operation and extensions count as edits. The schema of every part is published like the
  Project's, in [`docs/spec/collection/`](../spec/collection/1/README.md). Project and Collection
  share their container through `format-container`.
- **Catalogue** (ADR-0054): data sets of uncompressed JSON, one file per company for our own data, one
  for the user's entries and one per imported source. Every article has a UUID and lists its numbers
  with their brands; every value carries its source, the date checked and its status, or is `unknown`
  or `inapplicable`. A data set of our own data carries the date of its last yearly check (ADR-0055
  rule 13). The user's entries are saved like the Collection. The specification lies in
  `docs/spec/catalogue/` before M1a releases the format.
- **Depot synchronisation** (ADR-0029, decided under O-87): save links, base revisions and approved
  pending changes with the Collection. At an explicit save the user approves the list of what will
  be sent, and a successful save makes those changes eligible to send without a further step.
  Autosave never does. Recheck permissions before sending. Retry with the
  same operation ID and base revision so that a lost reply cannot duplicate an item or movement.
  Show pending, committed and conflicting changes separately. Resolve competing edits against
  the saved base with the user. Advance the change cursor only after saving the corresponding
  changes or recording an unresolved conflict durably. After a restore, require fresh pairing
  and reconcile the saved state with Depot before sending again. Keep credentials in
  `store-secrets`, outside the Collection, exports and backups. Disconnecting removes them and
  offers to remove sensitive imports locally.
- **Package** (ADR-0024): a ZIP file with the extension `.spwkpkg`, its entries stored or compressed
  with Deflate, holding a `manifest.json` in the I-JSON profile and the content of its kinds, read
  with the limits of the Project file. An index is one JSON file with a minisign signature beside
  it; it pins every package by SHA-256 and size and carries a version that only grows. The schemas
  of both are published like the Project's. A package's media type is
  `application/vnd.spurwerk.package+zip`, registered with IANA, and only its extension tells it
  apart on Linux (ADR-0038).
- **Autosave** (R-NF-7): on by default; while it is on, a background task writes a snapshot of every
  open Project and of the Collection with unsaved changes at the configured interval (10 minutes by
  default), in the format of what it saves, into the autosave folder of the data root (§8.1,
  `store-autosave`), never into the user's file or over the saved Collection; the snapshot is an
  immutable snapshot of the model thread (§5.1), so it neither blocks the UI nor sees a half-applied
  command. Each Project and the Collection have a ring of earlier versions whose size the user sets
  (5 versions by default, O-43); saving also puts the replaced state into the ring. After a crash
  the app offers the newest snapshot; any version in the ring opens as a new, unsaved Project, and a
  version of the Collection replaces its state as unsaved changes. With autosave off nothing is
  written, and the settings say what that means for a crash.
- **Backups** (R-NF-17, R-NF-18): a backup is a ZIP archive with a manifest (schema version, app
  version, contents, a checksum per entry) and the chosen parts of the data root and Projects. It
  is written as a temporary file and renamed. Restoring reads it as untrusted input (§6 limits),
  checks every checksum before anything changes, and puts the chosen parts beside the present ones in
  the data root. The next start exchanges the folders before any store opens them, and migrations then
  run as after an update. The replaced folders stay as the safety copy, and undoing the restore
  exchanges them again; one safety copy of a restore is kept. If a step of the exchange fails, the
  start puts the former folders back and says so. If they cannot go back either, for example because
  another program holds a file open, the program deletes nothing, does not start on data that is half
  exchanged and says which folder it is about; the next start tries again. Restored Projects go at once to a folder the user
  chooses; a Project that is there already is kept, or renamed if the user wants both, and never
  overwritten. (Corrected 2026-12-25: the text said that the current state is saved as a backup. The
  folders themselves are kept, which needs no second copy on the disk and cannot stop half-way in a
  file.) The format is specified in [`docs/spec/backup/1`](../spec/backup/1/README.md).
  Secrets such as pairing tokens are left out; the configured hardware hosts and the paths of the
  Projects it holds are kept, and the app says so before saving (R-SEC-3, ADR-0015 rule 7).
  Automatic backups run in the background on the schedule the user set and report every failure.
- **Extension data:** an extension's data is its own part `ext/<package-id>.json.zst` with its own
  manifest entry and schema version (§4.6); without the extension the part is kept unchanged. A
  Project never contains code (R-EXT-10, 08 §9.2).
- **Versioning:** the schema version of each part is an integer; every change adds a forward-only
  migration with tests from every earlier version. In `format-container` the version of a part is the
  number of its migrations plus one, so that none can rise alone, and a test fails unless every
  version since the first keeps its schema and an example in `docs/spec/project/` that opens. A part
  that cannot be converted is reported like a damaged one, and the file is not written over (R-NF-6);
  a newer file than the app supports is opened
  read-only with a clear message, never silently downgraded.
- **Limits:** archive size, entry count, compressed and decompressed size per part and in total,
  Zstandard window size, JSON depth and string lengths are bounded for every untrusted input, and so
  are the coordinates and lengths of a model: 10 km from zero, one limit in `geometry` that every
  reader and every edit of a Project keeps. A list with a limit is counted while it is read, and an
  unknown member is refused before its value is read, so that memory grows with what a file may hold;
  decompression runs as a stream that stops at the bound; imports have their own limits
  (§6.2, R-SEC-2). A writer never writes a file its own reader would refuse: a save that would exceed a
  bound fails before anything is written (ADR-0005 rule 7).
  - A TOML file that the program reads (settings, files of the data root, manifests and token files
    of packs) holds at most 64 tables and arrays in one another. The parts of a dotted key count,
    and the depth is measured before the file is parsed. From a mistake in the TOML to the end of its
    line, or of the brackets around it, every dot and every bracket counts, because the parser goes on
    there and builds more than TOML defines; a refusal then names the line of the mistake.
  - A name that a file gives and the program shows in one line has a largest length and holds no
    control character, no break of a line and no mark that changes the direction of text
    (`Bidi_Control` in Unicode). A message that quotes a text of a file writes such characters as
    escapes and cuts it to a length that fits. What the program writes to the terminal goes there in
    one line with the same escapes, whoever wrote the message or chose the name in it.
  - An ID or a tag that names a folder works as a file name on every platform; Windows keeps names
    such as `con` for devices.
- **Interchange:** XTrackCAD parameter files and layouts (import), WinTrack and AnyRail plans (import),
  OMRIF (import and export), JMRI decoder definitions and roster (import), DXF (import of room outlines and turnout templates,
  export), CSV for lists and the Collection (RFC 4180 in the profile of ADR-0013 rule 11), glTF
  of the layout (export); later JMRI panel files, the JMRI roster and operations files, timetables
  and own glTF structures (§3.5).
- **JSON** in every written file follows RFC 8259 and ECMA-404 in the I-JSON profile (RFC 7493):
  UTF-8, unique member names, numbers within binary64, integers outside ±(2^53−1) as strings, and
  the solidus `/` unescaped, as ECMA-404 allows (ADR-0013, O-57).
- **Outside the register** (ADR-0013 rule 2): files only the app reads, such as the lock file of
  the data root (ADR-0015 rule 10) and caches, and the logs. A log is UTF-8 text with one event per
  line: the time in UTC as RFC 3339, the level, the component, then the message and its fields; a
  line break inside a message is written as the two characters `\n` (R-NF-22). An example is
  `2026-12-23T18:04:05.123Z WARNING app: started with a problem cause="the log cannot be written"`. The
  level is `INFO`, `WARNING` or `ERROR`; every field is `name="value"`; a quotation mark is written as
  `\"`, a backslash as `\\` and any other control character as `\u{…}`. Messages and field names are
  fixed in the code, and values are numbers, fixed words or errors whose text names no user, host or
  path. `spurwerk.log` in the subfolder `logs` takes at most 1 MiB; then it becomes `spurwerk.1.log`,
  and four closed files are kept.

### 6.1 Format register

Every format the app writes conforms fully to the edition named here. Each edition is read at its
source before the first writer of its format and before every release; a newer edition becomes an
open point, and once @greluc adopts it, this table and the writer follow it (R-IO-14, ADR-0013
rule 1). Editions were checked at the source on 2026-12-07, those of JSON, ZIP and Fluent on
2026-12-08 (O-57), those of ZIP and Zstandard again on 2026-12-20 (ADR-0005), and those of PDF,
JSON, JSON Schema, CSV and PNG again on 2026-12-20 (ADR-0013), and those that the Project file uses,
which are ZIP, Zstandard, JSON and JSON Schema, on 2026-12-24 without a change;
"verified when built" means the edition is read at the source before the writer is written.
The formats of our own that others read or write, such as the Project format, packages and
language and theme packs, have their specification and JSON Schemas in `docs/spec/` (ADR-0016).
For the [Depot interface](../spec/depot/0.1.0-draft.2/README.md) the main project
publishes the versioned specification,
schemas, examples and validators. Depot consumes the released contract independently, including
for pre-releases (ADR-0016 rules 2 to 5).
The SBOM that the release pipeline writes and the signature that the build of a package index
writes (ADR-0024) are listed as well.

| Format | Standard or specification | Edition | Validator | Written for |
|---|---|---|---|---|
| PDF | ISO 32000-2 (PDF 2.0); ISO 19005-4 (PDF/A-4, with PDF/A-4f on request); ISO 14289-2 (PDF/UA-2); Well-Tagged PDF (WTPDF) at its accessibility and reuse levels | ISO 32000-2:2020 with the PDF Association's Errata Collection 3 (2026-06-01), adopted by @greluc on 2026-12-20; its Amendment 1 approved for registration as FDIS (2025-11-07); ISO 19005-4:2020, its revision ISO/DIS 19005-4.2 approved for registration as FDIS (2026-12-15); ISO 14289-2:2024 with ISO/TS 32005:2023, confirmed 2026-12-14; WTPDF 1.0.0 (2024-02), a dot release announced; checked 2026-12-20 | veraPDF 1.30.4 (ADR-0034, O-39) | Every document of R-IO-12; the export check of ADR-0013 rule 9 comes first |
| JSON | RFC 8259 (STD 90) with ECMA-404, in the I-JSON profile (RFC 7493) | RFC 8259 (2017-12), whose erratum 5318 on the unescaped solidus is not followed (§6); RFC 7493 (2015-03); ECMA-404 3rd edition (2026-12), adopted by @greluc on 2026-12-20; checked 2026-12-20 | Schema validation in tests | Project parts (ADR-0005), Collection parts (ADR-0023), including Depot links and pending changes (ADR-0029), the Catalogue's data sets (ADR-0054), the prices of the user (§2), the package registry (§2), package manifests and indexes (ADR-0024), session recordings (R-SIM-9), backup manifests (R-NF-17), interchange, list exports |
| [OpenAPI](https://spec.openapis.org/oas/v3.2.1.html) | OpenAPI Initiative | 3.2.1, checked 2026-12-17 | [Schema and fixture checks](../spec/depot/0.1.0-draft.2/checks.md) | The [Depot contract](../spec/depot/0.1.0-draft.2/openapi.json), a pre-release draft (ADR-0029) |
| JSON Schema | JSON Schema specification (json-schema.org) | 2020-12, the current version, checked 2026-12-20; a stable release is planned | Meta-schema validation | Published schemas (R-DOC-3) |
| CycloneDX | ECMA-424 (CycloneDX) | 1.7, patch 1.7.2 (2026-09-17), which ECMA-424 2nd edition (2025-12) matches; checked 2026-12-09 | JSON Schema validation against the published `bom-1.7.schema.json` | The SBOM of every release (R-SEC-6, O-46), written by the release pipeline |
| ZIP | PKWARE APPNOTE.TXT | 6.3.11 (revised 2026-11-06), the current edition, marked "PRELIMINARY" by PKWARE and adopted by @greluc on 2026-12-20; the Project file and the Collection use the profile of ADR-0005 rule 5 | – | Project file (ADR-0005), the Collection (ADR-0023), packages (`.spwkpkg`, ADR-0024), theme and language packs, backups (R-NF-17) |
| minisign signature | minisign's signature format, published by its author; with ADR-0045, Minisign 2's SLH-DSA-SHA2-128s format (Minisign 2.0.0, 2026-12-05; no specification beyond its release notes and source found on 2026-12-21) | Verified when built (M8b) | `minisign-verify` in tests | The signature of a package index, written by the build of the index (ADR-0024, ADR-0045) |
| Zstandard | RFC 8878, updated by RFC 9659 | RFC 8878 with RFC 9659 (2024-09), checked again on 2026-12-20; the frames follow the profile of ADR-0005 rule 6 | – | Project parts (ADR-0005), Collection parts (ADR-0023) |
| CSV | RFC 4180 (Informational), updated by RFC 7111 | RFC 4180 (2005-10), checked 2026-12-20, with UTF-8 as its character set (§3) in the profile of ADR-0013 rule 11 | – | Lists, the Collection (R-IO-7), data embedded in PDF/A-4f |
| SVG | W3C SVG | SVG 2 is a Candidate Recommendation (snapshot of 2026-10-06); until it is a Recommendation, only features of SVG 1.1, the W3C Recommendation | – | Plans, control panel fronts (R-IO-5, R-BLD-12), with title, language and alternative texts (ADR-0013 rule 12) |
| PNG | W3C PNG | Third Edition, Recommendation of 2025-06-24, checked 2026-12-20 | – | Plan images (R-IO-5) with `iTXt` title and description (ADR-0013 rule 12), image sequences (R-SCN-6), images of the user in a Project and photos after the removal of their metadata (ADR-0005 rule 3, ADR-0041), camera snapshots with no metadata but colour information (ADR-0048) |
| JPEG | ITU-T T.81 (the text of ISO/IEC 10918-1) with the JFIF file format, ITU-T T.871, and the Exif file format, CIPA DC-008 | T.81 (09/92) with Corrigendum 1 (01/04) and T.871 (05/11) with Erratum 1 (03/13), both in force at ITU; Exif 3.1, CIPA DC-008-Translation-2026; checked 2026-12-24. The pages of ISO refused the reading, so its editions are unverified | – | Images of the user in a Project (R-TRK-12, R-SEC-3) and photos of the Collection after the removal of their metadata, keeping orientation and colour profile (ADR-0005 rule 3, ADR-0041) |
| WebP | RFC 9649 | Verified when built (M6) | – | Photos after the removal of their metadata (ADR-0041) |
| HEIF | ISO/IEC 23008-12 (HEIF) holding HEVC images | Verified when built (M6) | – | HEIC photos after the removal of their metadata, without decoding or encoding the image again, in every build (ADR-0041, ADR-0051) |
| MP4 | ISO/IEC 14496-12 (ISO base media file format), 14496-14 (MP4 file format) and 14496-15 (NAL-unit video) | Verified when built (M5) | In the [camera decoding spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/200): MP4Box (GPAC 26.07) and FFprobe; the validator of CI is chosen when built (M5) | Camera recordings as fragmented MP4, the camera's H.264, H.265 or MJPEG stream copied unchanged (R-HW-28, ADR-0047) |
| DXF | Autodesk DXF Reference (in the AutoCAD help) | Verified when built (M8) | – | Plan, roadbed, benchwork, panel fronts (R-IO-6, R-BLD-4) |
| glTF | Khronos glTF 2.0; ISO/IEC 12113 | The current Khronos specification; ISO/IEC 12113:2022 is the approved subset | Verified when built | 3D export of the layout (R-SCN-8) and vehicle models (R-SCN-4) |
| 3MF | 3MF Core Specification; ISO/IEC 25422 | Core 1.4.0 (2025-02); ISO/IEC 25422:2025 builds on Core 1.3.0 | Verified when built | 3D printing (R-BLD-11) |
| STL | No specification by a standards body found | Verified when built; an ADR if none exists (rule 2 of ADR-0013) | – | 3D printing (R-BLD-11) |
| TOML | TOML specification (toml.io) | 1.1.0 (2025-12) | – | Settings (§2), theme and language templates, theme profiles, manifests (ADR-0006, ADR-0010) |
| Fluent | Project Fluent syntax | Fluent Syntax 1.0 (2019-04-17), the current edition | The pack check (R-L10N-7) | Translation template (ADR-0006) |
| OMRIF | DRail Software, omrif.com, with its JSON Schema | 1.0 (pages of 2026-12-02 and 2026-12-03), checked 2026-12-25 | The published schema in the tests | Track plans (R-IO-3) |
| JMRI and Rocrail panel files, FPLedit | Their owners' published specifications | Verified when built | Verified when built | R-IO-9, R-IO-10 |

Corrected 2026-12-08: the glTF row named R-BLD-11 (3D printing, written as STL and 3MF) as its
use; glTF serves the layout export of R-SCN-8 and the vehicle models of R-SCN-4.

Corrected 2026-12-20: the ZIP row named APPNOTE 6.3.10 (2022-11-01) as the current edition. PKWARE
serves 6.3.11 at the same address, marked "PRELIMINARY – replaces version 6.3.10". None of its
changes touches what Spurwerk writes (ADR-0005), and @greluc adopted it.

Corrected 2026-12-20: the PDF row named the errata collection 2 of 2024 and the JSON row ECMA-404's
2nd edition. The PDF Association's Errata Collection 3 replaces collection 2 completely, and
ECMA-404's 3rd edition of December 2026 changes the 2nd editorially only, according to its
editors' repository; @greluc adopted both (ADR-0013).

### 6.2 Limits of the importers

An importer reads a file that anyone could have written (R-SEC-2). A file over a limit of the whole
file is refused; what is over a limit of one entry is left out, and the preview tells it (R-IO-17).
Each limit lies well above what real files hold and is a named constant of the importer's crate with
a test for the last value within it and the first beyond it.

A Project stores texts of up to 10,000 characters (`LONGEST_TEXT` of `shared-kernel`). An article with
a longer name or number is left out and told; the longer title of its file is shortened. For every
importer of layouts `layout-import` cuts a longer name of a layer or a position and a longer text,
leaves out what the file calls an article if that is longer, because the beginning of a number would
name another article, and leaves out a drawing of which nothing can be seen. The preview tells each, so
a layout that an importer accepts makes a Project that can be saved unless it is too large for its file.
It makes no Project of a layout whose drawings have more than 500,000 figures and curves together
(`MOST_DRAWN` of `ports-interchange`), or whose pieces without ways have more than 10,000,000 pairs of
ends, which are compared to find the ways; 77 turntables with 360 ends each have as many.

What an importer takes over or tells of a file is shown as it is written: names and texts lose their
control characters and the marks that change the direction of the text around them (`plain_line` and
`plain_text` of `shared-kernel`). A version and a kind of entry that are not known are shown with an
escape for each of these characters (`quoted`): up to 20 characters of an XTrackCAD or an OMRIF file, and
up to 64 bytes of the name of a class of AnyRail. The name of an entry that is left out is told up to 200
characters.

| Files | Of the whole file | Of one entry |
|---|---|---|
| XTrackCAD parameter files | 4 MiB, 20,000 track entries | 5,000 lines, 360 ends, 10,000 curves named by its paths, numbers up to 1,000,000, an easement up to 100,000 inches from its beginning |
| XTrackCAD layouts | 64 MiB also unpacked, 1,000 files in an archive, 500,000 objects, 1,000 layers, 2,000,000 curves named by the paths of all pieces, 500,000 figures and curves of its drawings | 100,000 lines, and the ends, paths, numbers and easements of a parameter file |
| AnyRail plans | 32 MiB, 1,000,000 objects, 150 levels of objects in each other, 1,000 layers, 5,000,000 comparisons for the ways of all parts, 10,000 bends for which a simpler curve is looked for, 1,000,000 corners and figures that parts, lines and areas name, 500,000 figures and curves drawn for them, 32 MiB of names of products | 100 characters of the name of a scale, 1,000 lines, 1,000 steps, 360 ends, 10,000 curves named by its steps, points up to 10 km from the corner of the plan |
| WinTrack plans | 4 MiB, 25,503 objects, 99 layers, 1,000,000 points and bytes of text of the drawings in all their places, 16 characters of its version | 200 ends |
| OMRIF | 32 MiB, 500,000 connections, endpoints, parts and sections each, 2,000,000 curves of the ways of all parts in all positions | 360 ends, 360 routes, 360 switch points, 10,000 curves of a route and of its ways in all positions, 64 positions from choices at several ends |
| Rocrail plans | 64 MiB, 1,000,000 elements, 64 levels of elements in each other, 20 told kinds of unknown elements | 10 bytes of a reference to a character, 100 bytes of the name of an unknown element |
| CSV lists | 16 MiB, 200,000 records, 4,000,000 fields, 1,000 records that cannot be read | 200 fields, 64 KiB |

The reader of OMRIF keeps of a list that is too long only as much as tells so, and it reads places and
curves without a copy of what the file says, so a hostile file takes no more than a few times its size.
The curves of a part that has too many count for the whole file too. JSON needs no limit of levels there:
what the format does not know is passed without recursion, however deeply it nests.

A gauge lies between 1 mm and 2 m (`is_gauge` of `catalogue`). An AnyRail part whose ways are still to be
looked for once the comparisons are spent keeps its ends, and the preview tells it. The place on a line
nearest to another counts as 20 comparisons, since it takes as long. Bends beyond their limit keep their
shape as Béziers, even where a straight or an arc would do.

The **prices of the user** are up to 200,000 with up to 16 MiB of brands and article numbers of up to
200 characters each. Their JSON file may have up to 64 MiB, more than the largest list needs, so
whatever was read can be saved again.

The **Collection** holds up to 10,000 vehicles. A reader stops at the first one beyond them
(`bounded_list` of `format-container`), before it reads the rest of the list into memory. The importers of
Rocrail plans and XTrackCAD layouts take over as many (`MOST_VEHICLES` of `ports-interchange`) and tell how
many more the file holds.

**Images** that the user attaches, or that a Project from elsewhere holds, have up to 50 MiB and
100,000,000 pixels; `attachment` refuses others without decoding them. `image-decoder` reads a PNG row
by row, so a small image for the screen takes no memory for the whole one. It refuses a JPEG with more
than 512 pixels for each byte of its file, because every block of 64 pixels takes a bit at least, and
one with more than 50,000,000 pixels whose coefficients have to be kept until its last scan, as those of
a progressive JPEG are. Such an image stays attached and goes into a PDF as it is, unless it holds
inks, but has no preview.

## 7. User interface

### 7.1 Workbench

One window with a docking layout and five workspaces: **Plan**, **Simulate**, **Build**,
**Manage** and **Operate**. They share the Project and the selection, so selecting a turnout in
the plan shows its article, wiring, address and state wherever they appear. Simulate and Operate
share the control panel and throttles; only the active backend differs.

- **Docking** (ADR-0033): `egui_tiles` lays out the panels of every window. A floating panel
  window is the app's own, a native eframe viewport with its own tree and the safety controls; a
  panel floats through "Float" or where its header is released outside its window, and docks back
  through "Move to…", by a release over another window (into that window's first group) or when
  its window is closed. eframe 0.38.1 gives only the main window an AccessKit adapter, so until an
  egui release carries the fix, docking is the accessible way (O-92, ADR-0049).
- **Layout model:** panels by stable ID, groups, splits and per window its position where the
  platform reports it, size and scale, kept with the settings (§2) and migrated with them; `ui`
  builds the trees from it in every frame and reads a drop back, and the crate's serialised form is
  never stored. Every workspace has an arrangement of its own, whose floating windows are open while
  the workspace is shown. A window whose title bar would be on no monitor opens where the platform
  puts it, and its stored place stays until the user moves it. The model also holds per window its
  full-screen monitor and will hold, under Wayland, the compositor's session ID (ADR-0040).
- **Full screen on a chosen monitor** (R-UI-30, ADR-0040): every window, through egui's
  `ViewportBuilder::with_monitor` and `ViewportCommand::SetMonitor`. egui 0.38.1 names a monitor
  only by its position in winit's `available_monitors()` order and gives the app no list of
  monitors (Corrected 2026-12-23: eframe's `Frame::winit_window` and `CreationContext::winit_window`
  reach winit's list), so the layout model stores the position the user chose with the monitor's size and
  refresh rate from `ViewportInfo`. A restore that finds no monitor there, or one whose size
  differs by more than 0.5 dip or refresh rate by more than 0.5 Hz, leaves full screen as soon as
  the window reports its monitor and opens a normal window; Xwayland reports refresh rates up to
  0.23 Hz off. Corrected 2026-12-23: because winit's list is within reach, the app compares the
  stored monitor with that list before it asks for full screen. A window whose monitor is not
  recognised opens as a normal window at once, never for a moment on the wrong monitor. Position,
  size and refresh rate come from winit's list; the stored choice stays until the user enters or
  leaves full screen. Checked on Windows the same day with several monitors at 150 %, for the
  workbench and a floating window.
- **Wayland** (O-89, ADR-0040): each window keeps its panels and size, the compositor places it,
  and "Move to…" moves panels between windows. A header released outside its window docks into
  the first group of the app's window that reports the pointer's enter within 250 ms of the
  release, and floats without one; drag-and-drop and the restore through
  `xdg-session-management-v1` are taken over once winit and egui support them, checked at every
  egui update. A setting runs the app as an X11 client under XWayland from the next start: `ui`
  opens a probe connection to the X server and, if it succeeds, builds eframe's event loop for
  X11 through `NativeOptions::event_loop_builder`; otherwise it builds it for Wayland and says
  so, as winit 0.30.13 creates only one event loop per process. Corrected 2026-12-23:
  a connection alone proves too little. winit loads its X11 libraries itself, and without
  `libxkbcommon-x11` it panicked although the X server answered (seen in WSLg). So the probe is a
  second process of the program with the only argument `--check-x11`, which builds the event loop
  for X11 and ends; only when it succeeds within 3 seconds does the program build its own.
- Measured in the [docking spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/35) on
  2026-12-19 with eframe 0.38.1: on Windows and X11 a floating window opens at the release point
  on a second monitor and returns there after a restart; Wayland reports no window positions, and
  the winit release eframe 0.38.1 uses has neither drag-and-drop nor session management there, so
  the compositor places floating windows and no panel is dropped onto another window (O-88; what
  R-UI-2 promises there was decided in O-89); macOS is not verified (O-74). X11 and Wayland
  deliver a release outside the window together with the pointer's leave, so the drop point is
  read from `interact_pos`. Measured again on 2026-12-20 for O-89
  ([#164](https://github.com/Spurwerk-HQ/Spurwerk/issues/164)): under XWayland floating windows
  open at the release point on either monitor, a drop docks by position, positions are restored,
  and Orca and Shift+Escape work; at a fractional scale on GNOME the text is sharp only with
  Mutter's experimental `xwayland-native-scaling`. Natively under Wayland on Mutter 48.7 the other
  window reported the pointer's enter in the release frame in 10 of 10 drops. Full screen on the
  second monitor and its restore work under Wayland, XWayland and X11.

### 7.2 2D canvas

- A custom wgpu paint callback inside egui draws the plan from **retained GPU buffers** per tile;
  a track piece is tessellated (lyon) only when it changes. A vertex holds its point on the line
  and lyon's stroke normal, and the vertex shader sets the width for the current zoom with a
  minimum width in pixels, so one buffer serves every zoom. Tiles outside the view are skipped.
- **Level of detail:** centre lines while the two rails would lie less than 3 dip apart (design
  system [14](../design/system/14-plan-canvas.md) §5), rails from there, and sleepers further in;
  sleepers as instanced geometry.
- A spatial index (R*-tree) serves hit-testing and picks the objects in view; labels, highlights and
  handles are egui shapes, which egui tessellates every frame. Snapping looks at every open endpoint
  of the plan: with 5,000 pieces that all lie loose, it takes 0.7 to 2 ms for a piece in hand or one
  that is moved (release build, 2026-12-24, outside the reference profile).
- Measured in the [plan canvas spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/33) on
  2026-12-18 in the reference profile (03 §4.17): a synthetic A3 layout of 5,000 track pieces
  pans and zooms with 95 % of the frames within 2.44 ms, four times that layout within 4.41 ms,
  against 16.7 ms for R-NF-1. Drawing the track as egui shapes instead raises eframe's CPU time
  per frame at A3 from 0.58 to 3.22 ms at the 95th percentile and leaves 90 to 92 % of the frames
  within 16.7 ms in the zoom phases of four times A3, so the track mesh stays in retained buffers.
- While assistive technology or any other program reads the accessibility tree, the plan describes
  the objects in view as nodes, which costs time in every frame. A moving view therefore describes
  only the focused object (design system [14](../design/system/14-plan-canvas.md) §6).
- The benchmark `pan_and_zoom` of `ui-canvas` plays the scripted pan and zoom of R-NF-1 in a window;
  the [runbook](../runbook/reference-profile.md) §4 says how it is run in the reference profile.
- **Overlays** show heights and grades, polarity, power districts, feedback sections, findings
  and live occupancy.
  Overlays never rely on colour alone: patterns and labels make them readable for colour-blind
  users (R-UI-5).

### 7.3 3D view

An own wgpu pipeline on the same device, fed by the same model: Track and roadbed extruded along
the centre line, terrain mesh, structures, vehicles from glTF. No game engine (ADR-0001).

- **Chunks:** the static scene is split into chunks of about one benchwork board, each culled
  against the view frustum as a whole. Sleepers, structures, trees and signals are instanced unit
  meshes; sleepers are drawn only near the eye.
- **Frame:** an egui paint callback renders the view offscreen with multisampling and reverse-Z
  depth and copies it into egui's pass.
- **Shadows:** the sun's shadow map of the static scene is rendered again only when the scene or
  the light changes; moving vehicles are shadowed separately.
- Measured in the [3D view spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/34) on
  2026-12-18 in the reference profile (03 §4.17): the A3 layout of the plan canvas spike, extruded
  on three levels with benchwork, terrain on a 20 mm grid, 900 stand-in houses, 11,250 trees and
  155,280 sleepers, is orbited, flown over and walked through at an H0 figure's eye height with
  95 % of the frames within 8.65 ms at 4× multisampling. A 4096 × 4096 shadow map rendered in
  every frame raises this to 15.75 ms, one rendered once to 9.10 ms; multisampling costs about
  3 ms per frame, sleepers beyond 3 m about 1 ms. The integrated GPU sets the frame rate: eframe's
  CPU time per frame stays below 1.2 ms at the 95th percentile. R-NF-21 asks for 95 % of the
  frames within 16.7 ms with 50 trains of 10 textured vehicles added, each casting its shadow, and
  a cab ride (decided 2026-12-19, O-52).

Grade edits in 3D use the same undoable commands as the plan (§4.5, R-TRK-7a). Both views and
the profile read the grades and findings derived from the same model snapshot (§4.1, §5.1).

### 7.4 Control panel and throttles

The control panel is a schematic diagram, generated from the track plan or drawn on a grid, and
usable with mouse, keyboard and touch. Handheld throttles speak Spurwerk Link and reach the app
through the device they are plugged into and `backend-link` (R-CTL-24, ADR-0025 rule 5); after 1.0,
throttle apps also connect through the `server` crate (R-CTL-3).

### 7.5 Cross-cutting

The design system and accessibility (§7.8), UI languages as language packs (§7.6), themes as
theme packs (§7.7), keyboard operation for every command, scalable UI, print preview.

### 7.6 Languages

Every UI language is a language pack (ADR-0006): a folder named by its BCP 47 tag with Fluent files
and a manifest `language.toml` (names, fallback chain, licence, formatting conventions, optional
font and credits). `en-GB` is the complete source catalogue with a translator comment per message;
`de-DE` is bundled and complete.

```text
languages/
├── en-GB/              source catalogue, bundled
│   ├── language.toml
│   ├── workbench.ftl   one file per UI area
│   └── …
├── de-DE/              bundled
└── de-AT/              user pack in the data root: only what differs, fallback de-DE
```

- **Sources:** bundled packs ship with the app; user packs live in `languages/` in the data
  directory, installed from a folder or ZIP file the user chooses or from a package index
  (R-LIB-8). A user pack overrides a bundled pack of the same tag message by message.
- **Resolution:** user pack, bundled pack of the same tag, fallback tags, `en-GB`; per message,
  never a raw ID; the language changes at run time (R-L10N-6).
- **Completeness:** the settings show for each language how many percent of the messages of `en-GB`
  come from its own packs or its fallback languages, without `en-GB` itself, rounded down.
- **Refusal:** the program reads the user's packs at its start. A pack whose folder is not named by
  its tag, that has an error or that breaks a limit is left out as a whole; a notice and the
  terminal name the pack, the file, the line and the reason. The limits: 256 packs, of which, in
  the order of their names, at most 16 MiB of texts and 256 MiB of fonts are read, 64 Fluent files
  of 512 KiB each, 20,000 messages of 8 KiB each with the terms and the repeated ones, which are
  counted before the file is parsed, placeables and calls 16 levels deep, a formatted text of 64 KiB,
  and a manifest of 512 KiB whose tables and arrays lie at most 64 deep (§6).
  Because `fluent-syntax` 0.12.0 has no limit for nesting and panics at an escape
  that ends within a character, `l10n` looks through a file before that parser reads it. A message
  takes at most 16 KiB together with everything it refers to, which counts at every reference,
  because `fluent-bundle` 0.16.0 does not limit references in the arguments of a call and the program
  formats a text whenever it shows it. The loader rejects the entire pack if a pattern
  exceeds the limit or refers back to itself. It reports the original file, line and cause and
  keeps the active catalogue. A missing reference, a blank or overlong result or a formatting
  failure at run time still falls back like a missing message. A text
  shows nothing when it holds only blanks, control characters, characters with the Unicode property
  `Default_Ignorable_Code_Point` (UAX #44, 18.0.0, checked 2026-12-26) and U+2800.
- **Manifest:** `schema` is the version of the format, 1 when it is missing; another version is
  refused with that reason. The tag and up to 8 fallback tags have at most 64 characters and work as
  the name of a folder on every platform; the names and the version have at most 64 characters, the
  licence 256, all in one line without control characters and marks that change the direction of
  text. So that every number and date is read as it was written, the decimal separator is a full
  stop, a comma or U+066B; the separator of groups is another one of these, an apostrophe, U+2019,
  U+066C, a space, U+00A0, U+2009, U+202F or nothing; and the date, of at most 32 characters, holds
  `yyyy`, `MM` and `dd` once each and no other digit.
- **Message IDs** are typed constants checked against `en-GB` by `cargo xtask check`; a changed
  meaning gets a new ID, so no pack shows a stale translation.
- **Installing:** the dialog of design system 13 §19 installs, updates, removes and reloads packs while
  the program runs. If a file is spoilt afterwards, the pack stays as it was last read until the
  program ends, and the dialog says why. Whoever removes the present language gets the first of its
  fallback languages. The format is in [`docs/spec/language-pack/`](../spec/language-pack/1/README.md).
- **Translator tools:** template export, pack check with file and line, reload on request
  (R-L10N-7, R-L10N-8). The template of `l10n` is a manifest to fill in, the licence and the files
  of `en-GB` with their comments; it is a valid pack at every moment. The check lists every finding
  at once in the order of file and line: errors, duplicate, missing and obsolete messages, variables
  that differ from `en-GB` and right-to-left text. A missing message names its place in `en-GB`.
  Texts of a bundled pack with the same tag and of the fallback chain count as present.
- **Formatting:** plural rules come from CLDR through `fluent-bundle`; number and date formats
  from the pack's manifest; lengths follow the unit setting, not the language.
- **Scripts:** a pack for a script the bundled fonts do not cover brings a font under a licence
  that allows redistribution or names a system font. `user-packs` looks through it first, because
  egui panics at a font that it cannot read and a glyph of any size would take memory without
  limit: at most 64 MiB, in a pack 32 MiB, and no outline that reaches farther than 16 font sizes.
  The font serves only for characters that the bundled fonts lack, first that of the present
  language, then those of its fallbacks and of the others. Printed and exported documents use the
  bundled fonts only. Complex scripts that run left to right are shaped correctly; right-to-left
  scripts wait until egui supports bidirectional text (O-28, register of egui deviations in
  [design system 08](../design/system/08-component-format.md) §2), and a user pack with
  right-to-left text installs with a warning.
- **Safety:** emergency stop and track power are recognisable by icon, shape and position, never
  by text alone, so a pack cannot disguise them.

### 7.7 Themes

Corrected 2026-12-29: the initial preference is System (ADR-0072). Dark is the base
for token resolution. An explicit theme remains selected across changes in system
colours. [ADR-0074](../adr/0074-portable-theme-profiles.md) and the
[profile contract](../design/shared-components.md#personal-theme-profiles)
define the profile default and the four selectable common palettes.

Control size is independent of the theme, text scale, zoom and available width
(ADR-0073, [layout and density](../design/system/05-layout-and-density.md#choosing-the-control-size)).
The desktop keeps the saved choice separate from the simultaneous input capabilities
in the platform report. The UI kit resolves both again on every change. Without confirmed
touch the default is Comfortable and Compact is opt-in. Touch alone requires
Touch. On hybrid devices Automatic chooses Touch and explicit desktop sizes apply.
The desktop processes device
reports in order. When a touch starts or a floating window has yet to supply its
input, the desktop waits until all windows have finished hit testing for this frame.
A first touch before detection or in conflict with a precise-only report triggers
one fresh request across all windows. The desktop retains the touch observation until the platform
confirms a touch device and then its removal. Neither the report nor this override
is stored in a theme or a Project.

The UI takes its look from design tokens. A theme folder holds one
`profile.theme.toml` in Flieder schema 2 with an ID, a name, an accent and
four common palettes. The optional `org.spurwerk.spurwerk` extension carries
versioned product metadata, a default mode, the base and token overrides.
Its colours may produce warnings. The common palettes must pass the shared
contrast checks. Use the same profile when transporting the folder by ZIP.
Keep the identifier and its spelling. Reject collisions and names that are
not portable before writing. A profile holds at most 512 KiB, including
extension data. Never make a copy on startup.

```text
themes/
├── dark/                bundled, every token with a comment, end of every base chain
│                        and fallback when System receives no colour preference
├── light/               bundled
├── high-contrast-light/ bundled, WCAG level AAA for text
├── high-contrast-dark/  bundled, WCAG level AAA for text
├── dimmed/              bundled, for darkened layout rooms
└── my-panel/            user pack in the data root: only Control panel tokens, base dark
```

- **Tokens** are semantic and grouped (workbench, canvas, control panel, 3D view, states); view
  code names them through typed constants, and `cargo xtask check` rejects colour, size and font
  literals outside `theme`.
- **Resolution:** a token resolves along the theme's base chain to the default theme, so a partial
  theme is complete. The theme changes at run time; the plan canvas and the control panel may use
  a theme of their own (R-UI-19); the app follows the operating system's light or dark preference
  and its high-contrast setting where the platform reports them (O-34), and builds a sixth theme,
  System contrast, at run time from the contrast colours a platform hands over, as Windows does
  (O-78). eframe passes on only the light or dark preference on Windows; the app reads the other
  settings itself through `ports-platform` (O-34, O-83).
- **Values:** the token set and the values of the bundled themes come from the design system
  (§7.8, R-UI-23; [docs/design/system/](../design/system/README.md)).
- **Guardrails:** contrast checks against WCAG 2.2 (level AA, high-contrast themes AAA for text);
  safety tokens fall back to the base values when a theme makes them unreadable, gives opposite
  states colours that look alike, or takes a length or a text style out of the limits that keep the
  safety controls legible and inside the window (design system 02 §6); state patterns, symbols and
  labels and the emergency-stop and track-power symbols cannot be changed by a theme (R-UI-5,
  R-UI-16). A translucent colour is measured as it looks on its surface.
- **User themes:** the program reads the folders in `themes/` of the data root at its start, each
  named by the ID of its theme. A theme without a base inherits from the default theme. A theme is
  refused with file, line and reason when it has an error, breaks a limit (256 themes, of which at
  most 16 MiB are read in the order of their names, 512 KiB per
  profile, 4,096 values, 8 references in a row, 8 base themes, 64 characters for an ID, a version
  and a name, 256 for the author and the licence) or shows a safety token on a surface where the
  value of no base theme can be read either; its author then has to set that token as well. The
  settings show the values that a base theme gives for safety alongside all other contrast warnings
  for the selected mode. A failing ratio that rounds to the threshold is labelled as just below it.
- **Installing:** as for languages (§7.6), in the same dialog. A new profile needs a free
  folder name. Only an explicit replacement may displace a readable profile of the same
  ID. Check the installed profile and its companion files again before replacement. If
  the folder appeared, disappeared or its pack changed after the report, stop and ask
  the user to check the pack again. Removing the active theme selects a bundled one.
  See [the theme pack format](../spec/theme-pack/2/README.md). Fonts and icon sets
  of ADR-0010 rule 3 are not read yet.
- **Token names:** the table of aliases in `theme` keeps every former name of the schema; the check
  names each that a theme still uses.
- **Tools:** template export, gallery, theme check with file and line, reload, theme editor
  (R-UI-17, R-UI-18). The template includes `profile.theme.toml` with commented examples
  of every token, plus `LICENSE-MIT` and `LICENSE-APACHE`. A folder or ZIP installation
  retains both licence texts. The check lists errors, unknown tokens, pairs with too little
  contrast and safety tokens that a base theme gives in the order of the lines.
- **Way out:** the option `--default-theme` starts the program with the bundled themes in the place of
  the chosen ones, for a theme that nobody can work with.
- **Outside the theme:** prints and exported images use a print style; colours the user assigns in
  a Project are Project data; extensions reference tokens and set no colours of their own.

### 7.8 Design system and accessibility

The UI is built on researched standards and one design system, in this order (ADR-0012): research
of UI and UX practice and of the accessibility standards and laws that apply (R-UI-22), the
conformance target (O-36), the design system (R-UI-23), then the UI. Both documents live in
`docs/design/`, and @greluc reviewed both on 2026-12-09, before any UI code beyond the M0a
spikes.

- **Conformance target** (O-36, decided 2026-12-08): WCAG 2.2 level AA as WCAG2ICT interprets
  it and EN 301 549 V4.1.1 clauses 5, 10, 11 and 12; web pages WCAG 2.2 level AA as web content
  and clause 9; no AAA success criterion. The UI follows "Design Windows apps", Apple's Human
  Interface Guidelines and the GNOME Human Interface Guidelines (R-UI-21, R-UI-24). Before each
  minor release the editions are checked at their sources; a newer edition becomes an open point
  for @greluc (ADR-0012 rule 3).
- **Design system:** principles, design tokens (§7.7), typography, layout, palettes, iconography,
  components with states and keyboard and screen-reader behaviour, interaction patterns, the plan
  canvas and its overlays, control-panel and throttle patterns, the reserved safety controls, the
  print style, writing style, motion and the brand (logo and app icon, O-77), and the register of
  the deviations that egui forces.
  `ui-kit` implements its components by composition. The gallery (R-UI-17) shows them.
  A UI change that needs something new changes the design system first.
- **[Flieder UI](../design/shared-components.md)** (ADR-0071, ADR-0072, ADR-0073, ADR-0082, ADR-0083, ADR-0084). The
  `theme`, `l10n` and `ui-kit` boundaries take `flieder-design`, `flieder-i18n` and
  `flieder-egui` respectively at the same reviewed version. Build one strict catalogue per
  pack without implicit functions or injected labels. Keep the product fallback chain,
  diagnostic lines and formatting conventions (§7.6). System resolves to a standard
  appearance or platform colours. A fixed choice can also be Dimmed or a user pack.
  Use the shared component API first. The current controls retain their keyboard,
  accessibility and safety contracts until the corresponding shared variants pass review.
- **Accessibility layer:** AccessKit (R-UI-4) exposes every `ui-kit` component with name, role,
  state and value. The plan canvas and the control panel expose their objects as accessibility
  nodes, with focusable objects, an object list and the inspector as the accessible alternative
  (R-UI-25); occupancy, signal aspects, findings and the emergency stop are announced (R-UI-24).
  The M0 spike verified that it reaches the screen readers, with NVDA and Narrator on Windows and
  with Orca on Linux, with gaps in egui's own widgets that `ui-kit` fills through
  Flieder UI. On Linux, AccessKit's AT-SPI adapter does not yet pass a drop-down list's
  choice and expanded state or a value text. Until it does, `ui-kit` must give
  Orca the choice as a selected child of the field (O-37). macOS follows once a Mac is
  available (O-74).
- **Input devices:** Resolve the saved control size against all detected pointer kinds.
  The Windows appearance worker reads the [WinRT pointer list](https://learn.microsoft.com/en-us/windows/apps/develop/input/identify-input-devices)
  on its normal reads, including focus changes and the periodic refresh. Mouse and pen
  are precise. Any touch device makes a precise set hybrid. An absent, partial or
  unrecognised report is Unknown. The [Linux settings portal](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.Settings.html)
  has no complete pointer inventory. Keep Unknown where no reliable adapter is
  available. Store only the preference, never a device list or an identifier.
  These bindings were checked on 2026-12-29 (ADR-0073).
- **Operating-system settings:** high contrast, reduced motion and text scaling are followed where
  the platform reports them (R-UI-26, O-34, O-37); text follows the platform's text scaling between
  the design system's text floor and the platform's maximum, a factor below 1.0 included (O-78,
  ADR-0012 rule 5); reduced motion sets every animation-duration token to zero. eframe passes on
  none of these settings, so `platform-native` reads them with safe calls and reports their
  changes (O-83): on Windows from WinRT `UISettings` and `AccessibilitySettings`, taking high
  contrast and its colours on `ColorValuesChanged` and text scaling on `TextScaleFactorChanged`;
  on Linux from the XDG settings portal and its `SettingChanged` signal; on macOS from
  `NSWorkspace`. What a platform does not signal, the text cursor width and reduced motion on
  Windows and every setting on macOS, is read again on focus gain and on a slow timer. Under X11
  and XWayland, GNOME also hands every app the text-scaling factor it starts with as its display
  scale (`Xft.dpi`); the app divides that factor out of the scale eframe reports and applies text
  scaling to text alone, as under Wayland and on Windows (design system 04 §6).
  Until a Mac is available (O-74), the reader for macOS reports no setting, and the user picks the
  theme and reduced motion by hand.
- **Verification:** accessibility-tree tests in CI (§12), the contrast check (R-UI-16) and the
  colour-vision simulation of the design system; screen-reader tests before every release once
  testers with screen readers are available (O-74), and until then one check by @greluc on the
  release candidate that becomes 1.0 (O-73); from 1.0 a conformance statement per release, a
  report per criterion that names what was not tested and claims conformance only when every
  applicable criterion is met (R-UI-27, ADR-0012 rule 6); usability tests with users after 1.0
  (R-UI-28, O-66).

## 8. Platforms and packaging

- **Desktop variant** (R-NF-4, ADR-0014): Windows and Linux (Wayland and X11), each on x86-64 and
  arm64, and macOS on Apple Silicon from the first release, each as a native program built for a
  Tier 1 Rust target of its platform and architecture; no emulation or compatibility layer and no
  browser shell. Each platform gets an installer, and Windows and Linux also a portable version
  (R-NF-13, §8.1, ADR-0035). The minimum version of each operating system: the platform table in
  03 §4.17 (O-40). Every desktop package except the AppImage also carries the headless build as a
  second program, `spurwerk-headless`, with the same minimum versions and data root (ADR-0014
  rule 1, decided by @greluc on 2026-12-20).
- **Windows and macOS** (ADR-0035, decided by @greluc on 2026-12-19, O-25):
  - **Windows:** a per-user MSI for x64 and arm64, built with WiX Toolset 7, which installs into
    `%LOCALAPPDATA%\Programs\Spurwerk` without a UAC prompt, through a minimal dialog set of its
    own without a licence page (ADR-0043 rule 5). It registers the file types with the
    ProgIDs of ADR-0038, writes one value per component under `HKCU\Software\Spurwerk` as that
    component's key path, and adds its folder to the user's `PATH` through msi-path-guard 0.2.0
    from @greluc's account `greluc` (ADR-0036, ADR-0043), built into a helper of a support crate
    of ours with the installer ID `Spurwerk` (`SpurwerkPrerelease` for pre-releases) and embedded
    in the MSI. Its uninstall runs the app's removal command (§8.1). The portable version is a ZIP
    archive. Every Windows program links the MSVC runtime statically, so neither the MSI nor the
    ZIP ships a runtime DLL (ADR-0043 rule 6).
  - **macOS:** a ZIP archive of the app written by `cargo xtask`, because two builds of a DMG
    differ (ADR-0035 rule 3, checked on 2026-12-25); no portable
    version, because Gatekeeper's translocation hides a folder next to the app.
- **Linux desktop as Flatpak, AppImage, DEB package and RPM package** (R-NF-13, O-58, decided by
  @greluc on 2026-12-08, the RPM package added the same day with O-40): the Linux desktop app ships
  in four formats, each for x86-64 and arm64.
  - **Flatpak** on a current stable Flatpak runtime. Its permissions are only what the app needs:
    the display (Wayland, and X11 in every installation for the XWayland setting, ADR-0040,
    O-89), the GPU (`--device=dri`), the network for LAN hardware
    and JMRI (`--share=network`), every device (`--device=all`) for the stop devices of M5, the
    game controllers of M8b and the serial ports after 1.0, kept by @greluc on 2026-12-20 although
    `--device=input` (since Flatpak 1.15.6) would give the input devices alone, as serial ports
    have no narrower route (checked 2026-12-20), and through which it also opens Spurwerk Link
    devices, without the USB portal (ADR-0042 rule 6, O-84), and the accessibility bus
    (`--talk-name=org.a11y.Bus`, without which AccessKit does not register and screen readers hear
    nothing, approved by @greluc on 2026-12-19, O-49). Projects, the backup folder and the folders
    of an import are chosen through the file-chooser portal, without broad file system access; the
    M0a spike verified that its grants last across restarts and reboots, that they are read-write,
    and that the settings portal needs no permission (O-49). A Project the file manager hands over
    gets only a transient document-portal entry, which is gone once the document portal stops, as
    at a reboot, and which the app cannot make lasting from inside the sandbox (O-90). The
    recent-Projects list keeps such a Project with the host path the portal reports; once it is no
    longer readable, choosing it shows a note of the app's own and then opens the file-chooser
    portal in the recorded folder, and the file chosen there replaces the entry. A handed-over
    Project whose host path matches a lasting entry opens through that entry. The Flatpak exports the shared-mime-info file and the icons of ADR-0038, and keeps the data root
    in `~/.var/app/org.spurwerk.spurwerk` (§8.1).
  - **AppImage**: runs without installation from a single file. It needs FUSE or falls back to
    `--appimage-extract-and-run` when the user asks for it, which leaves the extracted files in the
    temporary folder until its runtime is fixed (ADR-0015 rule 9). Its type 2 runtime, the signed
    `continuous` release pinned by digest, is third-party native code (§11). It is also the Linux
    portable version, with its data folder next to the AppImage file, which the app finds through
    `APPIMAGE` (ADR-0015 rule 4); otherwise its data root is `$XDG_DATA_HOME/spurwerk` (§8.1).
    Verified in M0 on 2026-12-19 on x86-64 and arm64 (O-25).
  - **DEB package** in the same binary format and under the same Debian Policy as the server's DEB
    package (ADR-0014 rule 5), without a service and without a system user. It installs machine-wide
    with administrator rights, as the format requires; its data root is `$XDG_DATA_HOME/spurwerk`
    (§8.1). Its package name is `spurwerk` (ADR-0017); it supports Debian 13 and Ubuntu 26.04
    (03 §4.17, O-40).
  - **RPM package** in the RPM v4 format, which the rpm of Enterprise Linux 10 reads (4.19.1.1 in
    Rocky Linux 10, checked 2026-12-08 and again in Rocky Linux 10.3 on 2026-12-20; the v6 format
    is a draft), without a service and without a system user. It installs machine-wide with
    administrator rights, as the format requires; its data root is `$XDG_DATA_HOME/spurwerk`
    (§8.1). It supports Red Hat Enterprise Linux 10 and Rocky Linux 10
    (03 §4.17, O-40); its package name is `spurwerk` (ADR-0017). It is built with `rpmbuild` from
    the shared program below and follows Fedora's Packaging Guidelines, except that the program is
    not compiled with their Rust flags and no debuginfo package is built (ADR-0037).
  - The program in the AppImage, the DEB package and the RPM package needs at most glibc 2.39, the
    C library of Enterprise Linux 10 (O-40).
  - The DEB and RPM packages alike install the launcher entry, the shared-mime-info file of
    ADR-0038 (`.spwk` from the first release, `.spwkpkg` from M8b) and, from the first release
    after a Spurwerk Link device has a product ID of pid.codes, the udev rule of ADR-0042 rule 5
    for those product IDs. They declare as hard dependencies only what both programs need; the
    libraries that only the window loads (Wayland, X11, xkbcommon, Vulkan and EGL) are
    recommended dependencies (`Recommends`), so that a computer without a desktop installs them
    without these for `spurwerk-headless` (ADR-0014 rule 3). Checked 2026-12-24: both programs link
    only the C library (2.39) and `libgcc_s`; the window loads the eleven libraries that
    `xtask/src/package/shared_library.rs` lists with their packages, and the build of a package
    fails when a program names another library or no longer names one of them. The DEB package also
    recommends a Vulkan driver, `xdg-utils`, which opens the user guide (ADR-0063), and
    `xdg-desktop-portal`, which shows the dialogs for files.

  The channel of all four: for now artefacts of GitHub releases only (O-41, decided 2026-12-08).
  Their build tools: `flatpak-builder` from Flathub's `org.flatpak.Builder`, `appimagetool`,
  `dpkg-deb` and `rpmbuild` (ADR-0035 rule 4). No further Linux format is planned for 1.0.
- **Identifiers** (ADR-0017, O-44, decided by @greluc on 2026-12-09): under the project's own
  domain `spurwerk.org`, `org.spurwerk.spurwerk` is the macOS bundle identifier, the Flatpak app
  ID and the AppStream ID of every Linux package. The desktop DEB and RPM packages are named
  `spurwerk`, the AppImage `Spurwerk-<version>-<arch>.AppImage`, and the server's DEB package
  and OCI image `spurwerk-server`. The Windows MSI's package identifier is `org.spurwerk.spurwerk`
  for both architectures, from which WiX derives its UpgradeCode, and
  `org.spurwerk.spurwerk.prerelease` for pre-releases; the Windows and macOS artefacts are
  `Spurwerk-<version>-<arch>.msi`, `Spurwerk-<version>-<arch>-portable.zip` and
  `Spurwerk-<version>-aarch64.zip` (ADR-0035 rules 1 to 3).
- **Depot before 1.0** (R-COL-13): pair, search and link from the desktop and the headless build
  at M2. At M6 an operator must be able to install the headless build and use it to create,
  edit, save and reconcile records. The operator starts `spurwerk-headless serve` by hand, which
  holds the data root (§8.1), and works in `spurwerk-headless console`, a local client for the
  same operating-system user, one at a time (ADR-0029 rule 13); each user's Depot permissions
  apply. The headless
  build is the `headless` feature set of `app` without backends and `server` (07 §2.4, ADR-0007
  rule 4). It ships as `spurwerk-headless` in every desktop package except the AppImage, on every
  desktop platform, with the minimum versions and the data root of its package (ADR-0014 rule 1,
  decided by @greluc on 2026-12-20); a computer without a desktop installs the DEB or RPM package
  without its recommended dependencies, or the Flatpak. This work leaves the full operating
  server and its web interface on their later schedule.
- **Server variant** (R-NF-9, R-NF-12, ADR-0014): the headless build with the backends and
  `server` (07 §2.4: the model thread with the Project, Collection, Catalogue, settings and secrets
  stores, the operation runtime with the safety core, the backends, `server` with its protocols
  and `l10n` for the texts of the web interface; no window) as a native Linux program for x86-64
  and arm64 after 1.0 (minimum versions: O-75, fixed with R-NF-9 after 1.0), used through the
  network services of `server`. The technology of its web interface (`server-web`) is O-48; how
  it is set up without a window is designed with R-NF-9.
  It is packaged two ways, each built in CI from the signed tag and smoke-tested against the Virtual
  layout (install, start, a request on loopback, stop); the Flatpak, the AppImage and the RPM
  package are for the desktop only, and the desktop DEB package is a package of its own:
  - **DEB package** `spurwerk-server` in the binary format 2.0 of `deb(5)`, following the Debian
    Policy current at build time (4.7.4.1 on 2026-12-07), with a systemd service unit named after
    the package (Policy §9.3.1); it runs as an unprivileged system user of its own;
  - **OCI container image** `spurwerk-server` conforming to the OCI Image Format Specification
    (v1.1.1, the latest release on 2026-12-07), as an image index with one native image per CPU
    architecture, running as a non-root user and tested with Docker and Podman. Serial devices are
    passed with `--device`, which does not follow a device that is unplugged and plugged in again;
    the user guide shows how to handle that.
- **Safety and security in every package:** network services stay off until configured (R-SEC-5);
  inside a container they bind to the container's interface, and the documented start publishes
  their ports on the host's loopback address only (`docker run -p` without an address publishes on
  all interfaces). No track power at start (R-SAFE-2). The emergency-stop path is the same as on
  the desktop (§5.2, ADR-0011); without a window its inputs are the stop control on every page of
  the web interface, the handheld throttles, the stop devices and the stops the hardware reports,
  plus the runtime watchdog and the command station's connection watchdog. The server variant
  switches track power on only while at least one stop input a person can operate is enabled: a
  connected web page with the stop control, a connected handheld throttle, a stop device, or a
  device or command station that counts under ADR-0032 rule 6; the watchdogs do not count. An
  ordered shutdown by systemd or the container runtime triggers the emergency stop while track
  power is on or unknown at a backend, before the runtime ends (R-SAFE-13).
- A browser version is not a 1.0 goal, but one with the **full feature set**, not only a viewer,
  must stay possible (O-8, R-NF-11). The architecture keeps that door open:
  - layers 0–2 stay free of platform APIs and compile for `wasm32-unknown-unknown` (§3.1);
  - layers 3 and 4 reach the platform only through ports with one implementation per target:
    file access with atomic save (`platform-native`; browser file access and storage), the data
    root, connections (`transport`:
    native serial, TCP and UDP; WebSerial and WebSocket in the browser), threads and timers (native
    threads and the async runtime; web workers and the browser event loop), and the clock;
  - the `app` crate is the native composition root; a browser version adds a second composition
    root and the browser implementations of those ports, not a rewrite of the engines or the UI.
  - egui 0.38.0 on WebAssembly reaches no screen reader, as AccessKit 0.25.2 has no web adapter
    (read on 2026-12-08, O-48), so how the browser version meets R-UI-24 is decided after 1.0
    together with the technology of the web interface (O-48).
- In a browser, USB devices and protocols on raw UDP or TCP (Spurwerk Link, Z21; after 1.0 LocoNet
  over TCP, DCC-EX over TCP, ECoS) cannot be reached directly; they need WebSerial where the
  device has a serial port, the JMRI backend
  over WebSocket, or a small native bridge, decided when the browser version is planned.
- Release artefacts signed with Sigstore Cosign and a CycloneDX SBOM per package (R-SEC-6, O-46,
  ADR-0035 rule 6): every shipped file, every SBOM, `SHA256SUMS.txt` and `SHA3-512SUMS.txt` carry
  a Sigstore bundle of their own, signed with the release key, whose public key lies in
  `release-keys/`; GitHub artifact attestations add provenance and the signed SBOMs. Release
  builds are reproducible, which
  CI checks with a second build (R-SEC-12, O-51); the tool versions are verified at the source in
  M0. No operating-system code signing (O-11), so Windows SmartScreen and macOS Gatekeeper warn on
  first start and the user guide says how to proceed. The app for macOS carries an ad hoc signature
  over the whole bundle, which is no Developer ID signature (ADR-0070). Package formats and build
  tools of the desktop variant: ADR-0035. Every
  package of either variant is a signed release artefact with an SBOM of its own (R-SEC-6), with
  the components that Cargo does not know (ADR-0014 rule 8).

### 8.1 Data root and the installation lifecycle

The settings file in the data root uses schema 3 (ADR-0074).
The `theme-mode` key chooses a personal profile variant.
Use `light-theme-mode` and `dark-theme-mode` for the two system choices.
Omit a mode for the profile default. The other values are `dark`, `light`,
`dark-contrast` and `light-contrast`. Keep the theme ID separate from its mode.
The `control-size` key stores
`automatic`, `compact`, `comfortable` or `touch`. A missing value means `automatic`.
When upgrading from schema 1, keep a valid `control-size` value. If the key is
missing or invalid, use `automatic`. Report an invalid value separately. Migrate
in memory and preserve the other settings, including unknown keys. Only saving
the settings writes the new schema. A newer schema stays protected from writes.
The settings file keeps its existing backup and removal scope.

Everything the app writes for a user lives under one **data root** (R-NF-14, ADR-0015). The
`platform` port resolves it once at start; no other code builds a path to user data.

| Installation | Data root (O-43) |
|---|---|
| Windows, installed | `Spurwerk` in the Local AppData known folder (`%LOCALAPPDATA%`), resolved through the known-folder API, never a fixed path |
| macOS | The folder `org.spurwerk.spurwerk`, named after the bundle identifier (ADR-0017), in `~/Library/Application Support`, caches included; the cache folder is excluded from backups through Foundation's `isExcludedFromBackup` (macOS 10.10 and later, checked 2026-12-09) |
| Linux, desktop DEB package and RPM package | `spurwerk` in `$XDG_DATA_HOME` (default `~/.local/share`), settings, state and caches included |
| Linux, AppImage | The same path; used as the portable version, the marker `spurwerk.portable` and the data folder `spurwerk-data` next to the AppImage file, found through `APPIMAGE` (ADR-0015 rule 4, O-25) |
| Linux, Flatpak | The same path inside the app's folder `~/.var/app/org.spurwerk.spurwerk`, which Flatpak sets as `$XDG_DATA_HOME` |
| Portable version, Windows | The folder `spurwerk-data` beside the marker file `spurwerk.portable` in the folder unpacked from the portable ZIP (ADR-0015 rule 4); macOS has no portable version (ADR-0035) |
| Server variant, DEB package (after 1.0) | `/var/lib/spurwerk-server` for data, settings and logs (R-NF-22); the systemd journal holds only what systemd records about the unit itself |
| Server variant, OCI image (after 1.0) | One volume mounted at a documented path; the container writes nowhere else |

`spurwerk-headless` uses the data root of its package (ADR-0014 rule 1).

- **Override:** the command-line option `--data-root <path>` and the environment variable
  `SPWK_DATA_ROOT` select another data root, for tests and for users who keep their data elsewhere.
  The option takes precedence over the variable, the variable over the portable marker, and the
  marker over the default (ADR-0015 rule 1). An override must name a folder that is missing,
  empty or a data root already, recognised by the layout's version file; for any other folder
  the app says so and exits without writing. A start with an override adds its path to a list in
  the default data root of its installation, only if that data root exists already, and a start
  that reads the list drops entries whose folder is gone; backups leave the list out. In the
  Flatpak an override outside the app's folder needs `flatpak override --filesystem=<path>`.
- **Portable data folder:** a portable version that cannot create or write its data folder, or
  finds one that is neither empty nor a data root, names it and exits without writing anywhere;
  it never falls back to an installation's data root (R-NF-13, ADR-0015 rule 4).
- **Layout:** fixed subfolders for settings, secrets, the Collection with its photos and documents
  (ADR-0023, ADR-0041), the user's Catalogue entries and imports (ADR-0054), the user's
  prices (§2), the package registry,
  packages (language packs, themes, track libraries, extensions with their data), autosave versions, session recordings, safety copies,
  logs and caches, the list of overrides, `pre-releases/`, and on Linux and macOS the folder of
  the headless console's socket, which only the user can open (ADR-0029 rule 13); the layout
  carries a schema version like every persisted format (§6), kept by `data-root`, in a version
  file that also marks the folder as a data root. Corrected 2026-12-20: the list named backups,
  which are saved where the user chooses; only safety copies live in the data root (ADR-0015
  rule 7).
  In M0 the version file is `data-root.toml` with `schema = 1`, the lock file `data-root.lock`, the
  list `overrides.toml`, and the subfolders `settings` and `logs`; every further subfolder comes
  with the part that writes it. The versions of the Collection lie in `autosave/collection`, beside
  the rings of the Projects, which have numbers as names. A folder that holds nothing but the lock file, the remains of an
  interrupted save of the version file or empty folders of pre-releases counts as empty.
  `settings/settings.toml` and `overrides.toml` hold at most 1 MiB, `data-root.toml` at most 4,096
  bytes, each with the depth of §6. In the settings, splits of panels lie at most 16 levels in one
  another, and the names of the language and the theme are single lines of at most 64 characters. The
  place of a window has a corner within 100,000 points of the origin, a width and a height of 1 to
  16,384 points and a scale of 0.25 to 16; a window with another place counts as a wrong value. A
  settings file that nests too deep counts as damaged: the program starts with its defaults and the
  next save keeps the old file beside the new one. A larger one stays as it is and is not read, and a
  save that would write a larger one fails and leaves the file as it is.
- **One instance:** a running app holds an operating-system lock on a file in its data root,
  released when the process ends; a second start with the same data root says that Spurwerk is
  already running with it and exits without changing anything (R-NF-23, ADR-0015 rule 10).
  `spurwerk-headless` takes the same lock. Every deletion of a data root, a pre-release's folder
  or an override first takes its lock and leaves a folder whose lock another process holds
  untouched, naming it with the reason.
- **Pre-releases:** Before 1.0.0 every pre-release keeps its data in `pre-releases/<version>/` below
  the data root, in the portable data folder and under an override as well; a release from 1.0.0
  uses the data root itself (O-70). At start, a pre-release or release that finds the folders of
  other pre-releases names them with their size and offers to delete them, with a backup first and
  no answer preselected; it never deletes them unasked, and the user can turn the question off
  (O-43). Removing a pre-release deletes only its own folder, and the folder above it only if that
  is then empty; a release's removal deletes the whole data root with the folders of pre-releases
  and names them first (ADR-0015 rule 6). A data root that the last pre-release leaves empty goes
  as well.
- **Removal command:** `spurwerk --remove-data` opens the window of design system 13 §24, and
  `--remove-data-unattended`, which `spurwerk-headless` has too, deletes the data of the version
  without a question, leaves the overrides, names every folder on the standard error output and
  ends with a failure when its folder is in use or is no data root. Neither opens a session, so
  neither holds a lock of its own or writes a log into the folder that it deletes. The command in
  the File menu ends the program and starts it again with `--remove-data`.
- **Outside the data root:** Project files and exports, where the user saves them (by default in the
  user's documents folder); camera snapshots and camera recordings, in the folders the user chose
  for them (ADR-0048); the installer's own entries (file types `.spwk` and `.spwkpkg`, launcher
  entry, uninstall entry, and for the Windows MSI one value per component under
  `HKCU\Software\Spurwerk` and its folder in the user's `PATH`, ADR-0035 rule 2), which the
  uninstaller removes, except the default values of the extension keys `.spwk` and `.spwkpkg` on
  Windows, which stay as Microsoft advises (ADR-0038 rule 5). The Windows MSI's `PATH` helper also
  keeps its journal under `HKCU\Software\Spurwerk-Installer\PathOwnership`
  (`SpurwerkPrerelease-Installer` for a pre-release), which holds the `PATH` values before and
  after its last change and stays after uninstall, and an entry for the program folder that was
  in `PATH` before the install stays the user's (ADR-0043 rule 4). Nothing else: no
  registry values of the app, no files in the installation directory (except the portable data
  folder), no system folders.
- **What the system writes on its own** (graphics drivers' shader caches, the system file dialog's
  recent-files list, window-state files of macOS, the window state a Wayland compositor keeps for
  the app's sessions once the app uses session management, which the app's removal of its data root
  asks the compositor to remove (ADR-0040), and for the Flatpak the document portal's entries
  with the host paths the user chose, which stay after `flatpak uninstall --delete-data` and which
  the app cannot remove, as the file chooser never grants it the `delete` permission, O-49) is
  outside the app's control; the app switches off what it can, such as window restoration it does
  not need, and the user guide lists the rest.
- **Install:** per user without administrator rights; machine-wide only where the package format
  offers it, never for the Windows MSI, and with administrator rights only where the format
  requires them (the DEB and RPM packages). The AppImage needs no installation. The installed
  files are the program and its read-only resources (bundled language packs, themes, the bundled
  Catalogue, the user guide in every bundled language, ADR-0019; where it lies: ADR-0063).
- **Update:** a newer installer or package installs over the old one in the same scope and never
  touches the data root. On its first start the new version migrates the data root forward
  (forward-only migrations with tests from every released version) after copying the affected
  parts into a safety copy in the data root; if a migration fails, the data stays as it was and the
  app says so. An older version opens data of a newer schema read-only or offers the safety copy of
  its own version (R-NF-16). The portable version and the AppImage are updated by replacing their program
  files.
- **Uninstall:** removes the program and the installer's entries, then asks whether to delete the
  data root, with "delete" preselected, offers a backup first (R-NF-17) and, with a yes, deletes it;
  an unattended uninstall deletes it as well unless a documented option keeps it, and an uninstall
  that is part of an update never touches it (O-43). The Windows MSI asks through the installed
  app's removal command, which it runs before removing the program files (ADR-0035 rule 2). Without
  dialogs, the property `SPURWERK_KEEP_DATA` keeps the data root, and a data root that cannot be
  deleted stops the uninstall, which then ends with an error. The installer's log names that
  command and its exit status; the folders that the command names on the standard error output do
  not reach it, because Windows Installer does not record the output of a program. On
  macOS, for the Flatpak, the AppImage, the
  desktop DEB and RPM packages and the portable version, which have no uninstaller of ours, the app
  offers the same removal as a command (R-NF-15, ADR-0015 rule 6), and `flatpak uninstall
  --delete-data` removes the Flatpak's folder. Removing the desktop DEB or RPM package with the
  package manager leaves the user's data root, which a package of the system cannot reach in every
  user's home; the in-app command deletes it. The removal also offers the overrides on its list,
  each with path and size, none preselected and with a backup first, and deletes only a folder that
  is still a data root; an unattended uninstall leaves them and names them in its log (ADR-0015
  rule 6). After 1.0, the DEB package of the server variant keeps `/var/lib/spurwerk-server` on
  remove and deletes it on purge, as Debian Policy §10.7.3 and §10.8 do for configuration and
  logs; a container volume is removed by the user, as the user guide says.
- **Backup and transfer:** the data root, or chosen parts, and chosen Projects are saved as one
  backup archive (§6) and restored on any platform, installed or portable, by hand or on a schedule
  the user sets (R-NF-17, R-NF-18). Backups go where the user saves them, so they survive an
  uninstall; only the safety copies taken before an update or a restore live in the data root, and
  a backup target inside the data root is refused (ADR-0015 rule 7).
- **Checks in CI:** install, update over every released version with a filled data root, and
  uninstall on each platform and package format (on Linux the Flatpak, the AppImage, the desktop
  DEB package and the RPM package, each on x86-64 and arm64), each followed by a leftover check
  that lists every file, folder and registry entry outside the data root and the installation and
  fails on any that is not on the accepted list of that platform and format (the items above that
  the uninstaller leaves or the system writes on its own); the Windows MSI also runs the `PATH`
  cases of its helper on x64 and arm64 (ADR-0035 rule 2), and the checks of ADR-0043 rule 7: a
  run with rollback disabled refused, repair, a rollback probe from a modified copy of the next
  MSI, a downgrade and the other CPU's MSI refused, the folder cases, the raw `PATH` restored
  exactly and an install through its dialogs, only on GitHub-hosted runners with an opt-in tied to
  the run; the portable version is checked to
  write nothing outside its folder; removing a pre-release beside a release leaves the release's
  data unchanged, and a removal while another process holds the lock deletes nothing of that data
  root. A filled data root with
  Projects is backed up and restored on every platform, including backups from every released
  version and a damaged backup that must change nothing (ADR-0015 rule 9). The workflow `Check`
  does this on every desktop target with the code of the program: each target saves backups, and
  each restores those of all others. The same with installed packages follows with the checks of
  the packages.

## 9. Security, safety and privacy

### 9.1 Threat model

| Source | Risk | Measure |
|---|---|---|
| Files from others (parameter files, layouts, OMRIF, decoder definitions, Project files, packages, language packs and theme packs with their fonts and icons) | Crash, memory exhaustion, decompression bombs, path traversal from archives; a pack disguising a safety control or making a safety state unreadable; scripts or external references in SVG icons | Parsers without panics, explicit limits on compressed and decompressed size, fuzz targets, no path from an archive is used as a file path; reserved safety symbols, safety-token contrast fallback (R-UI-16); SVG only in a restricted subset |
| Hardware on the LAN and JMRI (from M5, ADR-0031, ADR-0067); after 1.0 MQTT brokers | Anyone on the segment driving trains; unauthenticated protocols of third-party systems (Z21, LocoNet over TCP, DCC-EX, JMRI JSON, MQTT without TLS) can be spoofed; a discovery answer can name a false device | Spurwerk Link over IP only in a Noise session with keys paired over USB, and the stop lane and track power only inside it (ADR-0026); connect only to configured hosts and brokers the user entered; found devices only proposed, never connected without the user's confirmation (D5); document "trusted LAN segment" as a precondition; TLS where a peer offers it (JMRI behind a reverse proxy, verified with the OS trust store or a pinned certificate, R-SEC-4, ADR-0046); on Linux the OS trust store is the system's CA files without revocation checking, on Windows and macOS the OS may fetch revocation data and certificates (D9) |
| Clients of our `server` (handheld throttles, companion programs) | Anyone on the LAN driving trains; a local program reading the Collection or driving trains; a flooding client delaying a stop | Off by default, loopback until enabled, pairing token, rate limits (R-SEC-5); stop messages recognised on the listener's own thread and exempt from rate limits (§5.2); capabilities per companion program and the session switch for commands (ADR-0009, R-SEC-10, R-SAFE-7) |
| Spurwerk Depot (D7) | Disclosure across inventories, invalid records, conflicting or repeated updates; photos and documents carrying metadata, macros or malformed content | Verify the service identity. Bind revocable grants to the installation, user and inventory. Start read-only. Check each operation and field, bound and fuzz the parser (R-SEC-2) and reconcile retries (§6). Check each file's type, size and SHA-256, remove photo metadata and refuse documents with macros (ADR-0041). |
| The console endpoint of the headless build (ADR-0029 rule 13) | Another local user or program driving the Depot workflow, or flooding or crashing the service | Only the same operating-system user, checked through the operating system; one client at a time; a bounded, versioned protocol with a fuzz target; no network listener; the O-70 security review. |
| User scripts and extensions (R-AUT-9, R-EXT-6) | Escaping the sandbox, reading or leaking data, exhausting memory or time, crashing the engine, bypassing the interlocking, delaying an emergency stop, disguising a control | Sandbox without file system, network, processes or wall-clock time; a process of its own per extension, whose messages the app reads as untrusted input; not covered: code that breaks out of the sandbox has the rights of the user's account (ADR-0057 rule 5); capabilities the user granted; limits per call; edits only as commands, operation only through the runtime's API and the interlocking, outside the runtime thread; UI only through declared views with reserved safety controls and origin marks; validated output; safe mode and quarantine; a Project never contains code (08 §9, §10; R-SEC-7, R-SEC-9, R-SAFE-7) |
| Supply chain | Malicious or vulnerable dependency | `AGENTS.md` supply-chain rules; O-12 |

### 9.2 Operational safety

Emergency stop, also when supervision ends by quitting, disconnecting or a lost connection,
confirmation by feedback, no automatic track power at startup, speed limits that settings can
only tighten (R-SAFE-*). The emergency stop is a hard requirement with a path of its own that
nothing in the app can impede, proven by fault injection (§5.2, ADR-0011); on macOS an open menu of
the menu bar can cost a second press (ADR-0056 rule 5). The software is not a
safety device: the documentation says so and names what no software can do (a failed computer,
power supply or connection), and the layout's own protection (the command station's and
booster's stop, booster short-circuit shutdown) stays the last line.

### 9.3 Data-flow inventory

| # | Destination | Data | When | Default |
|---|---|---|---|---|
| D1 | A Spurwerk Link device the user confirmed (USB or LAN); a Z21 or JMRI host the user configured, from M5 (ADR-0031, ADR-0067); after 1.0 another hardware host the user configured, or an MQTT broker the user entered (R-HW-16) (LAN or loopback) | Control commands, feedback, CV values; to Spurwerk Link devices also the computer's public key at pairing, device configuration, the DCC-A table of decoder identities and addresses, and firmware images the user chose (ADR-0026) | While connected | No connection until configured |
| D2 | Download URL or package index the user confirms (track libraries, decoder definitions, language packs, theme packs, releases of the open article database, R-LIB-9; data packages and extensions, R-EXT-5, O-30; the project's index comes entered with its public key and is read only on the user's action; another index is added with its address and public key, ADR-0024) | HTTP request without user data | On the user's action | Off |
| D3 | Update check (GitHub Releases API of `Spurwerk-HQ/Spurwerk`, ADR-0016) | One anonymous request | On start, if enabled | Off (R-SEC-11, O-13) |
| D4 | Clients of the `server` crate | Layout state, throttle commands; for companion programs the data their capabilities grant (ADR-0009, O-33); after 1.0, to paired clients, the video of cameras the server relays (R-HW-29, ADR-0044) | While the server runs | Off |
| D5 | The link-local mDNS multicast group (R-HW-15) | Discovery queries only, for Spurwerk Link devices and for the camera service types of ADR-0044; found devices and cameras are shown for the user to confirm before any connection | In the background, only while the connection dialog is open | Off outside the dialog |
| D6 | The link-local mDNS multicast group (R-SEC-5) | Advertisement of a service of `server`: its service type, instance name and port, the computer's host name and address | While that service runs, is reachable on the LAN and its advertisement switch is on | Off |
| D7 | The Spurwerk Depot service the user selected and confirmed, directly over HTTPS without a proxy (ADR-0029) | Pairing and authorisation data, with every request a DPoP proof (public key of the pairing, proof ID, issue time, algorithm, signature, method, target address, nonce, hash of the access credential; ADR-0050), searches, article and item references, descriptive fields, quantities, movements, revisions and operation IDs as the [field matrix](../spec/depot/0.1.0-draft.2/fields.md) allows; photos and documents in both directions under ADR-0041; purchase, warranty and receipt data only from Depot, each under its own grant | On pairing; then at start, every 5 minutes, before each send and on the user's command while the adapter is enabled; changes only after the user approved them at an explicit save | Off |
| D8 | A camera the user configured or confirmed, on the trusted LAN segment of A5 or over HTTPS (LAN or WLAN; R-HW-26, R-HW-27, ADR-0044) | Stream and snapshot requests (RTSP DESCRIBE, SETUP, PLAY and TEARDOWN; HTTP GET), the camera's user name and the Digest response, or the Basic password the user allowed | Only while its view, a throttle showing it or a recording of it is open | No camera until configured |
| D9 | Made by the operating system, not by the app, while it verifies a certificate for `rustls-platform-verifier` (ADR-0046): on Windows the CRL, OCSP and issuer addresses the certificate names and Windows Update for roots; on macOS the addresses the certificate names, as Apple's default policy decides; on Linux none. Through the system's own proxy settings | Requests for revocation data and certificates, which tell a certificate authority which certificate was checked | Only during a TLS connection of D1 (JMRI), D2, D3, D7 or D8 that the user's settings or actions started; never for a pinned certificate, which is checked against the pin alone | Off while no such connection runs |

D5 and D6 were approved by @greluc on 2026-12-08 (O-50, O-53); D8, the camera types of D5 and
the relayed video of D4 on 2026-12-20 (ADR-0044); D9 on 2026-12-21 (O-54, ADR-0046). The data
categories of D1
for Spurwerk Link devices are part of ADR-0026 and approved with it.

Connections inside the user's desktop session are not destinations of this inventory, as nothing
leaves the computer: the display server and compositor (with the session ID and window names of
session management, ADR-0040), the portals and the accessibility bus (decided by @greluc on
2026-12-20, O-89). The same holds for a page that the user opens in the web browser, such as the user
guide or the link of a note (R-TRK-12): the app hands the address to the platform, on the user's command
only, and connects to nothing itself.

@greluc approved D7 on 2026-12-20 under O-87: the destination, the fields in each direction,
the triggers, local storage, credential protection and the trust model of
[ADR-0029](../adr/0029-spurwerk-depot-inventory-interface.md) and the
[contract](../spec/depot/0.1.0-draft.2/README.md). Its TLS provider and verifier were decided
with O-14 and O-54 on 2026-12-21 (ADR-0046). No third-party Catalogue definitions, Project
files or live operating data travel over D7. The user must separately enable the adapter and
approve any write access.

@greluc approved the proof fields of D7 on 2026-12-23 under O-94, with
[ADR-0050](../adr/0050-depot-credentials-bound-to-a-pairing-key.md): every Depot credential is bound
to a key per pairing. Proofs, keys, their thumbprints and nonces never enter a log or report.

Corrected 2026-12-17: decide the TLS provider (O-14, §11) and check whether the OS verifier
behind `rustls-platform-verifier` fetches revocation data or intermediate certificates (O-54)
before the first TLS connection, at the latest before Depot access in M2. Any such fetch needs
its own approved row or must be disabled. M5 uses Noise for Spurwerk Link over IP (ADR-0026).
Decided 2026-12-21 (ADR-0046): `aws-lc-rs` is the provider, and the verifier's fetches are D9.

Local storage: Project files, exports and backups where the user saves them; settings, secrets,
Collection, Catalogue, the package registry, user language packs and themes, installed packages
and extensions, autosave versions, session recordings, safety copies, logs and caches in the data
root (§8.1; corrected 2026-12-20: backups are saved where the user chooses, only safety copies
live in the data root); logs are UTF-8 text in the line format of §6, rotated, size-limited and free of personal
data and secrets, and never sent
(R-NF-22); nothing in the installation directory except the data folder of the portable version.

## 10. Technology candidates

Updated 2026-12-30. Use [zbus 5.19.2](https://crates.io/crates/zbus/5.19.2)
and zbus_macros 5.19.2 with [zvariant 5.15.2](https://crates.io/crates/zvariant/5.15.2)
and zvariant_utils 4.2.1 for the Linux portal and accessibility stack.
These patch versions address [RUSTSEC-2026-0740](https://rustsec.org/advisories/RUSTSEC-2026-0740.html)
and [RUSTSEC-2026-0741](https://rustsec.org/advisories/RUSTSEC-2026-0741.html)
and retain the fix for [RUSTSEC-2026-0724](https://rustsec.org/advisories/RUSTSEC-2026-0724.html).
Checked all four registry checksums, MIT licences, original manifests and
Rust files against the [source revision](https://github.com/z-galaxy/zbus/tree/a07f1a9cc1676d06da997ee43b2c92c143c8d5fc).
The shared signature in zvariant uses a pointer into immutable static or
reference-counted storage. No new build scripts, native sources, destinations
or runtime threads. Other locked packages and features stay unchanged.

Updated 2027-01-01. zbus and zbus_macros move to [5.19.3](https://crates.io/crates/zbus/5.19.3),
which fixes a deadlock of services on the bus
([RUSTSEC-2026-0752](https://rustsec.org/advisories/RUSTSEC-2026-0752.html)). Compared the
published sources of both versions: the licence is still MIT, and there are no new dependencies,
build scripts, native sources, `unsafe` code or destinations.

Latest versions on crates.io on 2026-12-07 (pre-releases excluded where a stable line exists).
ADR-0001, accepted on 2026-12-20, chooses Rust, `eframe`/`egui` on `wgpu` and `lyon`, and
ADR-0033 `egui_tiles`; every other row is chosen by an accepted ADR that names it or when it is
verified in M0, and every version is verified at source in M0 before it is pinned. A row
without a version names a function whose crate or tool is chosen and verified at source in M0,
read for native code and for connections of its own (privacy gate) before it is accepted.
Decided by @greluc on 2026-12-21 (ticket
[Dependency set for M0 and M1, its native-code rows and the scope of crate verification](https://github.com/Spurwerk-HQ/Spurwerk/issues/65)):
every candidate of this table is verified at source in M0, also those first used after M1 or
after 1.0 ([Remaining crate candidates of 04 §10 at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/195)),
and verified again before the milestone that first uses it; the crates of M0 and M1 enter the
workspace with the features this table names and no others.

| Area | Candidate | Version | Note |
|---|---|---|---|
| Toolchain | Rust stable, edition 2024 | 1.101.0 | Pinned in `rust-toolchain.toml`; the minimum Rust version (`rust-version`) is 1.101, changed by @greluc on 2026-12-09 from 1.100.1 (O-76), because release builds use Cargo's `trim-paths`, which is stable only from 1.101 (O-51); not released on 2026-12-09, so M0a pins it once it is released and verified; egui 0.38 needs 1.95. Checked 2026-12-21: stable is 1.100.1, beta 1.101.0-beta.7 (2026-12-17); the Cargo book dates Cargo 1.101 to 2026-12-24 with `profile.trim-paths` stable, and the beta builds a crate with `trim-paths` and `rust-version = "1.101"` without `-Z` flags; every crate of the M0 and M1 probe declares at most 1.96. Updated 2026-12-24: 1.101.0 is released (2026-12-24) and pinned; its release notes name `profile.trim-paths` as stable, and its platform floors are those of 1.100.1 |
| UI | `eframe` / `egui` (wgpu backend) | 0.38.1 | Without default features, listing `wgpu`, `wayland`, `x11`, `accesskit`, `clipboard`; `default_fonts` left out by @greluc on 2026-12-21, so egui's Hack and Ubuntu Light are not bundled and the app loads only the fonts of ADR-0022 rule 2 (Noto Sans, Noto Sans Mono); corrected 2026-12-21, the defaults of 0.38.1 also enable `links` (`webbrowser`), `system_fonts` (fontique, which loads libfontconfig) and `web_screen_reader`; with the list, `winit`'s `wayland-dlopen` is named, or libwayland is linked at build time; `winit`'s `wayland-csd-adwaita` is kept, chosen by @greluc on 2026-12-21, so GNOME, which offers no server-side decorations, draws a frame with the title: it resolves to `sctk-adwaita` 0.10.1 (MIT, pure Rust), embeds the font Cantarell Regular (OFL-1.1), which takes a row in 06 §7 and the third-party notices under ADR-0022 rule 2 when it is pinned in M0b, and runs `gsettings`, `fc-match` and `dbus-send` as child processes; without it the frame is a plain bar without a title. Updated 2026-12-19: 0.38.1, released on 2026-12-15, still requires `wgpu` ^30.0 and `winit` ^0.30.13 |
| Docking | `egui_tiles` | 0.19.0 | Without default features; chosen in the docking spike (ADR-0033, O-16); MIT OR Apache-2.0; its version follows egui (0.19.0 requires `egui` ^0.38.0) |
| Windows known folders, opening files and appearance settings | `windows` | 0.62.2 | Only on Windows, in `platform-native`, with the features `Devices_Input`, `Foundation`, `Storage`, `Storage_Streams`, `System` and `UI_ViewManagement`: `UISettings` and `AccessibilitySettings` report the appearance settings (§7.8, O-83), `Launcher` opens the user guide (ADR-0063) and the links of notes (R-TRK-12) in the browser, and `UserDataPaths` names the known folder for local application data without `unsafe` of ours, which `SHGetKnownFolderPath` through `windows-sys` would need (`unsafe_code` is forbidden, §12). Already in the tree through `wgpu`, so it adds no crate. Read on 2026-12-23: MIT OR Apache-2.0, `rust-version` 1.82, no `build.rs`; `UserDataPaths` exists since Windows 10 build 16299 and returns the paths a desktop app would use ([Microsoft](https://learn.microsoft.com/en-us/uwp/api/windows.storage.userdatapaths)); covered by the system-bindings row of §11 |
| Appearance settings on Linux | `zbus` | 5.19.3 | Only on Linux, in `platform-native`, without default features, with `async-io` and `blocking-api`: it reads the XDG settings portal on the session bus (§7.8), which O-83 found to be the way. The same version is in the tree through AccessKit's adapter, so it adds no crate. Read on 2026-12-24: MIT, `rust-version` 1.87, no C; §5.4 lists the connection executor and the shared driver and pool approved on 2026-12-29 (O-83) |
| Dialogs for files on Windows and macOS | `rfd` | 0.18.0 | Only on Windows and macOS, without default features, in `platform-native`; chosen by @greluc on 2026-12-25. Read on 2026-12-25: MIT, `rust-version` 1.92, no compiled native code; its `build.rs` only links AppKit. On Windows the blocking call runs on the dialog thread of `app` (§5.4), because the asynchronous one starts a thread of its own; on macOS that thread waits while the sheet runs on the main thread, which `rfd` supports once a window runs, although it recommends to start from the main thread; not yet seen on a Mac (O-74). New in the tree is `objc2-uniform-type-identifiers` 0.3.2. Not used on Linux, where it loads `libdbus` or starts `zenity`; covered by the system-bindings row of §11 |
| Dialogs for files on Linux | `zbus`, `futures-core` | 5.19.3, 0.3.34 | Only on Linux, in `platform-native`: the `FileChooser` portal in version 4 ([specification](https://flatpak.github.io/xdg-desktop-portal/docs/doc-org.freedesktop.portal.FileChooser.html), read on 2026-12-25), beside the settings portal of O-83. Both are in the tree through AccessKit, so they add no crate. Read on 2026-12-25: MIT and MIT OR Apache-2.0, no `build.rs`. The connection has no thread of its own; `async-io` keeps the one that AccessKit already starts. Under Wayland the dialog does not name its window, which would need the `xdg-foreign` protocol |
| Handles of a window | `raw-window-handle` | 0.6.2 | In `platform-native`, so that a dialog for files belongs to the main window; in the tree through `winit`. Read on 2026-12-25: MIT OR Apache-2.0 OR Zlib, no `build.rs` |
| macOS menu bar | `muda` | 0.22.3 | Only on macOS, without default features, in `platform-native` (ADR-0056); chosen by @greluc on 2026-12-23. Read on 2026-12-23: Apache-2.0 OR MIT, `rust-version` 1.92, no compiled native code, no threads or connections of its own on macOS, about 48 `unsafe` on the macOS path, on the `objc2` 0.6 that `eframe` brings, covered by the system-bindings row of §11; new in the tree are `keyboard-types` and `crossbeam-channel`. It cannot remove a shortcut from an item, so the menus are rebuilt; they change in place where only labels and states differ (corrected 2026-12-25); the checks on a Mac are in O-74 ([research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/menu-bar-table-223/docs/research/macos-menu-bar.md)) |
| Table and list | Flieder UI collections in `ui-kit` (§7.8), with existing editing and accessibility controls until the full contract passes | – | Chosen by @greluc on 2026-12-23: no table crate for egui 0.38 creates table nodes for AccessKit, handles the keyboard, holds a selection or identifies rows by object; shares rows, selection and keyboard code with the tree (design system 12 §5, §6). Fallback, if frozen columns or grouped headers become requirements: `egui_table` 0.12.0 (MIT OR Apache-2.0, requires `egui` ^0.38.0). `egui_extras` is not used for tables ([research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/menu-bar-table-223/docs/research/table-widget.md)) |
| GPU | `wgpu` (through `egui-wgpu`) | 30.0.2 | Version follows egui: `eframe` and `egui-wgpu` 0.38.0 require `wgpu` ^30.0. Checked 2026-12-21: 0.38.1 still requires ^30.0 (31.0.1 exists); the default backends include GLES (glow, libEGL loaded at run time, `glutin_wgl_sys` on Windows), which @greluc kept on 2026-12-21 as the fallback for machines without Vulkan, DX12 or Metal |
| Windowing | `winit` (through `eframe`) | 0.30.13 | Version follows egui (`eframe` 0.38.0 requires ^0.30.13); its Wayland and X11 requirements bound the Linux minimum versions (O-40) |
| Tessellation | `lyon` | 1.0.19 | |
| Curves | `kurbo` | 0.13.2 | Offset curves, Bézier fitting |
| Math | `glam` (`DVec2`/`DVec3` in the model) | 0.34.3 | Without default features, with `std` and `f64` |
| Graphs | `petgraph` | 0.8.3 | Or own adjacency structures in `track` |
| Spatial index | `rstar` | 0.14.0 | |
| Parsing | `winnow` | 1.0.5 | Parameter files, text protocols |
| Serialisation | `serde`, `serde_json`, `schemars` | 1.0.230, 1.0.157, 1.2.3 | |
| Container | `zip` | 9.10.1 | Without default features: stored entries need no codec, and the defaults pull in several compression back ends. `xtask` adds `deflate-flate2-zlib-rs`, Deflate in Rust, to write the portable ZIP, and `user-packs` to read themes and languages. Updated 2026-12-23: 9.10.1. Corrected 2026-12-24: `format-container` does not use it. The crate sets the language encoding flag only for names beyond ASCII and does not show a reader every field that the archive profile of ADR-0005 rule 5 fixes, so the crate writes and compares the few stored records itself; `zip` stays for the archives of `xtask` and those that may use Deflate |
| Compression | `zstd` (C `libzstd`) | 0.14.5 | O-24; BSD-3-Clause per crates.io; native-code exception (§11); without default features, so the `legacy` decoders (BSD-2-Clause) are not compiled, and without the `rust-backend` feature, which depends on a pre-release crate |
| Errors | `thiserror` (libraries), `anyhow` (binary) | 2.0.21 | |
| Async I/O | `tokio` | 1.55.0 | Only in adapters and `app`; the latest line, not the LTS line 1.53.x (@greluc, 2026-12-21) |
| WebSocket | `tokio-tungstenite` | 0.30.0 | JMRI backend in M5 (ADR-0031, ADR-0067); verified at source before it; without default features, with `connect`, no TLS feature; TLS where JMRI offers it uses the provider and verifier of ADR-0046, and how the stream reaches this crate is read at source before that backend |
| USB | `nusb` | 0.2.9 | Spurwerk Link devices (ADR-0026, ADR-0042); Apache-2.0 OR MIT, pure Rust; in the Flatpak it opens devices through `--device=all`, without the USB portal, and M5 checks enumeration and hot-plugging there; read on 2026-12-21: no C and no `build.rs`, raw system calls on Linux, `windows-sys` 0.61 on Windows, IOKit and CoreFoundation on macOS, covered by the system-bindings row of §11; it starts threads of its own (§5.4); it cannot read HID devices |
| Noise primitives | `x25519-dalek`, `chacha20poly1305`, `sha2` | 3.0.0, 0.11.0, 0.11.3 | The Noise handshake in `spwk-link` (ADR-0026 rule 9); BSD-3-Clause, Apache-2.0 OR MIT, MIT OR Apache-2.0; without an allocator, so `chacha20poly1305` goes without default features (they enable `alloc` and `getrandom`); `Cargo.lock` holds `curve25519-dalek` 5.1.0 or later, as RUSTSEC-2026-0620 (its AVX-512 backend) affects 1.1.0 to 5.0.0 (read 2026-12-21); verified at source again in M4 |
| Noise interoperability | `snow` | 0.10.3 | Development dependency of `spwk-link`'s tests only, as the independent implementation of ADR-0026 rule 9; Apache-2.0 OR MIT |
| TLS | `rustls` with the `aws-lc-rs` provider, `rustls-platform-verifier` | 0.23.49 with `aws-lc-rs` 1.20.0 and `aws-lc-sys` 0.48.0, 0.7.1 (read 2026-12-21) | Decided by @greluc on 2026-12-21 (O-14, O-54, ADR-0046): `aws-lc-rs` without `fips`, a native-code row in §11; the platform verifier with the operating system's trust store, whose fetches on Windows and macOS are §9.3 D9; a pinned certificate is checked against the pin alone; on Linux no revocation is checked |
| Serial | `serialport` / `tokio-serial` | 4.10.1 / 5.5.0 | After 1.0; MPL-2.0 (`serialport`), MIT (`tokio-serial`); without default features, decided by @greluc on 2026-12-21, so Linux scans sysfs for the USB vendor and product IDs and serial number instead of linking libudev; macOS links IOKit and CoreFoundation, Windows uses `windows-sys`, covered by the system-bindings row of §11; `tokio-serial` and `mio-serial` have no release tags, so they are read at their published crates when chosen |
| Discovery | `mdns-sd` | 0.23.1 | Queries while the connection dialog is open (§9.3 D5) and the advertisement of `server`'s services when switched on (§9.3 D6, O-53). Updated 2026-12-21: 0.23.0 changed the browse API; `ServiceDaemon::new()` starts a thread of its own (§5.4), binds UDP 5353 on every IPv4 and IPv6 address and joins the multicast groups on every interface, loopback included, rescanning them every 5 s, so `disable_interface` limits it to the chosen interfaces and `shutdown()` ends it when the dialog closes |
| HTTP client | `ureq` | 3.6.0 | Downloads (D2), the update check (D3, R-SEC-11) and Depot requests (D7, ADR-0029). Opens no connection beyond the request; the operating system's certificate fetches are D9. Chosen by @greluc on 2026-12-21: MIT OR Apache-2.0, forbids `unsafe`, no `build.rs`, blocking, no runtime and no threads of its own; without default features, with `rustls-no-provider` and the `aws-lc-rs` provider set explicitly, and `platform-verifier` (ADR-0046); HTTPS only, no redirect except to the same origin, and no proxy from the environment or the system: a proxy is used only when the user enters one in the settings, and then it is a destination of its own in §9.3. With their defaults `ureq` and `reqwest` 0.13.5 follow up to 10 redirects to any host and take proxies from the environment, `reqwest` also from the system |
| HTTP and WebSocket server | Chosen after 1.0; its candidates verified at source in M0 and again when chosen | – | `server-web` (O-48) and `server-integration` (O-33), both after 1.0. Corrected 2026-12-19: the row planned the choice for M0. Read on 2026-12-21: `axum` 0.8.9 (forbids `unsafe`), `hyper` 1.13.1 and `tower-http` 0.7.1 have no native code; `axum`'s `ws` feature needs `tokio-tungstenite` 0.29 while this table names 0.30, so WebSockets on `hyper` with `tokio-tungstenite` 0.30 keep one version in the tree |
| MQTT client | Chosen after 1.0; its candidates verified at source in M0 and again when chosen | – | The generic backend for self-built nodes (R-HW-16, ADR-0025). Read on 2026-12-21: `rumqttc` 0.25.1 has had no release since 2025-11-21 and its TLS path requires `rustls-webpki` ^0.102, which has open RustSec advisories; its fork `rumqttc-next` 0.35.0, without default features and without a crypto provider until O-14, leads, but has no release tags and one maintainer; `paho-mqtt` is ruled out (the Paho C library and OpenSSL) |
| Package signatures | `minisign-verify` (verifies in `packages`), `minisign` (signs in the build of an index) | 0.3.2 / 0.11.0 | MIT; minisign's format (ADR-0024), with SLH-DSA in Minisign 2's format (ADR-0045, accepted 2026-12-21); versions checked on 2026-12-10, updated on 2026-12-21 (both added Minisign 2 on 2026-12-10, and `minisign` 0.11 signs with SLH-DSA by default), and verified at the source again in M8b; `minisign-verify` has no dependencies |
| PNG encoding | `png` | 0.18.1 | `export-image` (R-IO-5, R-SCN-6), PNG images in PDFs and camera snapshots (ADR-0048); MIT OR Apache-2.0, forbids `unsafe`; `iTXt` with a language tag (ADR-0013 rule 12); chosen by @greluc on 2026-12-21 |
| JSON Schema validation | `jsonschema` | 0.67.0 | Tests of every written JSON file (ADR-0013 rule 6); MIT; without default features and without `resolve-file`, as the defaults pull in `reqwest`, `rustls` and `aws-lc-rs`; chosen by @greluc on 2026-12-21 over `boon` 0.6.1, which has had no release since January 2025 |
| Game-controller input | `gilrs` | 0.11.2 | `input-controllers` (R-CTL-20); Apache-2.0 OR MIT; with its default `wgi` feature; its own row in §11 (libudev on Linux, SDL's controller database), approved by @greluc on 2026-12-21 |
| Stop-device input | `async-hid` as the candidate, chosen and verified at source again in M5 for USB push buttons and foot switches (ADR-0011); game controllers through `gilrs` from M8b (O-69) | 0.5.3 | `input-stop-devices` (R-SAFE-10); MIT, pure Rust (hidraw through `nix` on Linux, the Win32 HID API on Windows, IOHIDManager on macOS), covered by the system-bindings row of §11; no release tags and no `rust-version`. `nusb` reads no HID devices, and `hidapi` always compiles its C library on macOS. Windows opens keyboard and mouse HID devices exclusively, so a device of the keyboard class cannot be a stop device there (R-SAFE-10) |
| Audio output | `cpal` | 0.18.2 | `audio` (R-CTL-14, R-SIM-14); Apache-2.0; without features; its own row in §11 (ALSA on Linux), approved by @greluc on 2026-12-21; `rodio` 0.23.0 only without default features, if it is needed |
| RTSP client | `retina` | 0.4.22 | Cameras over RTSP 1.0 with RTP interleaved over TCP, Basic and Digest, for H.264, H.265 and MJPEG, without TLS (ADR-0044); MIT OR Apache-2.0, pure Rust; read 2026-12-20 |
| Camera video decoding | `rusty_h264-decoder` without default features but `std` (H.264), `rusty_h265` with `simd` (H.265), `zune-jpeg` (MJPEG) | 0.19.0, 1.0.0, 0.5.17 | Pure Rust on every target, no native code (ADR-0047 rule 1); H.265 and the HEIC decoder only with the Cargo feature `hevc`, in no release artefact (ADR-0047 rule 7, ADR-0051); chosen by @greluc on 2026-12-22 on the [camera decoding spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/200). Read 2026-12-22: `rusty_h264-decoder` BSD-2-Clause, forbids `unsafe` with its default features off; `rusty_h265` Apache-2.0, whose `simd` feature brings about 740 lines with `unsafe` in `rusty_h265-accel`; both less than a year old. Corrected 2026-12-26: `zune-jpeg` is at 0.5.19 in `Cargo.lock`, which `image-decoder` uses already. MJPEG wider or higher than 2040 pixels comes over HTTP only (RFC 2435) |
| Recording writer | A writer of our own on `mp4-atom` | 0.18.0 | Fragmented MP4 by stream copy, no encoder (ADR-0047 rule 2); MIT OR Apache-2.0, no `unsafe`; chosen by @greluc on 2026-12-22 on the camera decoding spike, whose recordings passed MP4Box, FFprobe and a full decode |
| Release tools | `cargo-cyclonedx` (CycloneDX SBOM), Sigstore Cosign (signatures), diffoscope (explains a mismatch of the two builds) | 0.5.10 / 3.1.7 / 341 | Cosign raised from 3.1.6 to 3.1.7 on 2026-12-25, checked at its GitHub releases. Versions checked on 2026-12-08, those of `cargo-cyclonedx` and Cosign again on 2026-12-09, Cosign's at its GitHub releases; fixed at the source in M0 (R-SEC-6, O-46, O-51). Decided on 2026-12-09: CycloneDX 1.7 in JSON through `--spec-version 1.7`, because the tool writes 1.3 without it, completed by `cargo xtask sbom`; Cosign signs with a key and logs into Rekor v2; diffoscope (GPL-3.0-or-later) runs only in CI |
| Extension sandbox | `wasmtime`, long-term release line 48 | 48.0.12 | Chosen by @greluc on 2026-12-23 (ADR-0057, O-10), replacing the candidate `wasmi` 2.0.6 of 2026-12-21; Apache-2.0 WITH LLVM-exception; without default features, with `std`, `runtime`, `cranelift`, `pulley` and `component-model`, target `pulley64` on every platform. Read on 2026-12-23: with these features no executable memory, no signal handlers and no threads, files or connections of its own; compiles `helpers.c` on Linux and macOS and no C on Windows (§11); Windows arm64 is only checked, not tested, upstream, so our CI runs the sandbox tests there; supported for 24 months from 2026-08-20, the next long-term release is 60. Tried on 2026-12-23 in the [sandbox spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/228) (ADR-0058); its 98 crates on Windows, read there, are under permissive licences. Corrected 2026-12-23: this row said that `wasmi` limits the module size through `EnforcedLimits`; it has only a fixed cap of 1 GiB |
| Script interpreter, shipped as an extension | Monty | 1.8, once stable | For the Python subset of 08 §5.5 (ADR-0057 rule 9); chosen by @greluc on 2026-12-23 on the sandbox spike, which ran 1.8.0-beta.4, and shipped as Pulley bytecode (ADR-0058). Waits for a stable 1.8 and for a component without SIMD, which the dependency `bytecount` 0.6.9 uses without a condition. The licences of its 163 crates, read that day, are permissive: beside MIT and Apache-2.0 among them Unicode-3.0, and BlueOak-1.0.0 for `minicbor` and `minicbor-serde`, which the FSF's list does not name; they are read again when it is pinned. CPython 3.15.2 with `componentize-py` 0.26.0 stays the second implementation in the conformance suite. Read on 2026-12-23: Monty (`monty`, `MIT AND Python-2.0.1`) is pure Rust, enforces its memory limit only with `monty-alloc`, and its published WebAssembly build includes a type checker, so we build a component of our own; `componentize-py` (Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT) by default downloads a prebuilt CPython while it builds and can build it from the source instead. RustPython 0.6.0 is out, as it needs `malachite` (LGPL-3.0-only). Licences of all dependencies are read when it is pinned |
| Extension connection | `interprocess`, without features | 2.4.11 | The local socket between the app and an extension's process (ADR-0058 rule 5); chosen by @greluc on 2026-12-23. Read that day: 0BSD OR Apache-2.0, no `build.rs`, no compiled native code; system calls through `windows-sys` on Windows and `libc` elsewhere, with about 320 uses of `unsafe` in its sources; on Windows with `recvmsg` (0BSD) and `widestring` (MIT OR Apache-2.0). It names the process at the other end on Windows and Linux and only its user on macOS, and has no read timeout on Windows. A candidate for the console's peer check too (ADR-0029 rule 13) |
| PDF | `pdf-writer` | 0.16.0 | Chosen in the PDF spike (ADR-0034, O-39), under a writer of our own in `export-print`: on 2026-12-19 its test page passed PDF/A-4, -4f and -4e, PDF/UA-2 and WTPDF with veraPDF 1.30.4, while `krilla` 0.8.2, still its latest release, passed PDF/A-4 only; MIT OR Apache-2.0, no native code; the crates that read and subset fonts, compress streams and decode raster images are chosen with the dependency set of M0 and M1: chosen by @greluc on 2026-12-21, `skrifa` 0.50.0 reads fonts, `subsetter` 0.2.6 without default features subsets them, `miniz_oxide` 0.9.1 compresses streams, `png` 0.18.1 decodes PNG images, and a JPEG is embedded unchanged as `DCTDecode` with `zune-jpeg` 0.5.17 reading only its header, so no `image` crate is needed. Corrected 2026-12-24: `zune-jpeg` also decodes the pixels of a JPEG for the print preview, and for a PDF where the JPEG holds inks instead of grey or RGB, because its colours would need the profile of the printer. Corrected 2026-12-26: `Cargo.lock` holds `zune-jpeg` 0.5.19 and `png` 0.18.1, and `image-decoder` uses both. Earlier candidates: `krilla` or `printpdf` (0.8.2 / 0.13.1). Must write PDF 2.0, PDF/A-4, PDF/UA-2 and WTPDF (ADR-0013); on 2026-12-07 `krilla` documented PDF 2.0, PDF/A-4 and PDF/UA-1 but not PDF/UA-2 (O-39). Corrected 2026-12-08: `krilla` also validates PDF/A-4f and PDF/A-4e (without 3D), and its PDF/UA-1 mode is limited to PDF 1.7; `printpdf` writes no tagged structure and offers only PDF/A-1b, PDF/A-2b and PDF/X-1a, so it meets ADR-0013 only with a tagging and PDF/A-4 layer of our own |
| DXF | `dxf` | 0.6.2 | MIT; no `unsafe` and no native code; its `build.rs` generates Rust from the XML in its sources (read 2026-12-21); its main branch has unreleased fixes for untrusted input, so the importer is fuzzed before M8 |
| 3D assets | `gltf` | 1.4.1 | MIT OR Apache-2.0; no `unsafe` and no native code; without its default `import` feature, decided by @greluc on 2026-12-21, as it reads `file:` paths that an asset names; no release since 2024-05-10, with unreleased fixes on its main branch (read 2026-12-21) |
| Linear algebra | `faer` | 0.24.4 | Quantitative electrical analysis; MIT; sparse LU, Cholesky and QR with AMD and COLAMD ordering; chosen by @greluc on 2026-12-21, with its own row in §11. Read on 2026-12-21: it emits assembler through `pulp`'s `build.rs` (`global_asm!`) and `private-gemm-x86`, which its `std` feature enables, and has about 1,200 `unsafe` in its own sources. `nalgebra` 0.35.0 (Apache-2.0) was rejected: `nalgebra-sparse` 0.12.0 offers only a Cholesky factorisation without fill-in reduction, which its documentation does not recommend for serious use, and no sparse LU |
| i18n | `fluent-bundle` | 0.16.0 | Apache-2.0 OR MIT; CLDR plural rules through its dependency `intl_pluralrules` (ADR-0006) |
| Theme documents | `flieder-design` with `theme-file` | 0.12.0 | MIT OR Apache-2.0. Renderer-independent validation of [portable profiles](../adr/0074-portable-theme-profiles.md). |
| Product catalogues | `flieder-i18n`, `unic-langid` | 0.12.0, 0.9.6 | MIT OR Apache-2.0. Canonical language tags and strict [per-pack formatting](../design/shared-components.md#shared-fluent-runtime) without egui. |
| TOML | `toml` | 1.2.3+spec-1.1.0 | MIT OR Apache-2.0; settings, `language.toml`, `profile.theme.toml` |
| SVG icons | `resvg` / `usvg` | 0.51.0 | Apache-2.0 OR MIT; for theme icon sets in a restricted subset (ADR-0010 rule 10), and in `xtask` for the app icon of the packages (O-77); without default features, so no `fontdb`, text or `svgz`; forbid `unsafe`, nesting limit 1024 (checked 2026-12-21) |
| Shared UI and hosted tiles | `flieder-egui` with `icons` and `tiles` | 0.12.0 | [Verified sources](../design/shared-components.md#flieder-0120-source-review). Only the packaged Tabler outlines use egui_extras 0.38.1 with resvg and usvg 0.50.0. Keep the 0.51.0 packaging dependency separate. |
| Tests | `proptest`, `insta`, `egui_kittest`, `criterion` | 1.12.0, 1.49.0, 0.38.1, 0.8.2 | `criterion` without default features, with `cargo_bench_support`; it always depends on `alloca` 0.4.0, whose `build.rs` compiles C (§11, approved 2026-12-21) |

Corrected 2026-12-08: the GPU row named `wgpu` 31.0.1, the newest release on crates.io, but
`eframe` and `egui-wgpu` 0.38.0 require `wgpu` ^30.0, whose newest release is 30.0.2; the
windowing crate `winit`, which `eframe` requires, had no row (checked on crates.io, O-40).

Checked 2026-12-18 on crates.io: `eframe`, `egui` and `egui-wgpu` 0.38.1, released on 2026-12-15,
keep Rust 1.95, `wgpu` ^30.0 and `winit` ^0.30.13. The plan canvas spike built with them, `wgpu`
30.0.2, `lyon` 1.0.19 and `rstar` 0.14.0 on Rust 1.100.1.

The rows of the remaining candidates were checked at source on 2026-12-21 for [Remaining crate candidates of 04 §10 at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/195) ([research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/remaining-crates-04-10/docs/research/remaining-crate-candidates.md)).

Corrected 2026-12-21: the Serialisation row named `serde` 1.0.229, which is yanked; `kurbo`, `zip`,
`tokio` and `egui_kittest` had newer stable releases. Checked on 2026-12-21 against crates.io and
each crate's source at its release, for the ticket
[Toolchain and crates for M0 and M1 at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/64):
every other version of the rows M0 and M1 use is the latest stable release; licences, build scripts,
native code and `unsafe` per crate, and the crates the PDF row leaves open, are recorded on the
research branch
[`research/toolchain-crates-m0-m1`](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/toolchain-crates-m0-m1/docs/research/toolchain-crates-m0-m1.md).
The dependency set, its features and the native-code rows below are decided with it.

## 11. Native-code exception register

| Crate | Native code | Licence | Why | Approved | Re-check |
|---|---|---|---|---|---|
| `zstd` 0.14.5 with `zstd-safe` 8.4.0 and `zstd-sys` 2.2.0+zstd.1.6.0 | The C library `libzstd` 1.6.0, bundled and built with a C compiler by `zstd-sys` | `zstd`, `zstd-safe`: BSD-3-Clause; `zstd-sys`: BSD-3-Clause AND BSD-2-Clause (crates.io, 2026-12-07) | Zstandard compression of the Project file at every level (ADR-0005) | @greluc, 2026-12-07 (O-24) | Verified at source on 2026-12-21: libzstd is upstream tag v1.6.0; upstream offers BSD or GPL-2.0 and Spurwerk takes BSD-3-Clause; on x86-64 Linux and macOS `huf_decompress_amd64.S` is assembled too; the BSD-2-Clause part is the legacy decoders, left out without default features; `ZSTD_SYS_USE_PKG_CONFIG` stays unset in CI, as it switches to a system libzstd. Again when a stable pure-Rust encoder with comparable levels exists |
| System bindings of the UI and platform stack: the `-sys` crates and crates with prebuilt import libraries that `eframe` (windowing on Wayland, X11, Windows and macOS, clipboard), `wgpu`, AccessKit's platform adapters, `rustls-platform-verifier`, `serialport` and `platform-native` (known-folder API, Flatpak portal, `muda` 0.22.3 for the macOS menu bar, `rfd` 0.18.0 for the dialogs for files on Windows and macOS) pull in | Bindings to system libraries; whether any bundles or compiles C code is to verify in M0. Read on 2026-12-21 with the features of §10: none compiles C, except a log shim of `wayland-backend` behind its `log` feature, not confirmed as enabled; `windows_x86_64_msvc` and `windows_aarch64_msvc` 0.52.6 ship prebuilt import libraries (through winit's `windows-sys` 0.52); Linux loads libwayland, libEGL, libvulkan, libxcb, the libX11 family and libxkbcommon at run time; macOS links libobjc, Foundation and AppKit through `objc2` (`muda` too, read 2026-12-23), whose licence file calls the distribution of these SDK-derived bindings "unclear"; `x11-dl`'s `build.rs` writes the build machine's library paths into the binary (O-51) | To verify in M0, per crate | Window, GPU, accessibility, clipboard, certificates, serial ports and the data root on every platform, the menu bar on macOS | @greluc, 2026-12-21, for the parts read on that day, wgpu's GLES backend included, 2026-12-23 for `muda` (ADR-0056) and 2026-12-25 for `rfd`; certificates and serial ports with their own candidates ([Remaining crate candidates of 04 §10 at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/195)) | M0, and with every update of these crates |
| `cpal` 0.18.2 without features, for `audio` (R-CTL-14, R-SIM-14) | Links `libasound.so.2` on Linux through `alsa` 0.11.0 and `alsa-sys` 0.4.0 (pkg-config at build time); WASAPI through `windows` 0.62 on Windows; CoreAudio through `objc2` on macOS; no bundled C; the `asio` feature stays off, as its `build.rs` downloads the Steinberg ASIO SDK | Apache-2.0 (read 2026-12-21) | Announcements and simulated sound | @greluc, 2026-12-21 | Before M7 and with every update |
| `gilrs` 0.11.2 with its default `wgi` feature, for `input-controllers` (R-CTL-20) and stop buttons of game controllers (O-69) | Links `libudev` on Linux through `libudev-sys` 0.1.4 (last released 2018), and in the Flatpak watches `/dev/input` with inotify; Windows.Gaming.Input on Windows; IOKit on macOS; compiles SDL's game-controller database (Zlib) into the binary, which goes into the third-party notices | Apache-2.0 OR MIT; the SDL database Zlib (read 2026-12-21) | Game controllers as throttles and stop buttons | @greluc, 2026-12-21 | Before M8b and with every update |
| `faer` 0.24.4 with `pulp` 0.22.3 and `private-gemm-x86` 0.1.22, for the quantitative electrical analysis (M3) | x86-64 assembler that `pulp`'s `build.rs` always generates and embeds with `global_asm!`, and matrix-multiplication kernels in assembler that `private-gemm-x86` generates, enabled by `faer`'s `std` feature; no C and no system library | `faer`: MIT (read 2026-12-21); `pulp` and `private-gemm-x86` read when pinned before M3 | Sparse LU with fill-in-reducing ordering, which no pure-Rust crate read on 2026-12-21 offers | @greluc, 2026-12-21, subject to a check at source before M3 | Before M3 and with every update |
| `aws-lc-rs` 1.20.0 with `aws-lc-sys` 0.48.0, the crypto provider of `rustls` (ADR-0046) | AWS-LC's C and assembler, compiled by `aws-lc-sys`'s `build.rs` with a C compiler (clang-cl on Windows arm64), without CMake or Go, as `fips` stays off; on Windows x86-64 the prebuilt NASM objects of its repository, taken with `AWS_LC_SYS_PREBUILT_NASM=1` and no NASM on the path, in every build including the second build of O-51 | Read at its sources when it is pinned in M0b (crates.io, 2026-12-21: `aws-lc-rs` `ISC AND (Apache-2.0 OR ISC)`, `aws-lc-sys` `ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)`) | TLS 1.3 with `X25519MLKEM768` (O-87) for downloads, the update check, Depot, JMRI and HTTPS cameras | @greluc, 2026-12-21 (O-14) | With every release of `aws-lc-rs` or `aws-lc-sys` a build takes in |
| `alloca` 0.4.0, a dependency of `criterion` 0.8.2, in benchmarks only | `alloca.c`, compiled with a C compiler by `cc` in its `build.rs`; never shipped | Read when it is pinned in M0b (crates.io: MIT) | `criterion` 0.8 depends on it unconditionally; benchmarks of the performance targets (04 §12, O-52) | @greluc, 2026-12-21 | With every update of `criterion` or `alloca` |
| The AppImage type 2 runtime ([AppImage/type2-runtime](https://github.com/AppImage/type2-runtime)): the signed `continuous` release, pinned by its SHA-256 for x86-64 and arm64 (decided 2026-12-19, ADR-0014 rule 3); checked 2026-12-19: commit `fedfad5`, 944,632 bytes for x86-64 and 936,456 for arm64 (O-25) | Statically linked C code at the head of every AppImage that mounts the payload through FUSE; not compiled into the app, but shipped inside a release artefact | Read in its own files when it is verified. Checked 2026-12-08: MIT, statically linking libfuse 3.15.0 (LGPL-2.1), squashfuse 0.5.2 (BSD-2-Clause), musl, libzstd and zlib (O-25) | Starts the Linux desktop AppImage (§8, O-58) | Verified in M0 on 2026-12-19 (O-25); needs @greluc's approval before M0b builds it | M0, and with every runtime release a build takes in |
| The shared `PATH` helper of the Windows MSI (ADR-0035 rule 2, ADR-0036): `msi-path-guard` 0.2.0 from crates.io (published 2026-12-25, `rust-version` 1.100.1; its WiX files work with dialogs, O-99), with `windows-sys` 0.61.2, `winreg` 0.56.0 and `getrandom` 0.4.4 on Windows; built into the helper binaries of a support crate of ours (ADR-0043 rule 1) | Bindings to Windows system libraries, and `unsafe` calls (`EnumWindows`, `SendMessageTimeoutW`) in one adapter file that sends `WM_SETTINGCHANGE`, pinned by SHA-256 in the crate's own checks; the rest of the crate allows no `unsafe`. Embedded in the MSI as a custom action, not linked into the app | `MIT OR Apache-2.0`: `LICENSE-MIT`, `LICENSE-APACHE` and the SPDX lines of its files at tag `v0.2.0`, read 2026-12-25 | Adds the installation folder to the user's `PATH` and removes it again, keeping the rest of `PATH` exactly as it was | @greluc, 2026-12-20 (ADR-0043) | With every release of the helper that a build takes in |
| `libfuzzer-sys` 0.4.13, used by `cargo-fuzz` 0.13.2, in the fuzz workspace only | The libFuzzer C++ sources, built with a C++ compiler by `cc` and linked only into the fuzz targets | `(MIT OR Apache-2.0) AND NCSA`; `cargo-fuzz`: MIT OR Apache-2.0 (crates.io, 2026-12-08). Corrected 2026-12-21: the vendored libFuzzer files carry `SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception`, which crates.io and the README do not name | Coverage-guided fuzzing of every parser of untrusted input (R-SEC-2) in CI and for developers; never shipped (ADR-0018) | @greluc, 2026-12-09 (O-15) | Verified at source in M0; again with every update of `libfuzzer-sys` |
| `wasmtime` 48.0.12 for the extension sandbox (ADR-0057) | `helpers.c`, one small file compiled by `cc` in its `build.rs` on Linux and macOS; no C on Windows while its feature `async` stays off. `debug-builtins` and `profiling` stay off too, as they add C | Apache-2.0 WITH LLVM-exception (read 2026-12-23) | The sandbox of extensions and user scripts (08 §6) | @greluc, 2026-12-23 | Its third-party crates when it is pinned; with every release a build takes in |
| `psm`, a dependency of Monty through `stacker`, in the script interpreter the app ships (ADR-0058 rule 1); 0.1.32 in the sandbox spike | The prebuilt object `src/arch/wasm32.o`, linked into the interpreter's component; it runs only in the sandbox | MIT OR Apache-2.0 | Monty checks the depth of its stack with it | @greluc, 2026-12-23 (ADR-0058) | When Monty is pinned, and with every release of it a build takes in |

Native code inside a script interpreter that the project ships needs a row too, although it runs
only in the sandbox (ruled by @greluc on 2026-12-23, ADR-0057 rule 9); for Monty it is the row of
`psm`. CPython, which only the conformance suite in CI runs, is not shipped.

Candidates that will need a row, with @greluc's approval, if chosen: a native HEIC decoder only
if no pure-Rust one passes (ADR-0041 rule 1, before M6) and any crate the console's peer check
needs (ADR-0029 rule 13, before M2). Read on 2026-12-21 and covered by the system-bindings row:
`nusb` 0.2.9 (raw system calls on Linux, `windows-sys` on Windows, IOKit and CoreFoundation on
macOS), `serialport` without default features (sysfs instead of libudev on Linux, IOKit and
CoreFoundation on macOS) and `async-hid` 0.5.3 for stop devices (M5).
Graphics drivers are system libraries reached through wgpu, not bundled code.

## 12. Build and CI (from M0)

Apply the [approved development and CI checks](../development.md#development-environments-and-ci)
from M0. Include the conditional minimum Rust build, checkout and privilege controls, native
exit-code handling, documentation links and anchors, issue forms and localisation. Add visual
regression tests alongside the accessibility checks if egui and wgpu are chosen.

- `cargo xtask check`: format, Clippy with the workspace lints, rustdoc with warnings denied,
  tests, the architecture test, `cargo-deny`, licence headers, the language-catalogue checks
  (ADR-0006) and the theme checks: token IDs, no literals outside `theme`, completeness and
  contrast of the bundled themes (ADR-0010), the `changelog.d/` fragments, and the PDF
  conformance check with veraPDF when Docker is available, reported as skipped otherwise
  (ADR-0034). It also checks, without the network, the links and anchors in Markdown and the issue
  forms against GitHub's form schema (read on 2026-12-23); no YAML crate is in the stack, so `xtask`
  reads the part of YAML that the forms use and refuses the rest.
- The workflow `.github/workflows/check.yml` runs on every pull request and on `main`:
  `cargo xtask check` on the five runners of O-68, the release builds and tests of the Linux
  programs in the Rocky Linux 10 container pinned by digest, and gitleaks, actionlint and zizmor in
  fixed versions with checked checksums. gitleaks searches the history of the commit under test,
  because the branch `spike/sha256-ci-tools` holds a throwaway key as its positive control (O-63).
  The five runners restore the built dependencies with `Swatinem/rust-cache`, pinned by full commit
  SHA (O-12). Only a run on `main` saves them, so no pull request changes what another one restores,
  and release builds never use them.
- `cargo xtask changelog <version>` folds the fragments into `CHANGELOG.md` at a release
  ([`changelog.d/README.md`](../../changelog.d/README.md)).
- **Workspace lints** (checked against Rust 1.100.1 and Clippy 0.1.100 on 2026-12-09, and against
  1.101.0 on 2026-12-24, with no lint renamed or removed, O-76): declared once in `[workspace.lints]`. Every crate has `[lints]
  workspace = true`, which Cargo lets no crate extend or override, so an exception is an `#[expect]`
  or an `#[allow]` with a reason at the code it concerns. Every lint is `warn` except `unsafe_code`,
  which is `forbid`; `cargo xtask check` and CI pass `-D warnings`, so no warning is merged. One crate
  is the exception: the one that loads the bundled interpreter's bytecode repeats this set in a table
  of its own with `unsafe_code = "deny"` (ADR-0058 rule 3), and `cargo xtask check` compares the two.
  The fuzz workspace cannot inherit the set, because it is a workspace of its own; it forbids
  `unsafe_code` and warns of Clippy's `pedantic` group, and its workflow passes `-D warnings`.
  - rustc: `unsafe_code`, `missing_docs`, `unreachable_pub`, `unnameable_types`,
    `missing_debug_implementations`, `unused_qualifications`, `elided_lifetimes_in_paths`,
    `let_underscore_drop`, `non_ascii_idents`, `unused_crate_dependencies`. An integration-test or
    benchmark crate that does not use every dependency of its package allows the last one at its
    crate root, with a reason.
  - rustdoc: `missing_crate_level_docs` and `unescaped_backticks`; the rustdoc lints that warn by
    default fail the check through `-D warnings`.
  - Clippy: the group `pedantic` with `priority = -1`; `unwrap_used`, `expect_used`, `panic`,
    `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `dbg_macro`, `print_stdout`,
    `print_stderr`, `allow_attributes_without_reason`, `wildcard_enum_match_arm`; against swallowed
    errors and aborts `let_underscore_must_use`, `map_err_ignore`, `unused_result_ok`, `exit`,
    `string_slice`; for determinism `iter_over_hash_type`, `float_cmp_const`, `lossy_float_literal`;
    against shared state `clone_on_ref_ptr`, `rc_mutex`, `mutex_atomic`, `mutex_integer`; for module
    files `mod_module_files` (no `mod.rs`).
  - `clippy.toml` sets `allow-unwrap-in-tests`, `allow-expect-in-tests`, `allow-panic-in-tests` and
    `allow-indexing-slicing-in-tests` to `true`.
  - A new pinned toolchain (O-76) is checked against this set; a renamed or removed lint is replaced
    in the same change.
- CI builds and tests `full`, `headless` and `minimal` in separate Cargo invocations
  (ADR-0007) to expose unintended dependencies on optional components. It also builds
  layers 0–2 for `wasm32-unknown-unknown` (§3.1, 07 §2.2).
- At M6, test both directions against a compatible Depot service with fresh synthetic data in
  the desktop and installable headless builds. Cover concurrent edits, revocation, loss of a
  reply, an interrupted file transfer, restart and restore. With Depot slow or unavailable,
  verify that local work and the Virtual layout remain usable and the emergency-stop suite still
  passes. Repeat the M2 and M6
  checks at M9. Missing or failed results block 1.0 (R-COL-12, R-COL-13).
- The emergency-stop fault-injection suite runs on every change against the fake backend, from M4
  also against the Virtual layout and from M5 against the emulated peers of the Z21 and JMRI
  backends (R-SAFE-11, ADR-0011, ADR-0031, ADR-0067), including a simulation model that misses its
  deadline (§5.3). On hosted runners it checks a CI-specific bound with repeated runs and a
  percentile, both fixed with the suite.
  The latency budget itself, an upper bound of 50 ms set by @greluc (O-45), is checked on the
  reference hardware (O-52) before every release.
- UI tests check the accessibility tree of every view: names, roles, states and focus order
  (R-UI-27, ADR-0012).
- Conformance tests of every writer against its edition in the format register (§6.1), with an
  independent validator: veraPDF's CLI image `verapdf/cli`, pinned by digest on the Linux runner,
  checks every bundled PDF document kind against the PDF/A-4 profile it claims and PDF/UA-2 and
  WTPDF at both levels on every pull request that changes `export-print` or a document kind
  (ADR-0034, O-39); JSON Schema validation for every JSON file; tests that the export check
  finds each kind of finding and that no PDF is written while one is open (R-IO-13, R-IO-14,
  ADR-0013).
- The format guard of ADR-0016 rule 3, from the first persisted format in M0b: a version in a
  release tag is frozen, and the schema generated from the code must equal the schema in
  `docs/spec/`. Each release publishes the specifications and schemas on the repository's GitHub
  Pages site at `https://spurwerk.org/` under versioned paths (rule 4, ADR-0017).
- The repository uses the SHA-256 object format (ADR-0016 rule 9). `actions/checkout` detects it
  itself since v6.0.3. CI uses v7.0.1, pinned by full commit SHA; a test workflow confirmed on
  2026-12-20 the checkout on every runner label of O-68 and in the Rocky Linux 10 container,
  gitleaks and signed tags, and the DCO and CLA check read this repository on 2026-12-23 (O-63).
  A job in a container adds the workspace to Git's `safe.directory` before its first Git command,
  because the container runs as root and the workspace belongs to the runner user. Corrected
  2026-12-08: this item said that `actions/checkout` v7.0.1 has no object-format input and
  therefore needs verifying.
- Fuzz targets for every parser of untrusted input (ADR-0018, O-15): `cargo-fuzz` with libFuzzer on
  the pinned stable toolchain with `--sanitizer none`, in the separate workspace `fuzz/`, on Linux
  x86-64. A PR that touches a parser or `fuzz/` builds every target and runs each affected target
  for 60 s, and a crash or a failed build blocks the merge; a scheduled daily job runs every target
  for 3,600 s from the corpus in the Actions cache. A crash input of the daily job is uploaded only
  encrypted to @greluc's OpenPGP key, which lies in `fuzz/` and which the job compares with the
  fingerprint in `fuzz.yml`. `cargo xtask fuzz list` names the affected targets from the folders that
  `fuzz/Cargo.toml` gives for each. Memory errors in C code such as `libzstd` go unseen unless
  they crash; zstd is fuzzed upstream in OSS-Fuzz.
- The user guide (ADR-0019, O-47): mdBook builds `docs/user/` in English and German, the German from
  its PO file. A change of the guide or its theme is checked with the Nu Html Checker and axe-core
  in a headless browser, for network requests and for broken links and anchors, and a missing or
  fuzzy German entry fails the build. Check keyboard navigation with forced colours enabled.
  `cargo xtask guide build` does all of it but the first two, which the job `guide` of `check.yml`
  adds with `cargo xtask guide check` ([`docs/user/README.md`](../user/README.md)).
  Each release publishes the guide under a versioned path on the Pages site.
- The website (ADR-0016 rule 4, [`docs/site/`](../site/README.md)): the release workflow builds a signed
  part with the guide, specifications and schemas of the version. `site.yml` checks the signature of
  every release's part, puts them together with `cargo xtask site build` and publishes the result. A
  file that a stable release published under a version stays as it is, and a changed schema fails the
  build. Every pull request builds the site with an invented publisher and checks it like the guide.- Benchmarks for every performance target measured on the reference hardware, each from the
  milestone that builds its function: cold and warm start (R-NF-3) from M0b, the plan canvas
  (R-NF-1) from M1a, the electrical analysis (R-NF-10) from M3, the runtime reaction (R-NF-20) from
  M4 and the 3D view (R-NF-21) from M8a, on large synthetic layouts (A3), and the camera view
  (R-NF-24) from M5 against emulated cameras. @greluc runs them on the
  reference hardware (O-52) per milestone and before every release, three runs of each in the
  reference profile, and the recorded result goes into the repository; no self-hosted runner
  serves the public repository (O-68). Every run meets its target, which is an absolute gate. A
  median of the three runs more than 10 % worse than the last recorded result is a regression and
  fails; an intended slowdown passes only with @greluc's yes, recorded with the result, which then
  becomes the baseline (decided 2026-12-19, O-52). The stopping accuracy of R-NF-19 is a
  deterministic test in CI on the virtual layout, with every reaction of the runtime delayed by the
  maximum of R-NF-20.
- CI builds and tests natively on each platform and architecture of the desktop variant (Windows and
  Linux on x86-64 and arm64, macOS on Apple Silicon), every package format included (on Linux the
  Flatpak, the AppImage, the desktop DEB package and the RPM package, O-58), with the install,
  update, uninstall, leftover, backup and restore checks of §8.1, and, once the server variant
  exists, its packages for Linux x86-64 and arm64 with their smoke tests (§8, ADR-0014, ADR-0015).
  The release workflow also runs on a pull request that touches it, its scripts or the packaging
  sources, as a dry run that builds, checks and assembles the packages without signing,
  attestations, the VirusTotal scan or publishing (ADR-0043 rule 7).
  Containers of Debian 13 and Rocky Linux 10 run the package checks for the releases that no hosted
  runner offers (03 §4.17). The runners are GitHub's hosted standard runners under fixed labels,
  never a `-latest` label: `windows-2025`, `windows-11-arm`, `ubuntu-26.04`, `ubuntu-26.04-arm` and
  `macos-26` (O-68). The Ubuntu 26.04 runners have glibc 2.43, so the Linux programs are built in a
  Rocky Linux 10 container with glibc 2.39 (ADR-0014 rule 3, O-40); the tests also run on the hosts.
- The desktop packages are built with pinned tools (ADR-0035 rules 2 to 5): WiX Toolset 7 as a .NET
  tool at an exact version, with `-acceptEula wix7` after @greluc's acceptance of the OSMF EULA;
  `hdiutil`; `dpkg-deb` in a Debian 13 container pinned by digest; `rpmbuild` in the Rocky Linux 10
  container, with `desktop-file-validate` and `appstream-util` from its own repositories and
  `rpmlint` from EPEL 10 in a job of its own (ADR-0037, O-98); `flatpak-builder` from Flathub's
  `org.flatpak.Builder`, pinned by commit;
  `appimagetool` 1.9.1, pinned by digest. `cargo xtask` writes the portable ZIP and the macOS app
  bundle and sets the MSI's values that WiX would draw at random or from the clock. CI validates
  every MSI with `wix msi validate`. Built so far: `cargo xtask package portable` builds both
  Windows programs, refuses one that imports a C runtime, and packs them with the user guide, the
  marker, the licences and the notices of every linked crate; every file in it carries the same time.
  `cargo xtask package try <file>` unpacks it, starts both programs with the user's folders
  redirected and fails when they write anything but `spurwerk-data`. It accepts the shader caches of
  graphics drivers, which no program can prevent (ADR-0015, consequences). `cargo xtask package deb`
  builds both Linux programs and lays out the DEB package with fixed permissions; `dpkg-deb` packs
  it with `SOURCE_DATE_EPOCH` and one thread. The release workflow then installs, starts, updates
  and removes it on Debian 13 and Ubuntu 26.04. `cargo xtask package appimage` lays out the same files
  without the headless program, and the release workflow packs them with `appimagetool` and the
  pinned runtime, whose digest and signature it checks. It then starts the AppImage without FUSE,
  mounted and as the portable version, and opens the user guide out of it. `cargo xtask package
  flatpak` lays out the Flatpak with both programs; `flatpak-builder` packs it. `OSTree` writes the
  current time into the bundle (its source, read on 2026-12-25), so `cargo xtask package seal-flatpak`
  replaces it with that of the source. Pre-releases have the branch `beta`, releases `stable`. The
  release workflow checks the permissions, opens the window under X11 and Wayland, reads it through
  the accessibility bus, opens the user guide in a browser on the host, saves a Project through the
  portal, updates and removes it. `cargo xtask package rpm`
  collects the source of the RPM package and fills in its spec file. The RPM guide links to the
  Noto and Tabler texts under `/usr/share/licenses/spurwerk`. Both ship as `%license` files
  even when the installer omits documentation. `rpmbuild` packs the files. On Rocky Linux 10
  the workflow checks both installation modes and the guide links, compares the programs with
  those of the DEB package, opens the window under X11 and Wayland, updates and removes the package.
  `rpmlint` checks the binary and the source RPM. It
  fails on every message that `packaging/linux/rpmlint.toml` does not accept. All four
  Linux packages carry the AppStream file with the version and the date of the package (ADR-0065);
  `appstream-util` checks it in `%check` of the RPM package. The spec file follows Fedora's guidelines at commit `b23ee7d641` and EPEL's at `e7f0bf8af2`,
  read on 2026-12-25. `cargo xtask package msi` builds the installer for Windows with WiX 7.0.1 and
  validates it. A pre-release `1.0.0-alpha.N`, `-beta.N` or `-rc.N` has the `ProductVersion` `0.1.N`,
  `0.2.N` or `0.3.N`; a release has its own three numbers, and no other pre-release has one yet. After
  WiX the command replaces what depends on the clock or on chance: the times in the cabinet, the
  summary information and the container, and the PackageCode, which it derives from the content; two
  local builds on 2026-12-25 were identical. The release workflow then installs, repairs, updates and
  removes the installer on hosted runners for x64 and arm64, through its dialogs as well
  (ADR-0043 rule 7). `.spwk` waits for IANA (ADR-0038). The dialogs are in English. `cargo xtask package
  macos-app` draws the app icon from its master, lets `iconutil` pack it, lets `codesign` sign the
  app bundle and writes it into a ZIP archive. Both builds use Xcode 26.3, the newest version that
  the images `macos-26` and `macos-15` share (read on 2026-12-25). `codesign` belongs to macOS and
  not to Xcode; its default page size is 16 KiB on macOS 26 and 4 KiB on macOS 15, so the command
  names 16 KiB (added 2026-12-26). The release workflow checks the signature and starts the app
  where it was unpacked and from the Applications folder. What the packages hold besides the
  programs lies in `packaging/`. The programs carry no symbols, so that every Linux package ships the same bytes
  (ADR-0037 rule 2).
- CI uses Actions pinned by full commit SHA; release builds only from signed tags `v<version>`,
  which only @greluc creates (O-70). Every package carries a CycloneDX 1.7 SBOM of its own in JSON,
  made with `cargo-cyclonedx` for its program and completed by `cargo xtask sbom` with the parts of
  the package that Cargo does not know, and a Sigstore bundle for every shipped file, every SBOM,
  `SHA256SUMS.txt` and `SHA3-512SUMS.txt` (R-SEC-6, O-46, ADR-0035 rule 6). Cosign signs with the
  release key, which only the signing job of the protected `release` environment sees, and logs
  into Rekor v2 through the signing configuration from Sigstore's TUF repository; the tool versions
  are verified at the source in M0. CI checks that release builds are reproducible with a second
  build on another hosted image of the same architecture; Windows arm64 has one image, where a
  second job builds (R-SEC-12, O-51, O-68). The second build shares no cache or artefact with the
  first and varies build path, user, locale, time zone and umask; every shipped file must match
  bit for bit on every platform, a mismatch stops the release, and diffoscope explains it. Docker
  Buildx's default provenance attestations are turned off. `cargo xtask compare <first> <second>`
  compares two folders of packages and names each that differs, with the file inside a ZIP. On Windows
  both builds load the MSVC toolset 14.44 and the Windows SDK 10.0.26100.0, because the hosted images
  bring different versions of Visual Studio, and link with `/Brepro`, which takes the time and the ID
  in the header of a program from its content (checked 2026-12-23: two builds of the portable version
  in different folders and Cargo homes gave identical files; without the option only those header
  fields differed). The supply-chain tool set is minimal
  (O-12): `cargo-deny`, no `cargo-vet`, no vendoring; attestations only through `actions/attest`,
  as below.
- The release workflow follows p4kx's (ADR-0035 rule 6). Its jobs have least privilege: only the
  publishing job writes to the repository, and only the attestation job has `id-token: write` and
  `attestations: write`. Checkouts keep no credentials, a run first checks the tag against
  `v<version>`, and release builds use no cache. On release tags only:
  - `actions/attest` makes a provenance attestation for every package and attests each package's
    SBOM as a signed predicate, logged in Sigstore's public Rekor log with the workflow's identity;
  - every native package is uploaded to VirusTotal through its public API, with the key a secret
    of the `release` environment; no result, missing result or failed upload stops the release;
  - the release notes carry the changelog section, the legal notice, the scan table, how to open
    the app without operating-system code signing (O-11) and the commands that verify the Cosign
    bundles, the checksum files and the attestations; the full notes are kept as an artefact.

  Built on 2026-12-25: `cargo xtask sbom` takes the paths of the building computer out of what
  `cargo-cyclonedx` writes, joins the programs of a package with the parts of
  `packaging/components.json`, and derives the serial number from the content, so that both builds
  give the same file. A dry run on a pull request writes the SBOMs twice, checks them against the
  published schema and writes the release notes. The scan, the signatures, the attestations and the
  draft of the release run on tags only, so the first pre-release proves them. The publishing job
  leaves a draft, which @greluc publishes after the checklist
  ([runbook](../runbook/release.md)).

  GitHub's attestation service, Sigstore and VirusTotal are destinations of CI, not of the app
  (§9.3).
- Checks on every pull request: the DCO sign-off and a signature of CLA 1.1 or later in the roster
  (O-56) through `cargo xtask contributions`, which uses only the `git` program (O-71); secret
  scanning with
  the gitleaks program in a fixed version with a checked checksum, plus GitHub's secret scanning
  with push protection; workflow linting with actionlint and zizmor. The gitleaks Action is not
  used, because it needs a licence key for organisations. GitHub's secret scanning and push
  protection are on since 2026-12-20; GitHub refuses its generic patterns, which cover private
  keys, for this repository, so gitleaks is the check that finds those (O-63).

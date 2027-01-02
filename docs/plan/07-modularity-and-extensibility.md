# Modularity and extensibility

> **Doc type:** Living spec — binding (ADR-0007 and ADR-0008, accepted). Last reviewed: 2026-12-25.

How Spurwerk is cut into replaceable parts and how it is extended: by the project with new
built-in components, by users and the community without programming through packages of data, and
by code from outside the app through extensions, whose system is specified in
[08](08-extension-system.md). The crate map is in [04](04-architecture.md) §3, the requirements
are R-EXT-* in [03](03-requirements.md), the decisions are
[ADR-0002](../adr/0002-crates-by-bounded-context-in-layers.md),
[ADR-0003](../adr/0003-hardware-abstraction-with-backends.md),
[ADR-0006](../adr/0006-ui-languages-as-fluent-language-packs.md),
[ADR-0007](../adr/0007-components-behind-extension-points.md) and
[ADR-0008](../adr/0008-packages-and-sandboxed-extensions.md). Open decisions are in the
[register](../open-points.md).

## 1. Goals and terms

### 1.1 Ways to extend

| Way | Who | What | Runs as | From |
|---|---|---|---|---|
| **Built-in component** | Project contributors | A Hardware backend, importer, exporter, check rule, assistant, simulation model, workspace or other UI contribution | A Rust crate compiled into the app, behind an extension point (§3) | M0 |
| **Package** of data | Users and the community, without programming | Track libraries, accessory libraries, structures, vehicle types, signal systems, rule tables, decoder definitions, templates, language packs, themes (§4) | Data read by parsers with limits; never code | Language packs M0, all kinds M8 |
| **Extension** in code | Authors and developers | New functions in every activity, own data on any object, new object kinds, services for other extensions (08 §3, §4) | Sandboxed code with the capabilities the user granted | Stage 1 and user scripts in M8c, further kinds after 1.0 (O-32) |
| **Companion program** | Developers | Anything a sandbox cannot do, as a separate program in any language (08 §12) | Its own process, connected through the integration API | After 1.0 (O-33) |

Corrected 2026-12-21. Spurwerk Depot requires a first-party adapter on desktop and headless before 1.0 (O-86,
R-COL-11 to R-COL-13). [ADR-0029](../adr/0029-spurwerk-depot-inventory-interface.md)
requires a built-in adapter. Its internal port is closed to extensions. The separate Depot service receives no
extension capabilities or access to the integration API for companion programs (O-33).

The terms are in [`GLOSSARY.md`](../../GLOSSARY.md): **Component**, **Extension point**, **Package**,
**Extension**, **Capability**. "Module" means a layout module (R-TRK-11); parts of the software are
crates, components or extensions.

### 1.2 Principles

1. **One way in per kind of function.** Every kind of pluggable function has exactly one extension
   point. Built-in components and extensions implement the same port and carry the same kind of
   descriptor, so the UI treats them alike and never names a concrete implementation.
2. **Explicit composition.** The binary composes the application from its components at start;
   there is no global service registry, no registration at link time and no dependency-injection
   container ([`AGENTS.md`](../../AGENTS.md), "Tech stack").
3. **Contracts instead of trust.** Every extension point has a contract test suite; an
   implementation, built in or not, is accepted only when it passes.
4. **Least privilege.** A data package holds no code. An extension sees and does only what the
   capabilities the user granted allow.
5. **Durable Projects.** A Project opens without the packages and extensions that contributed to
   it, and never contains code.
6. **Safety first.** No component outside the safety core and no extension can bypass the
   interlocking, delay or release an emergency stop, switch track power on or disguise a safety
   control (R-SAFE-*). The emergency stop runs on a path of its own that nothing can impede
   (R-SAFE-8, ADR-0011).

## 2. Components

### 2.1 What a component is

A component is a part of the application that the user sees and switches as a whole: a workspace,
an optional service (the `server`, the 3D view), a hardware backend, an importer, an exporter, a
set of check rules, an assistant, or an installed extension. It is built from one or more crates
(04 §3). Every component has a **descriptor**:

- a stable ID (a newtype, never a free string in code) and a version;
- its name and description as message IDs (ADR-0006);
- its extension point, which tells the UI what it offers: file types for importers and exporters,
  capability descriptors for backends (ADR-0003), a parameter form for assistants (08 §8);
- its origin (built in, or an extension with its package ID), licence and, for extensions, the
  capabilities granted;
- its settings as a declarative form, so the settings dialog is generated, not written per
  component.

A descriptor is readable without constructing its component, so the component list shows the
components that are off (R-EXT-4).

The safety core (operation runtime, interlocking, the emergency-stop path with the
`emergency-stop` crate of ADR-0011) and the domain model are not components: they are always
present and cannot be switched off.

### 2.2 Crate metadata and the architecture test

Every crate declares its layer (0 to 4) and its kind in its manifest under
`[package.metadata.spwk]`. Kinds: `kernel`, `domain`, `port`, `engine`, `adapter`, `ui`, `app`,
`support`, `extension-host`, `protocol` (Spurwerk Link, ADR-0026), and the
**implementation kinds**, one per family of extension points: `backend` (the virtual layout is
one in layer 2), `connection`, `storage`, `platform`, `importer`, `exporter`, `assistant` and
`client-protocol`. The Depot adapter has its own implementation kind, `depot`, under the
same dependency rules. A crate that implements an importer and an exporter of one format,
such as `interchange-omrif`, declares both. The `xtask` architecture test reads the metadata
from `cargo metadata`, so a new crate needs its metadata, not a change to the test:

| Rule | Checked from |
|---|---|
| Dependencies point to the same or a lower layer; no cycles | layer |
| No crate of an implementation kind depends on another crate of an implementation kind; it receives what it needs through ports, by constructor | kind |
| Only `app`, and crates of kind `support` in tests (`testkit` with the virtual layout), depend on crates of an implementation kind and on `extension-host`; every other crate depends on ports | kind |
| Layers 0 to 2 build for `wasm32-unknown-unknown` and use no platform API (04 §3.1) | layer; CI build |
| A crate of kind `protocol` depends on no other crate of the workspace and builds without `std`; only crates of kind `backend`, `connection` and `support` and the fuzz targets depend on it (04 §3.1) | kind; CI build |
| A crate without metadata, or with an unknown layer or kind, fails | metadata |

A dependency that only a crate's tests use follows the same rules, with one exception: tests of
every layer may use a crate of kind `support`, which itself stands in layer 4. Cycles are looked
for among the other dependencies, because the contract suites of `testkit` depend on the ports
whose implementations use them in their tests. That layers 0 to 2 name no file-system, network,
process, environment, thread or clock interface of the standard library is checked in their source
text, as `std` compiles for `wasm32-unknown-unknown` with functions that fail when called.

### 2.3 Composition

At start, `app` builds one value that holds, per extension point, the descriptor and the
constructor of every component in the build and the implementations that are enabled. It passes
each part by constructor to the component that uses it, and a changed list over that component's
channel when the user switches a component (§2.4): importers, exporters and assistants to the UI,
check rules to `plan-check`, backends to the runtime, rule
conditions and actions to `rules`, simulation models to `virtual-layout`, client protocols to
`server`, the stores to the model thread (04 §5.4), and to `packages` the reader of each package
kind (§4.2) through the installed-content port of `ports-storage`. `extension-host` is the reader
of extension packages and adds installed extensions to the same lists as adapters of the same
ports. The arrows below show what is passed; none is a dependency between the crates it joins.

```mermaid
flowchart LR
    APP["app<br/>(composition root)"] -- "backends" --> RT["runtime"]
    APP -- "importers, exporters,<br/>assistants" --> UI["ui"]
    APP -- "Depot port" --> DEPOT["Desktop or headless<br/>inventory workflow"]
    APP -- "check rules" --> PC["plan-check"]
    APP -- "conditions, actions" --> RU["rules"]
    APP -- "simulation models" --> VL["virtual-layout"]
    APP -- "client protocols" --> SRV["server"]
    APP -- "stores" --> MT["model thread"]
    APP -- "readers, through the<br/>installed-content port" --> PK["packages"]
    EH["extension-host"] -- "extensions as<br/>port adapters" --> APP
```

- A component is constructed only when it is enabled; a backend only when a configured
  connection uses it.
- A component that fails at construction is reported in the component list with its reason and
  left out; the app starts without it (startup self-test, 04 §3.6).
- Components shut down in the reverse order of construction. While track power is on or unknown
  at a backend other than the virtual layout, quitting the app asks once and triggers the
  emergency stop first (R-SAFE-13, ADR-0011 rule 11); then it waits for the running calls as
  switching off does (§2.4), and the emergency-stop latch and lanes end last.

### 2.4 Switching components on and off

- **At build time:** `app` has one Cargo feature per optional component. Three named sets are built
  in CI:
  - `full`, the default: every component;
  - `headless`, the headless build: every build without a crate of kind `ui`, and without
    `extension-host` until the design of the server variant (R-NF-9) decides whether extensions
    run there. Before 1.0 it holds the model thread with `format-project`, `store-collection`,
    `store-catalogue`, `store-settings` and `store-secrets`; `platform-native`, `data-root` and
    `backup`; `l10n`; the Depot adapter and the console endpoint of the headless Depot workflow
    (ADR-0029 rule 13); no backend and no `server`. After 1.0 the server variant adds the
    backends with `transport` and `server` with its client protocols (R-NF-9, R-NF-12,
    ADR-0025). Before 1.0 the headless build ships as `spurwerk-headless` in every desktop
    package except the AppImage (ADR-0014 rule 1);
  - `minimal`: the Plan workspace with `ui`, `ui-kit` and `ui-canvas`, `format-project`,
    `store-settings`, `platform-native`, `data-root`, `l10n` and `theme`, and from M4 the Virtual
    layout.

  The domain model and the safety core (§2.1) are in every set. The `minimal` build proves that
  every other component is optional. The built-in check rules, event-rule conditions and actions
  and simulation models stay in the engines that hold their ports (`plan-check`, `rules`,
  `vehicle-dynamics`) and are in every set; only crates of an implementation kind are optional at
  build time, and those sets are switched at run time. A browser build (R-NF-11) later selects the
  components that have browser implementations of their ports.
- **Spurwerk Depot:** `full` and `headless` include the same adapter from M2. `minimal` omits it.
  The user enables it explicitly in the settings before pairing. Switching it off sends no
  further request: requests in flight end with their reply or their timeout, as for every
  component below, and approved pending edits stay for review. Both workflows apply the same
  permission checks and model commands (04 §§4.5, 5.1). The headless workflow needs no `ui` crate
  or client protocol of `server`.
- **At run time:** the component list in the settings switches every optional component on or
  off, the sets of built-in check rules, conditions and actions and simulation models among them,
  and the switch takes effect at once (ADR-0007 rule 7). A component that is off starts no thread,
  opens no connection and shows no UI. Hiding workspaces is the base of the beginner profile
  (R-UI-13).
  - A component being switched off takes no new call and goes off once its running calls end. The
    list shows it as being switched off, with its running calls, each of which the user can
    cancel; a cancelled call applies nothing. Switching off never ends a call by force; the
    sandbox's limits still end an extension's call (R-EXT-9).
  - A backend whose connection is open is switched off only after the user disconnects it;
    disconnecting it while its track power is on or unknown asks once and triggers the emergency
    stop for the whole layout (R-SAFE-13).
  - An extension that directs trains loses them as its switch-off begins: the runtime stops the
    trains it directed at once (R-SAFE-7, 08 §9.3).
  - Quitting the app waits for running calls the same way, after the emergency stop of §2.3
    where track power is on. Apart from that trigger, none of this reaches the emergency-stop
    path or the safety core.
- The component list also shows installed packages and extensions with version, licence, origin,
  capabilities and state (R-EXT-4).

## 3. Extension points

### 3.1 The extension points

| Extension point | Port lives in | Built-in implementations (milestone) | Contract suite | Open to extensions |
|---|---|---|---|---|
| Hardware backend | `hal` (L1) | Virtual layout (M4); Z21, then JMRI (M5, ADR-0031, ADR-0067); Spurwerk Link (M5, ADR-0026); DCC-EX, BiDiB, self-built nodes over MQTT, LocoNet, Märklin, ECoS and R-HW-18 after 1.0 (ADR-0025) | Recorded traffic, emulated peers and the virtual layout; emergency stop through the priority lane, queued drive and track-power frames dropped and new ones refused after a stop, connection loss, capability descriptors; the same `BackendFixture` takes the backend through the fault-injection suite in `app` (04 §12) | Protocol drivers, after 1.0 and only after their own ADR (08 §9.3) |
| Connection | `ports-connection` (L1) | UDP and WebSocket in `transport` (M5), TLS for WebSocket where JMRI offers it (ADR-0046); `link-device-sim` in memory (M4); USB and TCP in `transport` (M5); serial and MQTT after 1.0; WebSerial and WebSocket in a browser build | Loopback with injected timeouts and drops; the priority write path delivers while the queue is full | No |
| Depot inventory exchange | `ports-interchange` (L1) | Dedicated outgoing HTTPS adapter (L3), search, read and link in M2, two-way creation and editing in M6 | Confirmed matches and partial mappings, field permissions, revocation, conflict handling, retries, recovery, cancellation and parser limits (04 §§6, 9.3, 12) | No |
| Importer | `ports-interchange` (L1) | XTrackCAD (M1, M2), CSV (M1), WinTrack (M1, M2), JMRI (M6), OMRIF and DXF (M8) | Sample files with expected results; the preview lists every unmatched piece (R-IO-17); limits; fuzz target | Yes |
| Exporter | `ports-interchange` (L1) | PDF, SVG, PNG, CSV (M1); DXF, STL, 3MF, glTF, OMRIF (M8) | Snapshot tests; no user names, host names or local paths (R-SEC-3); third-party entries only as references in files that carry definitions, their origin named in documents (04 §2, O-23) | Yes, including lists, reports and operating documents (08 §3) |
| Plan-check rule | `plan-check` (L2) | Radius and unconnected endpoints (M1a), grades per gauge, clearance and other plan checks (M2), dual-gauge grades and building checks (R-CHK-1a, R-CHK-14, M8a) | Synthetic layouts with known faults and boundary values for each gauge. Find every fault and no false positives. | Yes, including electrical analyses and timetable checks that report findings (08 §3) |
| Assistant | `ports-interchange` (L1); built-in ones in `assistant-*` (L2) | Helix, automatic connection, benchwork outline, pier ramps (M2); turnout designer, benchwork (M8) | The generated commands apply, and undo restores the state before | Yes, including timetable generators (08 §3) |
| Event-rule condition and action | `rules` (L2) | Built-in conditions, actions and timers (M7) | Rule scenarios on the virtual layout; a condition that answers late, fails or never answers (08 §9.3) | Yes: scripts (R-AUT-9), as actions and as conditions |
| Simulation model | `vehicle-dynamics` (L2) | Vehicle and decoder models in `vehicle-dynamics`, fault models in `virtual-layout` (M4) | Deterministic over replay for a seed and time step; within the deadline of the virtual layout's step; a missed deadline puts in the fallback model, which stops the train (04 §5.3) | Yes: vehicle, decoder, component and fault models (08 §4) |
| Client protocol | `server` (L3) | WiThrottle, Z21 app and WLANmaus, the web panel and the integration API (O-33), all after 1.0 (ADR-0025) | Recorded client sessions; pairing and rate limits; a stop message reaches the latch while the client floods the listener (04 §5.2) | No |
| Storage | `ports-storage` (L1) | Project format (M0), Collection store (M2, ADR-0023); the other stores of 04 §3.5 with the functions they serve | Round trip; migrations from every earlier version | No |
| Platform service | `ports-platform` (L1) | The file service with atomic save, the data root, workers and timers in `platform-native`, audio output in `audio`; browser versions later (04 §8) | Per target; an interrupted save leaves the previous file intact | No |
| UI contribution | `ports-component` (L1), rendered by `ui-kit` (L4) | The five workspaces, panels, inspector sections, canvas tools, control panel elements and throttle layouts | UI tests of critical flows; accessibility-tree tests (R-UI-27) | Through declared views and contributions (08 §8) |
| Data kind | The installed-content port in `ports-storage` (L1); the reader of each kind (L3) | The package kinds of §4.2 | Parser limits, fuzz target, schema version | As packages (§4) |

Corrected 2026-12-17: the grade check starts with track heights in M2, as scheduled in the
[roadmap](05-roadmap.md).

Every extension kind of 08 §3 names its extension point there. Object kinds and facets extend the
model (04 §4.6), services between extensions and script languages are mechanisms of the extension
interface (08 §5.4, §5.5), and companion programs use the integration API; none of them is an
extension point. The kinds marked there as "not yet" get one designed with the minor version of the
extension interface that brings them; version 1.0 holds stage 1 and user scripts only
([ADR-0059](../adr/0059-version-1-of-the-extension-interface.md) rule 1, corrected 2026-12-23).

### 3.2 Rules for every extension point

- A port is a trait, or a small set of traits, with its types in the lowest layer that can name
  them. No technology type (JSON DTO, SQL row, wire frame, egui type) crosses it (04 §3.1).
- Its descriptor tells the UI what an implementation offers, so adding an implementation needs no
  change to the UI.
- It has a contract test suite in `testkit`. Every implementation runs it in its own tests; an
  extension runs it through the development kit (08 §13). A new suite is a module
  `<port>_contract` of `testkit`, built like that of the file service: a fixture trait that gives
  the implementation under test and what the rules need to observe, one function per rule that
  returns a `Violation` naming the rule, and `check_<port>`, which runs every rule with a fresh
  fixture. The fake of the port passes the same suite, and a deliberately wrong implementation
  proves that the suite finds the fault.
- Adding or removing an implementation touches its own crate, the feature list and composition in
  `app`, and the documents that list implementations (the protocol notes in 02, the hardware
  compatibility list, the user guide), and nothing else.
- A port that extensions can implement changes only together with the extension interface version
  (08 §5.7). A port used only inside the workspace changes freely, with its implementations, in one
  commit.

## 4. Packages

### 4.1 The envelope

Everything distributable outside a release is a package: one ZIP file with the extension `.spwkpkg`,
holding a manifest `manifest.json` and its content (ADR-0024). The manifest holds:

- a stable package ID and a version (semantic versioning);
- the kinds of content it contains (§4.2);
- its licence as an SPDX expression, with the licence text in the package; a licence without an SPDX
  identifier, such as the DbCL of the article database, as a `LicenseRef` (ADR-0055 rule 11);
- its authors and a description;
- for third-party data, the origin, the copyright holders, every change with its date and where the
  source is offered (ADR-0020 rule 2);
- its requirements: the app versions, the format and schema versions of its data, and for an
  extension the extension interface versions (08 §5.7);
- dependencies on other packages, by ID and version range;
- for an extension, its declared contributions, the capabilities it needs and the languages of
  its texts (08 §5.1, §7).

ADR-0024 decides the format, the file extension, the signature scheme and the index format (O-29):
an index is signed with minisign and pins every package by its SHA-256 and size, and a package
itself carries no signature.

### 4.2 Kinds

| Kind | Content | Read by (used by) | From |
|---|---|---|---|
| Language | A language pack (ADR-0006) | `l10n` | M0 as a folder; M8 as a package |
| Theme | A theme pack with optional fonts and icon set (ADR-0010) | `theme` | M1 as a folder; M8 as a package |
| Track library | Track articles (R-LIB-1) | `store-catalogue` (`catalogue`) | M8 |
| Structures, vehicle types | Catalogue entries with their dimensions (R-LIB-7) | `store-catalogue` (`catalogue`) | M8 |
| Accessory library | Turnout motors, signals and accessory decoders (R-LIB-11) | `store-catalogue` (`catalogue`) | M8 |
| Signal system | Aspects, rules and speed meanings (R-CTL-8) | `store-catalogue` (`catalogue`, `control`) | M8 |
| Rule table | NEM, NMRA or own rules for the checks (R-CHK-9) | `store-catalogue` (`plan-check`) | M8 |
| Decoder definitions | Own definitions (R-DEC-1); third-party ones only from the project's index under ADR-0020 rule 2, JMRI's with an ADR of their own (O-23, O-60) | `store-catalogue` (`catalogue`) | M8 |
| Project template | A Project saved as a template (R-UI-11) | `format-project` (`project`) | M8 |
| Article database release | A release of the open article database (R-LIB-9) | `store-catalogue` (`catalogue`) | M8 |
| Operator style | Panel look of an interlocking type and the choice among the operating-rule sets built into `interlocking` (R-CTL-21) | `store-catalogue` (`ui-panel`, `interlocking`) | After 1.0 |
| Sound profile | Locomotive sounds for simulation (R-SIM-14) | `store-catalogue` (`virtual-layout`, `audio`) | After 1.0 |
| Extension | Code for the sandbox (08) | `extension-host` | M8c (O-32) |

`packages` hands each kind to its reader through the installed-content port (§2.3) and depends on
none of them. A data package holds no code: its formats contain no expressions beyond what the
reading crate evaluates itself (Fluent functions the app registers, rule tables as data). An
operator style selects one of the operating-rule sets built into `interlocking`; it cannot define
or change interlocking logic.

### 4.3 Install, update, remove

- A package is installed from a file the user chooses or from an index the user added (R-LIB-8,
  04 §9.3 D2), only on the user's action: never automatically, never at start, never from a
  Project file.
- Before installing, the app checks the manifest, licence, requirements and dependencies, and the
  package against its index (ADR-0024): a package from an index must match the size and SHA-256 that
  the index lists for it, and the index must carry a valid signature of its key and a version no
  lower than the last one accepted. A package from a file counts as verified when it matches an
  entry of an index the user added, and the app shows that index and the publisher; otherwise it is
  "unsigned": a data package installs after a warning, an extension only in developer mode or with
  the user's confirmation each time.
- Packages live in the data root, one folder per package ID and version. Several versions of
  a package may be installed; one is active.
- An update happens only on the user's request. One that needs further capabilities or another
  major extension interface version asks again. The previous version stays until the user
  removes it, so an update can be undone.
- When the user refreshes an index that revokes an installed version of a data package, the app shows
  the reason and offers the current version; the installed one stays until the user removes it
  (R-LIB-8, ADR-0053 rule 9). Revoked extensions are switched off (R-EXT-19).
- Removing a package deletes its files. Projects keep their embedded Catalogue snapshots (R-LIB-6)
  and their extension data (08 §9.2); the Catalogue keeps the version of an entry of third-party
  data from the package that a Project references (04 §2).
- Packages are untrusted input: archive limits and path rules of the Project file (ADR-0005), a
  parser with limits and a fuzz target per kind (R-SEC-2).

### 4.4 Packages and Projects

A Project embeds snapshots of the Catalogue entries it uses (04 §2), so it never depends on an
installed data package. A Project never contains code. Its manifest has one entry per part with
the part's name, schema version and owner: the core, or the package ID and version of an
extension, whose data lies in its own part `ext/<package-id>.json.zst` (04 §6, ADR-0005).
Opening a Project never installs or runs anything. For a missing extension the app says which one
is missing, keeps its part and shows its objects read-only (04 §4.6); the user installs the
extension from a source they choose.

### 4.5 Packages the app builds

The app builds packages from the user's own work: a track library, an accessory library, Structures
or vehicle types from the Catalogue editor, a Project template, a theme or a language pack. Every
Catalogue entry records its origin and licence (04 §2). Entries of third-party data, imported from
another tool such as XTrackCAD parameter files or JMRI decoder definitions or taken from a package
of third-party data, are left out of every package the app builds, the Catalogue snapshots of a
Project template included, and out of submissions to the article database (R-LIB-9, ADR-0020); the
app lists what it left out. A Project and every file that carries definitions keep only a
reference to such an entry (04 §2, O-23).

## 5. Extensions

Extensions are code from outside the app that implements the extension points marked "open to
extensions" in §3.1, adds facets and object kinds to the model (04 §4.6), offers services to other
extensions, and runs sandboxed with the capabilities the user granted. Companion programs reach
the app from outside through the integration API. Both are specified in
[08](08-extension-system.md): tiers, extension kinds per area, the interface, the sandbox,
capabilities, UI contributions, protection against failure and data corruption, IT security,
privacy, the development kit, the licence and the stages in which it comes.

## 6. Security and privacy

Packages are rows of the threat model (04 §9.1); extensions and companion programs are covered in
08 §9 to §12. For packages:

- Data packages are untrusted input with limits and fuzz targets, and hold no code.
- No package opens a network connection; downloads from an index are destination D2 of the
  data-flow inventory (04 §9.3), started by the user.
- A signed index shows who published a package; it does not make the content trustworthy, so the
  limits apply to the packages it lists as well.

## 7. When it comes

| Milestone | Modularity and extensibility |
|---|---|
| M0 | ADR-0007 accepted (2026-12-20); crate metadata and the architecture test that reads it; the `ports-*` crates with the first ports; component descriptors; the feature sets `full`, `headless` and `minimal` built in CI; contract-suite structure in `testkit` (R-EXT-1, R-EXT-2, R-EXT-3 at build time) |
| M1 | Importers, exporters and check rules registered as components behind their ports |
| M2 | Depot search, read and link with an explicit switch on desktop and headless, using the provider and verifier of ADR-0046 (R-COL-11, ADR-0029) |
| M5 | Backends as components with their contract suites; switching components at run time; the component list (R-EXT-3, R-EXT-4) |
| M6 | Accept creation, editing and recovery in both directions with Depot on the desktop and an installable headless build (R-COL-12, R-COL-13) |
| Before M7 | The sandbox spike (done, ADR-0058) and version 1 of the extension interface as a draft (done, ADR-0059); the event rules of M7 on the `rules` extension point |
| M8b | Package envelope, signed index and hashes (ADR-0024, R-EXT-5, R-LIB-8); the project's index with the data packages (O-30); data package kinds of §4.2; the user-guide chapter on packages (R-DOC-7) |
| M8c | The sandbox, stage 1 of the extension system and user scripts; extensions in package indexes (08 §15, O-30, O-32) |
| M9 | Repeat the Depot acceptance tests on both builds. A failure blocks 1.0 (R-COL-13). |
| After 1.0 | The further stages of the extension system (08 §15) |

## 8. Open points

O-10, O-29 to O-32, O-86 and O-87 are decided ([register](../open-points.md)).
Corrected 2026-12-17: O-33 fixes delivery after 1.0. The detailed design of the companion API
still needs review.

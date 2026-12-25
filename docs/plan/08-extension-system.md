# Extension system

> **Doc type:** Living spec — binding with ADR-0008, ADR-0057, ADR-0058 and ADR-0059; §12 proposed
> until ADR-0009 is accepted. Last reviewed: 2026-12-23.

The extension system lets authors and developers outside the project add functions to Spurwerk: what
other tools call plug-ins or add-ons. @greluc asked on 2026-12-07 for it to be as flexible as
possible, so that the app can be extended in every conceivable direction, while IT security, privacy
and protection against failure and data corruption stay guaranteed. The components and extension
points it builds on are in [07](07-modularity-and-extensibility.md), the requirements are R-EXT-*,
R-SEC-9, R-SEC-10 and R-SAFE-7 in [03](03-requirements.md), the decisions are
[ADR-0007](../adr/0007-components-behind-extension-points.md),
[ADR-0008](../adr/0008-packages-and-sandboxed-extensions.md),
[ADR-0009](../adr/0009-integration-api-for-companion-programs.md),
[ADR-0057](../adr/0057-extensions-as-webassembly-components-in-processes-of-their-own.md),
[ADR-0058](../adr/0058-monty-shipped-as-bytecode-and-extension-processes-on-a-local-socket.md) and
[ADR-0059](../adr/0059-version-1-of-the-extension-interface.md). The interface itself is specified
in [`docs/spec/extension/`](../spec/extension/1.0.0-draft.1/README.md). Terms are in
[`GLOSSARY.md`](../../GLOSSARY.md): an **Extension** is what other tools call a plug-in or add-on.

## 1. Goals and principles

### 1.1 Flexibility

- **Every activity can be extended:** planning, Catalogue, checks, electrical design, simulation,
  building, 3D, Collection, decoders, hardware, control, automation, operations, interchange and
  the user interface (§3).
- **The model can be extended**, not only the functions: extensions attach their own data to any
  object and define new kinds of objects (§4).
- **Extensions build on each other** through services (§5.4); **any programming language** that
  compiles for the sandbox can be used (§5.6), and script languages are themselves extensions
  (§5.5).
- **What a sandbox cannot do** goes to a companion program over the integration API (§12) or into
  the app itself as a built-in component; the GPL keeps every further path open (§2).

### 1.2 Safety

- **IT security:** code from outside runs isolated, with only the capabilities the user granted
  (§6, §7, §10).
- **Privacy:** an extension has no network and sees only the data its capabilities grant (§11).
- **Failure:** an extension can fail, hang or exhaust its limits without stopping the app, the
  operation runtime or an emergency stop (§9.1, §9.3).
- **Data integrity:** an extension cannot write a Project the app cannot read, and every change it
  makes can be undone or rolled back (§9.2).

### 1.3 Principles

1. **Safety wins.** Where flexibility and safety conflict, the safe design is taken and the need is
   served by a higher tier (§2), never by weakening the sandbox.
2. **The lowest tier that serves a need.** Data before code, sandboxed code before a companion
   program, a companion program before a change to the app.
3. **Same ports as the app.** Extensions implement the extension points that built-in components
   implement (ADR-0007); the interface grows by opening further extension points in minor versions
   (§5.7).
4. **Declared before run.** What an extension contributes and needs is in its manifest; the user
   sees it before any of its code runs (§5.1).
5. **The app owns the screen, the data and the hardware.** Extensions declare UI that the app
   renders, propose edits that the domain checks, and request actions that the runtime and the
   interlocking decide.

## 2. Tiers

| Tier | What it is | Runs | Can | Cannot | From |
|---|---|---|---|---|---|
| **Data package** | Data in a package (07 §4) | Read by the app's parsers | Add content: track libraries, signal systems, rule tables, templates, languages | Run code | M8b |
| **Extension** | Code in a package | In the sandbox, in a process of its own that the app starts (§6) | Everything the open extension points (§3) and its capabilities (§7) allow | Reach files, network, processes, other extensions' data, the screen or hardware directly | M8c for stage 1 and user scripts, further kinds after 1.0 (O-32) |
| **Companion program** | Any program in any language | In its own process, outside Spurwerk (§12) | Anything on the user's computer; towards Spurwerk only the integration API with its capabilities | Touch Spurwerk's memory, files or hardware directly | After 1.0 (O-33) |
| **Built-in component** | A Rust crate contributed to the project | Compiled into the app (07 §2) | The full internal ports, after review | – | Any milestone |
| **Fork** | A changed copy under GPL-3.0-or-later | – | Anything, under the licence | – | Always |

## 3. What can be extended

| Area | Extension kinds | Extension point (07 §3.1) | Example |
|---|---|---|---|
| Planning | Canvas tools from interaction primitives (§8); assistants that generate track; new object kinds (§4) | UI contribution; Assistant; object kinds extend the model (§4) | A yard-ladder generator; a tool that lays a FREMO module end |
| Catalogue | Catalogue importers; own attributes of Catalogue entries as facets | Importer; facets extend the model (§4) | An import of a manufacturer's published article list |
| Checks | Plan-check rules with findings and fixes; rule tables as data | Plan-check rule; rule tables are a Data kind | A club's module standard as a check |
| Electrical | Component models: terminals, switching per state, behaviour in simulation; analyses that report findings | Terminals and switching extend the model (§4); behaviour: Simulation model; analyses: Plan-check rule | A new auto-reverser or frog polariser |
| Simulation | Vehicle-dynamics models, decoder behaviour models, fault models, training scenarios (R-SIM-15) | Simulation model; training scenarios: not yet | The momentum curve of one decoder family |
| Building | Lists, reports and document templates; exporters; calculators | Exporter; document templates and calculators: not yet | A cable-loom list for a club's connector standard |
| Scenery and 3D | Asset packs as data; generators that return meshes | Asset packs are a Data kind; mesh generators: not yet | Procedural rock faces or fences |
| Collection | Own fields and item types as facets; reports; importers | Importer, Exporter; Collection fields and item types: not yet | Insurance report of a club's rolling stock |
| Decoders | Definitions as data; programming panes as declared forms; identification rules | Definitions are a Data kind; UI contribution; identification rules: not yet | Panes for a manufacturer's new sound decoder |
| Hardware | Device profiles for simulated hardware (R-SIM-12); protocol drivers only after their own ADR (§9.3) | Device profiles: not yet; protocol drivers: hardware backend | A simulated command station with the capabilities of a real one |
| Control | Control panel elements (symbol, states, actions); throttle layouts; signal systems and operator styles as data | UI contribution; signal systems and operator styles are Data kinds | A panel element for a level crossing |
| Automation | Event-rule conditions and actions; scripts (R-AUT-9); strategies for destination and staging choice | Event-rule condition and action, scripts through a script language (§5.5); strategies: not yet | A rule for an exhibition sequence |
| Operations | Car-forwarding rules, timetable generators and checks, operating documents | Generators: Assistant; checks: Plan-check rule; documents: Exporter; car-forwarding rules: not yet | A regular-interval timetable generator |
| Interchange | Importers and exporters for any format | Importer, Exporter | An export for a club's online module register |
| User interface | Panels, inspector sections, commands with menu entries and shortcut proposals, dashboards, status items, workspace layouts; themes as theme packs (ADR-0010) | UI contribution; themes are a Data kind | A dashboard of track occupancy for a show |
| Integration | Services for other extensions (§5.4); companion programs (§12) | None: services are a mechanism of the interface (§5.4), companion programs use the integration API (§12) | A shared library of module standards |

"Not yet" marks an extension kind that is not an extension point yet. Version 1.0 of the interface
holds the kinds of stage 1 (§15) and user scripts only; every other kind, and every extension point
marked "not yet", is designed with the later minor version that brings it (ADR-0059 rule 1) and then
added to 07 §3.1. Corrected 2026-12-23: this paragraph said that all of them are designed before M7.

Closed to extensions, because they carry safety or integrity: the emergency-stop path (R-SAFE-8,
ADR-0011), the interlocking's conflict and locking logic, track power and the safety limits
(R-SAFE-*), the Project format and its migrations, the sandbox and the capability checks
themselves.

## 4. Extending the model: facets and object kinds

How the model holds facets and extension objects is in 04 §4.6.

- **Facets.** An extension can attach its own typed data to any object of a Project (a Track
  piece, vehicle, block, signal, industry) by its stable ID. The data is declared in the manifest as
  a list of fields (number, length, angle, choice, text, date, reference to an object, and lists of
  these), stored in the extension's own part of the Project file (§9.2), edited through
  commands with undo and redo, removed with its object in the same command, and shown in the
  inspector through a form the app builds from the declaration.
- **Facets without their extension** stay unchanged in the Project. The inspector names the missing
  extension and says that data exists, without showing it. A copied object takes its facets along,
  and an undoable command removes all data of one extension from the Project (ADR-0059 rule 6).
- **Object kinds.** An extension can define new kinds of objects placed in the layout. Their
  geometry is made of the app's primitives (points, lines, arcs, Béziers, polygons, endpoints,
  terminals); their 2D symbol and 3D look are data in the package. They take part in selection,
  snapping, undo, layers, the inspector, printing and the 3D view like built-in objects.
- **Electrical component models.** An object kind can declare terminals and the connections
  between them per state as data, so the live topological analysis (04 §4.2) includes it without
  running extension code; its behaviour in simulation (when it switches) runs in the extension.
- **Simulation models.** Vehicle, decoder and fault models run on the simulation's fixed time step
  and are deterministic (§6), so replay stays exact (R-SIM-9). Each call has a deadline inside the
  Virtual layout's step; a model that misses it is replaced by a fallback model that stops the
  affected train, and the case is reported. The virtual layout's emergency-stop lane does not wait
  for the step (04 §5.3, ADR-0011).
- **Rules that keep the model sound.** The domain never interprets extension data except through
  the extension; core invariants (connections, topology, polarity) are checked by the domain; an
  extension cannot change the meaning of a built-in object, only add facets to it.

## 5. The extension interface

### 5.1 Manifest and declared contributions

Besides the package fields (07 §4.1) the manifest of an extension declares:

- the extension kinds it implements and the interface versions it supports (§5.7);
- its contributions: commands with names and shortcut proposals, menu places, panels, inspector
  sections, file types for import and export, documents, assistants, check rules with their reason
  codes and parameters, object kinds and facets with their fields, panel elements, services offered
  and services needed; the fields version 1.0 knows are in the
  [specification](../spec/extension/1.0.0-draft.1/README.md#3-manifest);
- the schemas of its Project part and its settings;
- the capabilities it needs (§7), its source language and its texts.

The app reads all of this without running the extension: menus, the component list and the
capability dialog show what an extension adds before any of its code runs. A shortcut proposal
never replaces an existing shortcut; the user decides (R-UI-3).

### 5.2 Activation and life cycle

- **Install, grant, enable:** on the user's action (07 §4.3); capabilities granted in plain
  language (§7).
- **Activate on demand:** an extension is instantiated when one of its contributions is first used
  or an event it subscribed to occurs (a Project opened, an operating session started), so
  installed extensions cost no start-up time (R-NF-3).
- **Instances hold no lasting state:** what must survive is written to its Project part or its
  settings through the app; an idle instance may be unloaded, which ends its process (§6).
- **Disable, update, remove, quarantine** end all its instances; its contributions disappear
  from the UI, its data stays (§9.2).

### 5.3 Reading, writing, events

- **Reading:** immutable snapshots of what its capabilities cover, in types of the interface's own
  and not in the Project format's JSON, with queries by ID, by layer, by region and along topology
  paths, in pages, so a large layout (A3) is not copied whole (ADR-0059 rule 3).
- **Writing:** the extension returns a list of edits; the app turns it into a command batch on the
  Project aggregate, which the domain checks, shows the preview, and applies it whole or not at all
  as one undo step named after the extension. The extension can ask beforehand whether a list would
  be accepted, and gets refusals with their reason (ADR-0059 rule 4).
- **Events:** subscriptions to Project changes by kind, runtime events, the simulation's time
  step and the fast clock, delivered in order. An extension that falls behind receives the latest
  state instead of an unbounded queue, and is told so.
- **Operation:** commands go through the runtime's public commands and the interlocking (§9.3).
  A stop request goes to the emergency-stop latch instead, on a channel of its own (§7).
  Version 1.0 knows events only as something a script waits for.
- **Time:** only from the `Clock` (simulation or real time); randomness only from a seeded source
  the app provides.

### 5.4 Services between extensions

An extension can offer a service: an interface of its own, versioned, declared in its manifest.
Another extension that declares it as a dependency can call it. Calls go through the app, from one
extension's process to the other's, never through shared memory, and run with the capabilities
**both** extensions hold, so a call never gives the caller more than it was granted. Dependency
cycles are refused at install. Services let the community build on each other, for example a library
of module standards that several check and tool extensions use.

### 5.5 Script languages as extensions

An interpreter that compiles for the sandbox is itself an extension of kind "script language". A
user script is a small package that depends on it and gets its own capability grant; the
interpreter runs it with the capabilities both hold (§5.4). New script languages therefore need no
new code in the app, and R-AUT-9 is not tied to one language. Every user script runs in a process
of its own together with the interpreter (§6).

**The script language shipped with the app is a documented subset of Python 3** (ADR-0057 rule 9):
the part that both Monty and CPython run, so that the interpreter can change without breaking
scripts. The app ships Monty, compiled beforehand to the engine's bytecode, so a script starts in about
a tenth of a second; compiling it at every start took 6 to 16 s (ADR-0058, provisional values).

- **A script is a procedure** that runs from top to bottom and waits in calls. The user or an event
  rule starts it. A script can also answer a condition of an event rule (§9.3).
- The subset includes functions, closures, comprehensions, generators, classes with single
  inheritance, exceptions, `match`, dataclasses, dictionaries in insertion order, and a listed part of
  the standard library, among it `math`, `json`, `statistics`, `re`, `datetime` and `decimal`.
- It leaves out what one of the two lacks or what breaks determinism, among it exception classes of
  the script's own, `enum`, `async with` and `async for`, threads, files, the network, `exec` and
  `eval`. Time, waiting, random numbers and everything of the layout come only from the app's own
  module `spurwerk`, not from `time`, `random` or `datetime.now()`.
- A checker of ours refuses anything outside the subset before the script runs and names the line. It
  runs in the sandbox as part of the script language, because it parses a text from someone else. A
  conformance suite runs on both interpreters in CI. Error texts, tracebacks and the `repr` of an
  object are not part of the promise.
- The exact list and the differences between the two interpreters are in the
  [specification](../spec/extension/1.0.0-draft.1/python/README.md). Generators need a stable release
  of Monty 1.8, which did not exist on 2026-12-23; its beta 1.8.0-beta.4 ran them in the sandbox
  spike, where Monty and CPython agreed on 23 of 26 scripts and CPython trapped on the other three.
- **Interpreters by others** are possible from version 1.0. They are compiled at every start, which
  takes seconds.
- Scripts written for JMRI do not run unchanged, because they call JMRI's Java classes; the user
  guide says so.

### 5.6 Interface description and programming languages

The interface is written once in **WIT**, the interface description of the WebAssembly Component
Model, and an extension is a component (ADR-0057 rule 7). The app's side is generated from it by
`wasmtime`, and an author's side by the tools of their language: Rust first, further languages as
their tools make components. The API reference is generated from the same description, with the
capability, the limits and the first minor version of every function.

- Calls are synchronous in both directions; WIT's asynchronous types are not used.
- An extension imports only the extension interface and the services it declared. The install check
  reads its imports and refuses any other, `wasi:` imports among them, by name.
- Read on 2026-12-23, the tools for Rust, JavaScript, Python and MoonBit can make components
  without `wasi:` imports; Go and C# cannot yet, and with C and C++ it depends on the parts of the C
  library used. Nobody has tried this with our interface.

### 5.7 Versioning

- The extension interface has a version `MAJOR.MINOR`. A minor version only adds: new extension
  points, functions an extension may ignore, cases of enums and variants with a declared fallback,
  and record fields with a declared default. A major version may change or remove.
- **Version 1.0 is a draft** until release 1.0 of the app and may change until then; pre-releases
  promise no compatibility (ADR-0059 rule 2).
- Each released version is a WIT package of its own that never changes again. The app offers an
  extension exactly the minor version it was built against and applies the fallbacks and defaults
  itself, so an extension never sees a case its version does not know (ADR-0057 rule 8).
- Every enum the app sends that may grow has a neutral case as its fallback, such as `other` or
  `unknown`. A case without a harmless fallback, such as a signal aspect an extension must not
  mistake for another, comes as a new function, not as a new case.
- An extension built against a newer minor version than the app's is accepted only if every type it
  uses is unchanged; otherwise it is refused at install, and the message names the app version it
  needs. Authors therefore build against the oldest minor version that has what they need.
- Fallbacks and defaults are lines of a fixed form in the comments of the WIT files, beside the
  capability and the first version of an item (ADR-0059 rule 15), and part of the API reference. CI
  reads them with `wit-parser`, compares every new minor version with the one before it and fails if
  anything was removed or changed, or if a new case or field has neither.
- An app supports the current major version and, for one release after a new major version, the
  previous one, with deprecation warnings in developer mode. An extension for an unsupported major
  version is refused at install with a clear message, never loaded in part.
- An extension cannot ask at run time whether a function exists, because it always gets the version
  it was built against. Corrected 2026-12-23: this list said that it can, against ADR-0057 rule 8.

## 6. The sandbox

Extensions run on `wasmtime`, on a long-term release and with its Pulley interpreter, and every
active extension has a process of its own (ADR-0057). It meets these requirements:

- **Isolation:** no file system, network, processes, environment, threads or wall-clock time; the
  only way out is the interface of §5, gated by capabilities. The capability checks, the validation
  of results and the rate limits run in the app, never in the extension's process.
- **A process per extension:** the process parses, compiles and runs the code of one extension, or
  of one user script with its interpreter. A crash, a hang or a compilation that takes too long
  ends that process, never the app. The app gives it the code and the data the capabilities cover,
  reads its answers as untrusted input, and ends it with the app. The process is the app's own
  program in another role; a local socket with one connection for messages and one for stop requests
  alone joins the two, and the app turns away every other process that connects (ADR-0058).
- **No wall behind the sandbox:** the operating system does not restrict the process further. Code
  that breaks out of the WebAssembly sandbox has the rights of the user's account (ADR-0057 rule 5,
  §10.1).
- **Limits:** the file size before anything is parsed; memory, tables and handles per instance;
  operations and time per call; the bytes passed per call; a share of the worker pool per
  extension. Operations are counted deterministically; real time is a second limit beside them.
  Reaching a limit stops the call with a refusal, never the app; a call that ended in a trap costs
  the extension its process, which the app starts anew. Compiling has limits of its own: the size of
  a single function, the time, and the memory of the whole process. The values follow below.
- **Determinism:** the same inputs give the same outputs, including floating-point results, as
  verified for the engine; time from the `Clock`, randomness seeded by the app. An update of
  the engine may change how operations are counted, so authors are promised no number.
- **Language neutrality:** extensions in more than one programming language through the interface
  description of §5.6; script languages are extensions (§5.5).
- **Browser:** open. How extensions run in the browser version (R-NF-11, after 1.0) is decided with
  that version in an ADR of its own (ADR-0057 rule 11). Read on 2026-12-23: `wasmtime` has no
  supported browser build; the ways are that engine compiled to WebAssembly, the browser's own
  engine, which cannot count operations, or extensions that run on a server.
- **Compiled at every start:** an extension's code is compiled in its process each time, about a
  tenth of a second for a small one and many seconds for one that brings a language runtime. Only the
  interpreter the app ships is compiled beforehand (ADR-0058 rule 2).
- **Native code:** a row in the native-code register with @greluc's approval (04 §11), also for
  native code inside an interpreter that the project ships. Extensions of other people need none.
- **Assurance:** a fuzz target for the host interface and for the messages of the extension's
  process; an update of the engine that fixes a security flaw in a part the app builds is a security
  release.

**Values of the limits.** These are starting values, chosen on the provisional results of the sandbox
spike. The measurements of O-95 may change them until release 1.0; after that a minor version of the
interface may raise a limit and never lowers one (ADR-0059 rule 18).

| Limit | Value | Reason |
|---|---|---|
| Component file | 64 MiB | CPython's component has 19 MB |
| One function in it | 256 KiB | 134 kB took 0.9 s and 270 MiB to compile, 672 kB 4.3 s and 1.2 GiB |
| Compiling | 60 s, with progress shown | CPython took 18 to 22 s |
| Memory of the process | 1 GiB, compiling included | The size of a function limits most of it |
| Memory of an instance | 256 MiB | |
| Memory of a script's own data | 64 MiB | |
| Table entries of an instance | 100,000 | |
| Time of one call: check rule | 10 s | 20,000 pieces took up to 0.2 s |
| Time of one call: import, export, document, assistant, facet migration | 60 s; the user can cancel | |
| Time of one call: condition of an event rule | 100 ms, in a process started with the session | A typical driving rule took 5 to 7 ms |
| Script: computing between two waits | 5 s | Waiting does not count |
| Bytes in one call, either way | 16 MiB | |
| Objects in one page | 1,000 | |
| Events in one `wait-for-any` | 100 | |
| Findings of one check rule | 10,000 | |
| Edits in one list | 50,000 | |
| Facet of one object; all facets of one extension in a Project | 64 KiB; 16 MiB | |
| File written by one export | 1 GiB | |
| Commands to the runtime | 50 per second and extension; stops never count | |
| Lines in the log | 100 per second; the rest is dropped and counted | |

## 7. Capabilities and consent

An extension declares its capabilities; the user grants them at install, shown in plain language
and marked by risk, and can revoke them in the component list; revoking one disables the extension.
An update that needs more asks again (R-EXT-7).

| Capability | Allows | Risk shown |
|---|---|---|
| `project.read` | Read snapshots of the open Project and of the Catalogue entries it uses | Low |
| `project.edit.own` | Edit only its own facets and object kinds, through commands | Low |
| `project.edit` | Edit any object of the Project except the control configuration, through commands | Medium |
| `project.edit.control` | Edit blocks, signals, routes and addresses, through commands; a running session takes such an edit over only where no route is locked and no train is affected | High |
| `catalogue.read` | Read the Catalogue | Low |
| `catalogue.add` | Add own entries to the Catalogue (Catalogue importers, generators) | Medium |
| `collection.read` | Read the Collection, which holds personal data: prices, purchase records, photos, maintenance | Medium |
| `collection.edit` | Add or change Collection items, through commands | Medium |
| `file.import` | Receive the bytes of a file the user chose in the app's own dialog | Low |
| `file.export` | Hand bytes to the app, which writes them to a file the user chooses | Low |
| `runtime.observe` | Receive runtime events and state snapshots | Low |
| `runtime.command` | Send the runtime's public commands, each checked by the interlocking, only while the user has switched the extension on for the operating session (§9.3) | High |
| `simulation.model` | Provide models the virtual layout runs (vehicle, decoder, component, faults) | Low |
| `connection` | Exchange bytes over one connection the user configured for it; protocol drivers only, after their own ADR (§9.3) | High |

No capability gives: file paths, network access, the clipboard or the screen, the settings or data
of the app and of other extensions, secrets, drawing outside declared UI, switching track power
on, loosening a safety limit, or delaying or releasing an emergency stop. `runtime.command` allows
switching track power off. The install check compares the functions a component imports with the
declared capabilities and refuses it if one is missing. An extension's stop
request is an input of the emergency-stop latch on a channel of its own per extension: it can
trigger a stop, never release one, and it never passes the runtime (ADR-0011, 04 §5.2).

## 8. User interface

- **Declared, never drawn.** An extension declares views from the app's elements: forms with typed
  parameters (number with unit and range, length, angle, choice, address, a reference to a
  Catalogue entry, object, block or train), tables, trees, charts, text, images from its package,
  and overlays of geometry in layout coordinates. The app renders them with its widgets, the
  active theme, keyboard operation and screen-reader support, and never by colour alone (R-UI-3 to
  R-UI-5). Extensions name design tokens of the theme (ADR-0010) and set no colours, fonts or sizes
  of their own, so every extension follows the user's theme.
- **Canvas tools** are built from interaction primitives: pick a point, an object or an endpoint,
  drag a handle under constraints, and show the preview geometry the extension returns.
- **Places:** panels docked in workspaces, inspector sections, context-menu entries, commands in
  menus and the command palette, control panel elements, throttle layouts, dashboards, status items,
  and notifications with a rate limit.
- **Texts** are Fluent messages in its package under its package ID, with fallback to its source
  language; user language packs can override them (ADR-0006).
- **Reserved:** the emergency-stop and track-power controls keep their place, size and symbol, and
  no extension element may imitate them. Every extension element carries an origin mark, so the
  user always sees which extension shows it.

## 9. Protection against failure and data corruption

### 9.1 Isolation and limits

- An extension never runs on the UI thread or the runtime thread: planning calls run on the bounded
  worker pool (04 §5.1) and are cancelled when a newer edit overtakes them; operation calls run on
  an operation worker of their own per extension (§9.3, 04 §5.4).
- A trap, a limit reached or a hang ends the call, never the app; a watchdog ends a call that
  exceeds its time, and ends the extension's process when the call does not return.
- A process that ends on its own or is ended by the watchdog counts as a failure of its extension
  (§9.4). The app starts it again when the extension is next used.
- Everything an extension returns is validated before use: finite coordinates, sizes and counts
  within limits, existing message IDs, references to existing objects, data matching its declared
  schema.

### 9.2 Data integrity

- Extensions read immutable snapshots; they cannot change shared state.
- Every edit is a command batch that the domain checks against its invariants and applies whole or
  not at all; an extension cannot produce a Project the app cannot read.
- An extension's data lives in its own part of the Project file, `ext/<package-id>.json.zst`, with
  its own schema version in the part's manifest entry, which names the extension's package ID and
  version as the owner (04 §6, ADR-0005); every write is checked against its schema and size
  limits. The app never depends on extension data for
  its own invariants, so a damaged extension part never stops a Project from opening: the part is
  kept, the extension is switched off and the user is told (R-EXT-10).
- A migration of an extension's part runs on a copy; the original stays until the user saves the
  migrated Project, and the version before is kept: in the autosave ring (R-NF-7) when autosave is
  on, otherwise as a copy in the data root that the user can open.
- Saving stays atomic (ADR-0005); installed packages are checked against their hashes when an
  extension is activated, and a damaged one is switched off, never loaded in part.

### 9.3 Operation and hardware

- Extensions in operation run outside the runtime thread; the runtime receives their commands by
  channel, with a rate limit per extension. A slow or failing extension cannot delay the runtime,
  the interlocking or an emergency stop (R-SAFE-8 to R-SAFE-10, R-NF-2). Extensions follow the
  latch's published state: while a stop is latched, the runtime refuses their driving and
  track-power commands, and their operation calls are told the layout is stopped (04 §5.2).
- An extension with `runtime.command` acts only while the user has switched it on for the
  operating session, like the automation; switching it off, a failure or a limit reached makes the
  runtime stop the trains it was directing (R-SAFE-7).
- **Trains of a script.** A script takes a train over before it drives it and gives it back. The train
  then has the control mode **script** (04 §4.3): the runtime always stops it before a signal at
  danger or an occupied block. The user can take it back at any time, and the script's further
  commands for it are refused. A triggered emergency stop ends every script; after the release the
  user starts it again (ADR-0059 rule 9).
- **Conditions answered by a script.** The runtime asks and goes on without waiting. The answer
  arrives as an event, and the runtime checks the built-in conditions of the rule again before it
  acts. Without an answer within the limit of §6 the rule does not act, also where the condition is
  negated, and the app reports it (ADR-0059 rule 11).
- No extension switches track power on, loosens a safety limit, or delays or releases an emergency
  stop (R-SAFE-7). Every command goes through the interlocking. The emergency stop does not pass
  the extension host or the runtime at all: it has a path of its own (R-SAFE-8 to R-SAFE-11,
  ADR-0011).
- **Protocol drivers** would let the community reach the long tail of R-HW-18 and R-HW-19 without a
  release. Because the emergency stop and the safe state of that hardware then depend on code from
  outside the project, they are offered only after their own ADR and @greluc's approval, covering
  at least: the emergency stop through the driver with a deadline, after which the app closes the
  connection and reports; the `hal` contract suite passed before first use; and no driving until
  the user confirms the driver for their layout.

### 9.4 Recovery

- **Safe mode:** the app starts with every extension switched off on request, and offers to after
  an unclean shutdown.
- **Quarantine:** an extension that fails repeatedly (the number is a setting) is switched off
  until the user switches it on again, with the reason shown.
- **Roll back:** the previous version of an extension stays installed until the user removes it
  (07 §4.3); its edits can be undone, and earlier Project versions stay in the autosave ring when
  autosave is on (R-NF-7).
- **Diagnosis:** a local log per extension, and in developer mode a recording of the calls of a
  failing run that the user may attach to a bug report; nothing is sent by the app.

## 10. IT security

### 10.1 Threats and measures

| Threat | Measures |
|---|---|
| A malicious extension steals, damages or encrypts data | Sandbox without files and network (§6); no second wall if it breaks out of the sandbox (last paragraph of this section); capabilities (§7); edits only as undoable commands; the version before a migration kept (§9.2); signatures, review and revocation (§10.2) |
| A vulnerable extension is exploited through a crafted Project from someone else | Limits per call; extension data checked against its schema; the exploit stays inside the sandbox and its capabilities |
| One extension uses another to exceed its own rights (confused deputy) | Calls between extensions run with the capabilities both hold (§5.4) |
| Exhausting memory, time or the event stream | Limits per call and instance, back-pressure, quarantine (§9) |
| Disguising a safety control or another extension | Declared UI only; reserved controls; origin marks (§8) |
| A compromised index or package | The index's signature checked against the key the user added with it, and its version never lower than the last one accepted; every package checked against its SHA-256 and size in the index; publisher shown; revocation; keys handled as in ADR-0024 |
| A flaw in the sandbox engine | The engine on a long-term release, under the supply-chain rules and `cargo-deny` advisories; a process per extension, so a crash stays there; size limits before parsing; fuzz targets for the host interface and the process's messages; security releases |
| Forged bytecode in place of the bundled interpreter's, which the engine loads unchecked | Loaded only by one small crate, and only if its SHA-256 equals the one built into the app; no other way takes bytecode (ADR-0058 rule 3) |
| Another program connects to an extension's socket | A random name, a key for the one connection, and the process ID where the system reports it; every other connection is closed (ADR-0058 rule 6) |
| A companion program misuses the integration API | Off by default, loopback, pairing per program, capabilities per program, rate limits, TLS for the LAN (§12) |

What stays (ADR-0057 rule 5, decided by @greluc on 2026-12-23): a flaw in the engine that lets code
out of the sandbox gives it the rights of the user's account, because the operating system does not
restrict the extension's process. Such flaws are found: `wasmtime` 48.0.11 fixed two critical flaws
of its compiler on 2026-12-04 (GHSA-grwg-pjfq-cww7 and GHSA-wpp4-fx5c-2pjv). The user guide says so
and advises to install extensions only from publishers the user trusts.

### 10.2 Distribution and trust

- Every index is signed, and every package is pinned in its index by SHA-256 and size (ADR-0024);
  the app shows the publisher and the index the user added that lists the package. Unsigned
  extensions, which no such index lists, install only in developer mode or with a confirmation per
  install.
- Updates are never automatic. When the user refreshes an index, versions that the index has
  revoked are switched off with the reason shown; there is no background check (R-EXT-19).
- An index may distribute extensions as well as data packages; a download is always started by
  the user (O-30). The project runs one index (ADR-0016 rule 5), entered in the app and read only
  on the user's action, under this policy: source published, each build reproduced from it by the
  index, a review before listing, a licence compatible with GPL-3.0-or-later (O-31), and a
  revocation list.
- An index of a third party that the user adds may offer extensions too. The app checks the index's
  signature against the public key the user entered with its address, shows the publisher and the
  index, and says when the index is added that the project does not review it; the sandbox, the
  capabilities and the limits apply unchanged.

## 11. Privacy

- An extension has no network access. It can supply file content for an export the user chooses
  in the app's own dialog. An extension cannot authorise an upload to Depot. Only the built-in
  adapter can send changes that the user approved for exchange and explicitly saved.
- It sees only the data its capabilities grant; the Collection, which holds personal data, needs
  `collection.read` (R-SEC-10). It gets no user names, host names, paths or environment, so it
  cannot put them into an export (R-SEC-3).
- Telemetry, analytics and remote logging are impossible for extensions; their logs stay local.
- Companion programs run outside Spurwerk's protection; the pairing dialog says so, and they get
  only what their capabilities grant through the integration API (§12).

## 12. Companion programs and the integration API

The [Depot inventory interface](../adr/0029-spurwerk-depot-inventory-interface.md) is a
built-in connection to Spurwerk Depot required before 1.0 (R-COL-11 to R-COL-13, O-86).
It grants no extension or companion program access to Depot, its credentials or the network.
The schedule below applies to the general integration API.

Some needs cannot be met in a sandbox: a club's online service, a native hardware SDK, a large
computation, an existing tool in another environment. For them Spurwerk offers an **integration
API** (ADR-0009), after 1.0 (O-33); @greluc decides its design again before it is built. The
proposal:

- a versioned message protocol (JSON over WebSocket) served by the `server` crate, with the same
  read, write, event and capability model as extensions (§5.3, §7), without `connection` and
  `simulation.model`;
- off by default and bound to loopback (R-SEC-5); a program pairs once with a token the user
  confirms and receives only the capabilities the user grants it; rate limits per program;
- reaching it from the LAN needs the user's explicit choice and TLS (R-SEC-4);
- connected programs appear in the component list and can be disconnected; `runtime.command`
  needs the session switch of §9.3; a lost or failing companion leads to the same safe state;
- a companion program's stop request is recognised on the listener's own thread, before any
  parsing queue or rate limit, and goes on a channel of its own to the emergency-stop latch: it
  can trigger a stop, never release one (ADR-0011, 04 §5.2).

A companion program is a separate program under the user's control: Spurwerk protects its own
memory, files, hardware and the interlocking from it, but not the rest of the user's computer.

## 13. For authors: the development kit

With the first extensions (R-EXT-13):

- the interface description and generated bindings, Rust first, with the versions of the author
  tools whose components the app's engine loads;
- a template per extension kind and sample extensions in the repository;
- a local harness: the contract suites of 07 §3, synthetic test layouts, the virtual layout in
  fast-forward;
- developer mode: load from a folder, reload on request, unsigned, detailed log, call recording
  and replay (§9.4);
- the generated API reference and the developer guide "Writing an extension" (R-DOC-7);
- the stability promise of §5.7, and a path to propose an extension as a built-in component.

## 14. Licence

The FSF's reading of the GPL (GPL FAQ, checked on 2026-12-07): a program run by an interpreter is
only data to it, but when the interpreter provides bindings to facilities released under the GPL,
the interpreted program is effectively linked to them and must be released in a GPL-compatible
way; plug-ins that make function calls to the main program and share data structures with it form
one combined program. The extension interface is such a binding. The FAQ itself leaves to the
courts where the line lies, and EU law leaves the ideas and principles of an interface
unprotected (Directive 2009/24/EC Art. 1(2)); the rules below follow the FSF's reading.

Decided by @greluc on 2026-12-09 (O-31):

- An extension conveyed to others carries a licence compatible with GPL-3.0-or-later, and the
  project's own index accepts only such extensions. An extension a user writes and keeps for
  their own use is not conveyed; GPL-3.0 §2 lets anyone make and run such works without
  conditions.
- There is no additional permission under GPL-3.0 §7 for extensions. It would cover only code
  whose copyright holders grant it, not code adopted from other GPL projects
  ([06](06-licence-analysis.md) §7), and anyone who conveys a copy may remove it.
- The development kit (§13) and the bindings it generates are GPL-3.0-or-later. The interface
  description is a specification under `MIT OR Apache-2.0` (ADR-0004 rule 12), so another tool
  may implement the interface or generate bindings of its own.
- A companion program talks to Spurwerk over a protocol as a separate program
  ([06](06-licence-analysis.md) §5); its licence is its author's choice, and the specification
  of the integration API is `MIT OR Apache-2.0`. The FAQ counts communication over a socket as
  a sign of separate programs unless it is intimate, such as an exchange of complex internal
  data structures; the integration API carries the extensions' data model (§12), so that
  caveat may apply.

## 15. When it comes

| Stage | Content |
|---|---|
| Before M7 | Sandbox technology decided (ADR-0057, 2026-12-23) and measured in the sandbox spike (ADR-0058); interface version 1 designed as a draft (ADR-0059, 2026-12-23); the event rules of M7 run on the `rules` extension point it uses |
| M8b | Packages and the project's index with data packages (07 §4, ADR-0024, O-30) |
| M8c, stage 1 | Extensions for checks, importers, exporters, assistants, lists and facets; capabilities, safe mode, quarantine; the development kit; user scripts and script languages, with one script language shipped with the app; extensions in package indexes (O-30) |
| After 1.0, stage 2 | Object kinds, panels and commands, Collection fields, services between extensions |
| After 1.0, stage 3 | Operation: strategies, control panel elements, simulation models |
| After 1.0, stage 4 | Companion programs and the integration API (O-33); protocol drivers only after their own ADR |

Stage 1 and user scripts are part of release 1.0, decided by @greluc on 2026-12-08 (O-32).

## 16. Open points

O-10 and O-29 to O-32 are decided ([register](../open-points.md)).
Corrected 2026-12-17: O-33 fixes the general integration API after 1.0. Its design remains
subject to review. O-86 fixes the earlier deadline for the separate Depot inventory interface.

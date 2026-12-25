# Spurwerk

Plans, documents, manages and runs model railway layouts: from the first track plan through
building and wiring to operating trains on real or virtual hardware.

German equivalents are given in brackets because the owner and many users think in German terms.

## Writing the terms

In running text the terms are written in lower case like ordinary words: the data root, a
turnout, the emergency stop. A capital letter starts only a sentence, a heading, a table cell, a
bold headword below and a proper name (products, Fluent, the five workspaces); acronyms such as
CV and API keep theirs. The three data scopes Project, Catalogue and Collection are the
exception: they keep their capital everywhere, so they stay apart from the software project,
the Fluent catalogues and any other collection. Each term keeps exactly the meaning given here
wherever it is used, and a word on an _Avoid_ line is not used for that meaning. Safety terms
(emergency stop, track power, interlocking, safety core) are never shortened or replaced by a
synonym.

## Language

### Data scopes

**Catalogue** [Katalog, Bibliothek]:
The reference data the app knows: track, vehicle and accessory articles, manufacturers, scales,
decoder definitions, signal systems. Shared by every Project and read-only to a Project; filled by
imports, packages and the user's own definitions. Every entry records its origin and licence.
_Avoid_: library (alone), database, catalogue (alone) for the Fluent catalogues of a language pack

**Third-party entry** [Fremdeintrag]:
A Catalogue entry of data the project does not own: imported from another tool's installation or a
download the user starts, or taken from a package of third-party data. A Project only references it.
_Avoid_: foreign entry, external entry

**Data set** [Datensatz]:
The Catalogue entries that are kept and left out together: those of one company with all its
brands, the user's own, or those of one imported source.
_Avoid_: library, record (alone)

**Source register** [Quellenregister]:
The public list of the sources released for each company's articles, and of whether its data set
takes contributions.
_Avoid_: manufacturer list, whitelist

**Value report** [Wertmeldung]:
A hint that a value of the article database is wrong or missing. It is not a contribution: the
maintainer reads the value at a source before it changes.
_Avoid_: correction, contribution

**Collection** [Sammlung]:
What the user owns, with wish list and sales records: vehicles, decoders, spare articles, with
photos, prices, maintenance records and CV snapshots. One per data root, shared by every Project.
_Avoid_: inventory (alone), roster

**Spurwerk Depot** [Spurwerk Depot]:
The separately released, self-hosted application for keeping a model railway inventory. It can
link individual objects and quantities of stock to entries in Spurwerk's local Collection.

**Depot inventory interface** [Inventarschnittstelle zu Spurwerk Depot]:
The dedicated interface through which desktop and headless Spurwerk read, link, create and
update records in Spurwerk Depot and receive changes to linked records (R-COL-11 to R-COL-13).
_Avoid_: integration API (reserved for companion programs), Spurwerk Link (the hardware protocol)

**Depot pairing** [Depot-Kopplung]:
The permission one user gives one installation for one inventory in Spurwerk Depot, confirmed there
with a displayed code. It can be revoked on its own.
_Avoid_: login, account link

**Pairing key** [Kopplungsschlüssel]:
The signing key that belongs to exactly one Depot pairing and proves that a request comes from the
paired installation. It ends with the pairing.
_Avoid_: client secret, device code (the short-lived code of a pairing in progress)

**Settings** [Einstellungen]:
The user's preferences and configured hardware connections, kept in the data root.
_Avoid_: config (alone), preferences file

**Project** [Projekt]:
One layout with everything planned, built and configured for it. One file.
_Avoid_: document, plan file

**Attachment** [Anhang]:
A file the user adds to a Project, such as a background image or a document. It travels inside the
Project and is never linked by a local path.
_Avoid_: linked file, embedded document (alone)

### Layout and track

**Layout** [Anlage]:
The model railway a Project describes: its track plan, benchwork, electrical design, control
configuration and scenery.
_Avoid_: model, railroad (alone)

**Scale** [Maßstab]:
The reduction ratio of a model, e.g. 1:87 for H0.

**Gauge** [Spurweite]:
The distance between the running rails, together with the scale naming a standard (H0, N, TT, Z,
G, 0, 1, H0m, …).

**Track system** [Gleissystem]:
A manufacturer's line of track articles of one gauge, or of one pair of gauges for dual-gauge
track, that join each other with one rail profile, one geometry and one arrangement of conductors
(two-rail, or three-rail with centre studs), e.g. ROCO LINE without bedding. A variant with
bedding, or with the other arrangement of conductors, is a track system of its own.
_Avoid_: track line, product line (alone)

**Starter set** [Startbestand]:
The Catalogue data of our own that the app ships: the track systems, vehicle articles and
accessories chosen for it, every value with its source.
_Avoid_: default library, bundled catalogue, starter set for a manufacturer's starter pack

**Track plan** [Gleisplan]:
The set of track pieces of a layout and how they connect.

**Track piece** [Gleisstück]:
One placed piece of track: a straight, a curve, a flex track section, a turnout, a crossing or a
turntable, usually an instance of an article.
_Avoid_: segment, element (alone)

**Article** [Artikel]:
A product in the Catalogue with manufacturer and article number, e.g. a specific turnout or a
pack of rail joiners. The same product sold under two brands, or renumbered, is one article with
several numbers.
_Avoid_: part, item

**Set article** [Set, Packung]:
An article that holds several products under one article number and lists them, e.g. a wagon set
or a starter pack.
_Avoid_: bundle, kit

**Starter pack** [Startpackung, Startset]:
A set article that a manufacturer sells to begin with: vehicles, track of one track system and
usually a controller.
_Avoid_: starter set (the Catalogue data the app ships)

**Endpoint** [Anschlusspunkt, Gleisende]:
A point of a track piece where another can connect: position, direction and height.
_Avoid_: connector, port

**Flex track** [Flexgleis]:
Track bent to any shape on the layout, cut to length.

**Drawing object** [Zeichenobjekt]:
A line, dimension line, rectangle, ellipse, text, note, marker or group on the plan. It lies on a layer like a
track piece, but no train runs on it and the checks leave it out. It can stand for a table edge, for
benchwork or for a building.

**Group** [Gruppe]:
A drawing object made of several figures, such as an imported building. Ungrouping turns it into
drawing objects of their own.

**Marker** [Markierung]:
A drawing object that keeps the place of something in an imported layout which the file names by a number
alone, such as a building or a tree.

**Easement** [Übergangsbogen]:
A curve of continuously changing radius (a clothoid) between a straight and a curve.
_Avoid_: spiral (alone), transition (alone)

**Turnout** [Weiche]:
A track piece with one entry and several exits, set by its turnout position.
_Avoid_: switch (ambiguous with electrical switches), point (UK, avoided for the same reason)

**Frog** [Herzstück]:
The part of a turnout or crossing where rails cross; insulated, or powered and switched by the
turnout position.

**Grade** [Steigung]:
The change in height per horizontal distance along the track centre line, in per cent.
A rise in the stated direction is positive and a fall is negative.

**Clearance** [Lichtraum]:
The space a vehicle needs along the track, including overhang in curves; checked against
neighbouring track and structures.
_Avoid_: loading gauge (alone)

**Finding** [Befund]:
One result of a plan check or of the electrical analysis: its reason, where it occurs, an
explanation and, where possible, a fix.
_Avoid_: error (alone), issue; the review findings `F<n>` of the plan review are another thing

**Benchwork** [Unterbau]:
The structure that carries the layout: frames, legs, roadbed.

**Table edge** [Anlagenkante]:
An edge of the surface that carries the layout, as seen from above.

**Roadbed** [Trassenbrett]:
The board or strip that carries track at its height, cut along the track.
_Avoid_: subroadbed, sub-roadbed (used only where a separate cork layer is meant)

**Module** [Modul]:
A self-contained piece of layout built to a module standard (e.g. FREMO), with defined interfaces
at its ends.
_Avoid_: module for a part of the software; that is a crate, a component or an extension (a Rust
module is named in code form, such as the `api` module)

### Electrical

**Conductor** [Leiter]:
One electrical path of a track piece: left rail, right rail, centre studs, catenary.
_Avoid_: wire (that is a cable between terminals)

**Insulated joint** [Trennstelle, Isolierverbinder]:
An interruption of a conductor between two track pieces or inside one.
_Avoid_: gap, isolator

**Wire** [Kabel]:
A cable of the electrical design that runs between two terminals.
_Avoid_: conductor for a cable (a conductor belongs to a track piece)

**Terminal** [Anschlussklemme]:
A point of a device, feeder or track piece where a wire ends.
_Avoid_: endpoint (that is track geometry), port

**Feeder** [Einspeisung]:
A wire that connects a conductor to a power source or to a feedback section's detector. Where a
**bus** [Ringleitung] runs along the benchwork, short **droppers** [Anschlussdrähte] lead from it
to the rails; the bus and its droppers are then the feeders of that source.
_Avoid_: bus (alone) for a data bus such as LocoNet, S88 or CAN

**Power district** [Stromkreis, Boosterabschnitt]:
The part of the layout one booster or one output of the command station powers.
_Avoid_: power zone, block (a block is a control concept)

**Reversing section** [Kehrschleifenabschnitt]:
A section whose rail polarity must flip while a train is inside, because the track closes back on
itself in reverse.
_Avoid_: reverse loop (that is the track figure, not the electrical section)

**Polarity** [Polarität]:
Which output of the power source a rail carries: A/B for DCC, + or − for DC.

**Short circuit** [Kurzschluss]:
Two conductors of different polarity connected, by track, a wire or a vehicle bridging an
insulated joint.

### Control

**Command station** [Zentrale]:
The hardware that generates the digital track signal and talks to the computer.
_Avoid_: central, controller

**Booster** [Booster]:
A power amplifier that feeds one power district from the command station's signal.

**Track power** [Gleisspannung]:
The power the command stations and boosters put on the track. Off when the app starts; it comes
on only by a user action (R-SAFE-2).

**Hardware abstraction** [Hardware-Abstraktion]:
The narrow interface by capability (track power, locomotive control, accessories, feedback,
identification, programming, booster diagnostics, clock) through which the app talks to hardware;
every hardware backend and the virtual layout implement it (ADR-0003). Its crate is `hal`.

**Hardware backend** [Hardware-Anbindung]:
The part of the app that speaks one protocol to one kind of hardware or to JMRI, behind the
hardware abstraction.
_Avoid_: driver (alone), plugin

**Spurwerk Link** [Spurwerk Link]:
The protocol between Spurwerk and the devices built for it: command stations, boosters,
detectors, accessory nodes and stop inputs, over USB, the LAN and the node chain behind a command
station (ADR-0026).
_Avoid_: bus (the protocol is not a bus), Link (alone) in UI texts

**Node chain** [Knotenkette]:
The chain of nodes behind a command station that carries Spurwerk Link from node to node.

**Protocol driver** [Protokolltreiber]:
A hardware backend delivered as an extension; possible only after 1.0 and after an ADR of its own.
_Avoid_: driver (alone), plugin

**Virtual layout** [virtuelle Anlage]:
The simulated hardware: a hardware backend that drives simulated vehicles on the track plan and
reports simulated feedback.
_Avoid_: simulator (alone), demo mode

**Feedback section** [Rückmeldeabschnitt]:
A part of the track whose occupancy a detector reports.
_Avoid_: sensor (a sensor is any input), contact track

**Block** [Block]:
A part of the track that holds at most one train, with its feedback sections and signals; the unit
of automatic operation.

**Route** [Fahrstraße]:
A set of turnout positions and signal aspects that leads a train from one block to another,
locked while in use.

**Signal** [Signal]:
A placed signal of a signal system with its aspects.

**Signal system** [Signalsystem]:
The rules and aspects of a railway's signals, e.g. German Hp/Vr, Ks or Hl signals.

**Interlocking** [Stellwerkslogik]:
The rules that make conflicting routes impossible. The prototype's kinds of signal box (relay,
electronic) are interlocking types.

**Control configuration** [Steuerungskonfiguration]:
The control part of a Project: blocks, signals and their signal system, routes, interlocking
rules, accessory addresses and outputs, the map of objects to hardware connections, and the
control panel diagram.

**Control panel** [Stellpult, Gleisbildstellwerk]:
The schematic track diagram the user operates turnouts, signals and routes from.

**Throttle** [Fahrregler]:
A control that sets a vehicle's speed, direction and functions, on screen or on a handheld.

**Camera** [Kamera]:
A third-party network camera the user configured, whose live picture the app shows. Its picture
is never feedback or a safety input.
_Avoid_: webcam, video sensor

**Train camera** [Zugkamera]:
A camera carried by a vehicle and tied to it, shown with that vehicle's throttle.
_Avoid_: cab camera (the 3D view's virtual camera)

**Camera snapshot** [Kamerastandbild]:
One picture of a camera, saved as a file in a folder the user chose.
_Avoid_: snapshot alone (the model's state, autosave, a CV snapshot), screenshot

**Camera recording** [Kameraaufnahme]:
A camera's video, saved as a file in a folder the user chose.
_Avoid_: recording alone (a session recording replays operation), video capture

**Emergency stop** [Nothalt]:
The command that stops everything on every connected command station and booster at once, on a
path of its own that nothing in the app can impede; released only by the user.
_Avoid_: stop (alone), panic button, e-stop (in UI texts)

**Stop input** [Nothalteingang]:
Anything that triggers the emergency stop: the on-screen control, the shortcut, a stop device, the
stop key of a handheld throttle, a stop that a device or command station holds and reports, a
watchdog. It can trigger the emergency stop but never release it.

**Stop device** [Nothaltgerät]:
A device at the computer whose only task in Spurwerk is to trigger the emergency stop: a USB push
button, a foot switch, or a game-controller button assigned as a stop. Losing one while it is
enabled triggers the emergency stop.
_Avoid_: panic button, kill switch

**Stop loop** [Nothaltschleife]:
The wired loop of a device built for Spurwerk that switches track power off without software when
it is opened, by a button in it or a broken wire.

**Operation runtime** [Betriebslaufzeit]:
The part of the app that runs operation: automation, the interlocking and hardware input and
output. It does not depend on the UI, keeps running while the UI is busy, and runs without a
window in the server variant.

### Rolling stock

**Vehicle** [Fahrzeug]:
A locomotive, railcar or car in the Collection.
_Avoid_: rolling stock item, model

**Vehicle article** [Fahrzeugartikel]:
A locomotive, railcar or car as an article in the Catalogue. One sold only in a set article has
no article number of its own and is named by the set's article number and its position in the set.
_Avoid_: vehicle model, catalogue vehicle

**Decoder** [Decoder]:
The electronics in a vehicle or at the track side that receive digital commands; a vehicle has at
most one mobile decoder.

**CV** [CV, Konfigurationsvariable]:
A configuration variable of a decoder (NMRA S-9.2.2).

**CV snapshot** [CV-Stand]:
The CV values of one decoder as read or written at one time, kept with their history in the
collection, so that differences can be shown and a snapshot restored to the decoder.
_Avoid_: CV backup (a backup is the archive the user keeps)

**Function** [Funktion]:
A switchable output or sound of a decoder, addressed as F0, F1, ….

**Speed profile** [Geschwindigkeitsprofil]:
The relation between speed step and real speed of a vehicle, forward and reverse: measured on the
layout (speed profiling), or computed from its decoder's CVs on the virtual layout. Automatic
stopping uses it to stop at the computed stop point (R-NF-19, R-SIM-4).
_Avoid_: speed table (that is a set of decoder CVs)

**Train** [Zug]:
Vehicles coupled together and run as one unit in operation.
_Avoid_: consist (only for several locomotives run under one address)

### Operation

**Operating session** [Betriebssitzung]:
One period of operation on real or virtual hardware. The operation runtime takes the control
configuration from a snapshot when the session starts; roles and operator areas belong to it.

**Fast clock** [Modellzeit]:
The scaled time of operation.

**Timetable** [Fahrplan]:
The planned departures and arrivals of trains in fast clock time.

**Waybill** [Frachtbrief]:
The instruction that moves one car from one industry to another in car forwarding.

**Stop point** [Halteposition]:
The place where automation brings the front of a train's leading vehicle, in its direction of
travel, to a standstill, computed from the speed profile and feedback (R-AUT-1, R-NF-19).
_Avoid_: Haltepunkt (in German railway use a station without turnouts); stop point for the
stopping place of a road vehicle (R-CTL-18)

**Operating position** [Fahrstand]:
A paired page of the server variant's web interface from which one person takes part in an
operating session, with the control panel of its operator area and its throttles; several
positions share one operation runtime without conflicts (R-CTL-25).
_Avoid_: cab (that is a throttle in cab control), station, client (in UI texts)

**Operator area** [Bedienbereich]:
The part of the layout whose turnouts, signals and routes one operating position operates; the
dispatcher assigns it.

**Dispatcher** [Fahrdienstleiter]:
The role of the operating position that assigns trains and operator areas to the other positions
and holds every area without a position (R-CTL-26).

### Application

**Workbench** [Arbeitsoberfläche]:
The main window with its docking layout, which holds the five workspaces.
_Avoid_: main screen, desktop

**Workspace** [Arbeitsbereich]:
One of the five activity areas of the workbench (Plan, Simulate, Build, Manage, Operate), all
sharing the open Project and the selection.
_Avoid_: mode, tab (alone)

**Model thread** [Modell-Thread]:
The one thread that owns the Project, Collection and Catalogue. Every edit reaches it as a
command, and after each it publishes an immutable snapshot that the UI, the workers and the
operation runtime read; it runs the same way in the server variant.
_Avoid_: main thread (that is the UI thread)

**Safety core** [Sicherheitskern]:
The operation runtime, the interlocking and the emergency stop path: always present, never a
component, and closed to extensions and companion programs.
_Avoid_: safety module

**Desktop variant** [Desktop-Variante]:
The app with its window, a native program on Windows and Linux (x86-64 and arm64) and on macOS on
Apple Silicon, installed or, on Windows and Linux, as the portable version.
_Avoid_: client (alone), GUI version

**Portable version** [portable Version]:
The desktop variant run from a folder without installation, for example from a removable drive;
it keeps its data root inside that folder and registers nothing on the computer.
_Avoid_: standalone (alone), USB version

**Browser version** [Browserversion]:
The app built for WebAssembly and run in a web browser with the full feature set; after 1.0
(R-NF-11).

**Data root** [Datenverzeichnis]:
The one folder per user and installation under which the app keeps everything it writes:
settings, Collection, Catalogue, packages, autosave versions, safety copies, logs and caches.
Projects are not in it; they are files the user saves where they choose.
_Avoid_: app data folder, profile, config directory

**Autosave** [automatisches Speichern]:
Snapshots of open Projects with unsaved changes that the app writes into the data root at an
interval the user sets, with a ring of earlier versions; switched on and off by the user, never
written into the user's Project file.
_Avoid_: backup (a backup is the archive the user keeps), auto-save file

**Backup** [Sicherung]:
One archive with chosen parts of the data root and, if the user chooses, Project files, saved
where the user wants, by hand or automatically, and restored in full or in parts on any platform.
_Avoid_: export (an export is meant for others), snapshot (that is autosave)

**Safety copy** [Sicherheitskopie]:
The copy of the affected parts of the data root that the app takes by itself before an update
migrates them or a restore replaces them, kept in the data root so the step can be undone; the
one taken before an update is kept until the next update has succeeded.
_Avoid_: backup (a backup is the archive the user keeps)

**Headless build** [Headless-Build]:
The app built without a window. Before 1.0 it serves only the Depot inventory interface, operated
through the headless console; after 1.0 it grows into the server variant.
_Avoid_: headless mode (alone), server variant (for the build before 1.0)

**Headless console** [Headless-Konsole]:
The local client through which the user who started the headless build pairs it with Depot, links
records, approves and saves changes and resolves conflicts; one at a time, and only that user.
_Avoid_: admin page, remote console, daemon

**Server variant** [Servervariante]:
The headless build with the operation runtime driving hardware, running as a service on Linux and
used through its network services such as the web control panel; shipped as a DEB package and an
OCI container image; after 1.0.
_Avoid_: headless mode (alone), daemon, browser version (that is the WebAssembly build)

**Language pack** [Sprachpaket]:
One UI language: its Fluent catalogues (the message files) and a manifest in a folder named by its
language tag, bundled with the app or installed by the user; untranslated messages fall back to
its fallback language.
_Avoid_: translation file, locale (alone)

**Source catalogue** [Quellkatalog]:
The `en-GB` language pack: complete, with a translator comment per message; every other pack is
translated from it.
_Avoid_: master language, default language

**Design system** [Designsystem]:
The one set of principles, design tokens, components, patterns and writing rules that every part
of the UI follows; written before the UI is built and changed before the UI that needs a change.
_Avoid_: style guide (alone), UI kit (the crate that implements it)

**Conformance target** [Konformitätsziel]:
The accessibility standards, with their editions and level, that the app conforms to, and the
design guidelines its UI follows (O-36); each release's conformance statement reports against it.
_Avoid_: compliance level, accessibility level (alone)

**Conformance statement** [Konformitätsaussage]:
The report published with each release from 1.0 that states, criterion by criterion of the
conformance target, whether the app, its documents and the user guide meet it, how each criterion
was checked and what was not; it claims conformance only when every applicable criterion is met.
_Avoid_: accessibility statement, conformance claim (for the whole report), VPAT

**App icon** [App-Symbol]:
The image that stands for Spurwerk in the operating system and on its packages, made from the
logo; it is not part of any theme's icon set.
_Avoid_: application icon set, logo (for the icon)

**Theme** [Theme]:
The look of the UI: a manifest and design token values, bundled with the app or installed by the
user; tokens it does not set come from its base theme and finally from the default theme.
_Avoid_: skin, colour scheme, style (alone)

**Theme pack** [Theme-Paket]:
A theme in file form: a folder or package with the manifest and the token values.

**Design token** [Design-Token]:
One named, semantic value of the look, such as a colour, font, size, pattern or icon, that view
code uses instead of a literal value, for example `selection` or `route-locked`.
_Avoid_: style variable, colour constant

**Accent colour** [Akzentfarbe]:
The one colour that marks interaction: the primary action, the selection, the focus, the active
tool, a control the user switched on, and links. It never marks a state of the layout or a status.
_Avoid_: brand colour, highlight colour, primary colour

**Notice band** [Hinweisband]:
The band below the toolbar of every window that reports an emergency stop or a lost connection,
with each backend's state and the button that releases the stop.
_Avoid_: banner, alert bar

**Print style** [Druckstil]:
The look of prints and exported files, set by tokens of its own apart from the screen themes.
_Avoid_: print theme

**Component** [Komponente]:
A part of the application the user sees and switches as a whole: a workspace, an optional
service, a hardware backend, an importer, an exporter, a set of check rules, an assistant or an
installed extension. Built from one or more crates.
_Avoid_: module (a module is a piece of layout), plugin

**Extension point** [Erweiterungspunkt]:
The port one kind of component implements, with its descriptor and its contract test suite, for
example the hardware ports for hardware backends.
_Avoid_: hook, plugin interface

**Implementation kind** [Implementierungsart]:
A crate kind that implements one family of extension points: `backend`, `connection`, `storage`,
`platform`, `importer`, `exporter`, `assistant` or `client-protocol`. The Depot adapter has a
proposed implementation kind of its own (07 §2.2). No crate of an implementation kind depends
on another. Only `app` depends on them, and `support` crates in tests.

**Installed-content port** [Port für installierte Inhalte]:
The port in `ports-storage` through which `packages` hands the content of one package kind to its
reader; `app` wires the readers to it.

**Package** [Paket]:
A file with a manifest, version and licence that adds content outside a release: a language pack,
a theme pack, a track library, a signal system, a rule table, a template, or an extension.
Installed by the user.
_Avoid_: add-on, bundle

**Package index** [Paketindex]:
A signed list of packages at an address the user added, from which the user installs data
packages and extensions, and through which its publisher revokes versions; read only when the user
refreshes it. The project runs one; anyone can run others.
_Avoid_: store, marketplace, repository (alone), feed

**Extension** [Erweiterung]:
Code from outside the app, delivered as a package, that implements an extension point, adds facets
or object kinds, and runs in a sandbox with the capabilities the user granted; what other tools
call a plug-in or add-on.
_Avoid_: plugin, add-on, script (alone; a user script is one kind of extension)

**Extension interface** [Erweiterungsschnittstelle]:
The versioned set of functions and types through which an extension and the app talk to each other
(ADR-0059).
_Avoid_: plugin API, SDK, integration API (that is for companion programs)

**User script** [Skript]:
A procedure written by a user that drives trains and switches the layout or answers a condition of
an event rule; it runs in the sandbox through a script language (R-AUT-9).
_Avoid_: macro, program, automation (that is the app's own)

**Script language** [Skriptsprache]:
An extension that runs user scripts written in one language. The one shipped with the app is a
subset of Python 3.
_Avoid_: interpreter (that is the program inside it), scripting engine

**Extension process** [Erweiterungsprozess]:
The separate process in which the app runs one active extension, or one user script with its
interpreter, inside the sandbox; when it crashes or hangs, only that extension ends (ADR-0057).
_Avoid_: companion program (that is the user's own program), helper, plugin host

**Companion program** [Begleitprogramm]:
A separate program in any language that connects to a running Spurwerk through the integration API
with the capabilities the user granted; it runs outside the app's sandbox.
_Avoid_: plugin, client (alone)

**Integration API** [Integrations-API]:
The versioned protocol, served by `server`, through which companion programs connect to a running
Spurwerk; off by default and bound to loopback, with pairing, capabilities and rate limits per
program (R-EXT-20, ADR-0009).
_Avoid_: plugin API, extension interface (that is for extensions)

**Facet** [Facette]:
One aspect of an object, attached to its stable ID: its geometry, conductors, article, address or
3D body, or data an extension adds. A facet is removed with its object in the same command.
_Avoid_: property (alone), attribute (alone)

**Extension object** [Erweiterungsobjekt]:
The built-in object kind that carries an object kind an extension adds: the kind's ID, a
transform, geometry from the app's primitives and its facets. Without its extension it stays in
the Project, drawn from its stored geometry, and cannot be edited.

**Layout book** [Anlagenbuch]:
One PDF that combines documents the user chooses (plans, lists, data sheets, timetables) with a
cover and contents.
_Avoid_: report (alone), export bundle

**Document kind** [Dokumentart]:
One kind of printable document the app makes, such as the track plan to scale, a parts list or a
car card; each belongs to the requirement that brings it.
_Avoid_: report (alone), template (a 1:1 template is one document kind)

**Alternative text** [Alternativtext]:
The text that stands in for a figure of a document for someone who cannot see it, generated from
the layout or written by the user for an image of their own. A figure marked decorative has none.
_Avoid_: alt tag, caption (a caption is visible to everyone), description (alone)

**Export check** [Exportprüfung]:
The check of a document before it is written to a file: its title, its language and the
alternative text of every figure, each finding offered with its fix. A PDF is written only when no
finding is open.
_Avoid_: validation (the conformance check of written files in CI), preflight

**Capability** [Berechtigung]:
A right an extension or companion program declares and the user grants, for example to read the
project or to propose edits; nothing outside its capabilities is reachable.
_Avoid_: permission (alone), privilege

### Releases

**Pre-release** [Vorabversion]:
The signed build of an accepted milestone before 1.0.0: `1.0.0-alpha.N`, `1.0.0-beta.N` once
every milestone before M9 is accepted, and `1.0.0-rc.N` at the end of M9. It shares no data with
any other pre-release or with a release.
_Avoid_: beta (for every pre-release), preview, nightly

**Release** [Release]:
A version published from 1.0.0 on, numbered by Semantic Versioning.
_Avoid_: build, pre-release

**Release key** [Release-Schlüssel]:
The key pair with which Cosign signs the files of a release. Its private key is seen only by the
signing job of the protected release environment and kept offline by the owner; its public key
is published with its fingerprint so that anyone can verify a release.
_Avoid_: signing key (alone), package key

**Second build** [Zweitbuild]:
A build of a release tag that runs apart from the first build, on another machine and image,
with no shared cache or artefact and in a varied environment; every file it produces must match
the first build's bit for bit before the release is published.
_Avoid_: rebuild, verification build

### Verification

**Reference hardware** [Referenzhardware]:
The one machine on which the performance targets and the emergency-stop budget are measured,
always in the reference profile.
_Avoid_: test machine, benchmark machine, target hardware

**Reference profile** [Referenzprofil]:
The fixed limits of graphics, processor and window size under which the reference hardware
measures, chosen to approximate a mid-range laptop.
_Avoid_: throttling profile, benchmark settings

**Test machine** [Testgerät]:
A machine, virtual machine or hosted CI runner on which a desktop target is checked for function,
minimum version and accessibility; one machine may also be the reference hardware.
_Avoid_: reference hardware, test rig

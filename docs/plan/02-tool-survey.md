# Tool survey

> **Doc type:** Living reference — current. Last reviewed: 2026-12-25.

What the reference tools, the inspiration tool and other model railway programs offer, which of
their features are worth taking over, and which protocols and data sources exist. The survey was
researched on 2026-12-07 from manufacturer pages, manuals, source repositories and
specifications, with the re-checks and the inspiration tool of 2026-12-08 dated where they
appear; no program was installed or run. A point marked
**unverified** could not be confirmed from a primary source and must be checked before a decision
rests on it. Licence consequences are analysed in [06](06-licence-analysis.md); the requirements
that follow from this survey are in [03](03-requirements.md).

## 1. Reference and inspiration tools

The **reference tools** XTrackCAD, LiveRail and JMRI (§1.1 to §1.3) set the feature set the
product aims at, as parity per area (O-19). The **inspiration tool** AnyRail (§1.4) is
inventoried in the same depth, and each of its functions has a decision: offered through the
requirement named, or not offered for the reason given, with a local alternative where one exists
(O-64, 03 §1). Trackplanner.io is not evaluated (§1.5, O-65).

### 1.1 XTrackCAD

| | |
|---|---|
| What | Free 2D CAD for track plans with track, structure and car libraries and a built-in component editor |
| Version | 5.3.1 GA (files of 2025-10-13), hotfix 5.3.1 HS1 (2026-10-29); 5.4.0 only as a test source package (2026-11-11) |
| Licence | GPL-2.0-or-later (source headers and `debian/copyright`, checked again on 2026-12-08, 06 §2; SourceForge says "GPLv2"); bundled components under MIT-style (cJSON), BSD and LGPL-2.0-or-later licences |
| Parameter files | About 337 `.xtp` files in the Debian package (Atlas, Peco, Kato, Märklin C and M track, Roco, Tillig, LGB, Walthers, Micro Engineering, Shinohara, Lionel, Hornby, Bachmann, Piko, Lego and more); no licence file in the folder, Debian covers them as GPL-2.0-or-later; an upstream statement per file is **unverified** |
| Platforms | Windows, Linux, macOS (Intel and Arm); C with GTK or Win32 |
| Source | The official repository is the Mercurial repository <https://sourceforge.net/p/xtrkcad-fork/xtrkcad/>, branch `default` (read on 2026-12-25 at `428f1bd03d4b`, the development version 5.4.0; newest tag "V5.3.1 HS1" of 2026-10-26); copies on GitHub are not official; support on groups.io |

**Functions by area**

- **Track:** straight; curves by endpoint, tangent, centre, chord; Bézier and clothoid ("Cornu")
  track with track pins; circles; parallel track; flex track from the library bar; sectional
  track and turnouts from parameter files with scale and gauge filters; hand-laid turnouts; helix
  (radius and turns give grade, height and separation); turntables.
- **Editing:** move, rotate (also in 15° steps and aligned to objects), mirror (left and right
  turnouts swap), modify length, radius and curves; join with normal or clothoid easements, as
  flex track or by moving; connect two tracks across small gaps; split track and place block
  gaps in one or both rails; undo (10 steps) and redo; selection of stranded track.
- **Easements:** none, sharp, normal, broad and clothoid presets with a fine value.
- **Heights:** elevation types defined, hidden, computed, grade, ignored and station; recompute;
  height, distance and grade profile along a path, printable; maximum grade and minimum radius
  per layout, violations drawn in an exception colour; clearance shown on demand.
- **Drawing:** lines, dimension lines, benchwork (lumber, L-girders, metric labels), table edge,
  circles, arcs, Bézier lines, boxes, polygons, polylines, text; notes with text, web links or
  documents; ruler and protractor.
- **Objects:** tunnels with portals, bridges, roadbed, ties on or off.
- **Management:** car inventory with CSV import and export; car parts and prototypes; custom
  parts moved into parameter files; groups that become turnouts, structures, turntables or
  transfer tables; up to 99 layers (visible, frozen, on map, module, linked, colour); parts and
  price list; **train mode** (cars from the inventory on a shelf, coupling, speed, follow,
  auto-reverse, turnouts thrown by click, crash above coupling speed); turnout designer with 15
  types; update placed objects from the current library.
- **Control elements:** blocks, switch motors, signals, controls and sensors with scripts. The
  scripts are stored for external programs (JMRI, LCC event IDs) and **not executed**.
- **Files and output:** `.xtc`, `.xtce`; partial and module export and import (`.xti`, `.xtm`);
  PNG and JPEG with selectable resolution, DXF (2D, no heights), SVG; printing up to 1:1 with a
  movable page grid, alignment marks, rulers, centre lines, roadbed outline and per-printer margin
  calibration; parameter-file manager with fit indicator and library search.
- **View and options:** snap grid, magnetic snap, map window, background image, metric and
  imperial units, autosave and checkpoints, macros (record and playback), help with demos, 74
  scale definitions from Z to garden-railway and live-steam gauges, several UI languages.
- **Not present:** no 3D view (a separate project, Xtrk3DViewer, reads `.xtc`), no layout control,
  no electrical analysis, no dual-gauge track. Three-rail track exists only as library pieces
  (Märklin C and M track, Marx O27 and O34), and the libraries offered are those of the gauge and
  scale selected for the layout (project wiki page ParameterFile, checked on 2026-12-08).

**Formats** (UTF-8 text with LF unless noted; documented in the project wiki, file format
version 12; the source repository defines version 13):

| Format | Content |
|---|---|
| `.xtc` | Layout as line-oriented records (`STRAIGHT`, `CURVE`, `BEZIER`, `CORNU`, `TURNOUT`, `TURNTABLE`, `STRUCTURE`, `DRAW`, `TEXT`, `NOTE`, `CAR`, `BLOCK`, `SWITCHMOTOR`, `SIGNAL`, `SENSOR`, `CONTROL`, …) with end markers |
| `.xtce` | ZIP with a JSON manifest, the `.xtc` and the background image |
| `.xtp` | Parameter library: `CONTENTS` header, `TURNOUT`, `STRUCTURE`, `CARPROTO`, `CARPART` objects of segments (paths, endpoints, straights, curves, drawing segments); inches with six decimals, angles in degrees clockwise from north |
| `.cus` | The user's own articles, laid out like `.xtp` |
| `.xtq` | Scale definitions and basic articles, laid out like `.xtp` |
| `.bkp`, `.ckp` | Copies that the program makes by itself, laid out like `.xtc` |
| `.xti`, `.xtm` | Partial and module export |
| CSV | Car inventory |

Added 2026-12-24, observed in 400 layouts of the format versions 7, 10 and 12 and in the 351
parameter files of an installed XTrackCAD 5.3.1: files up to version 10 mix UTF-8 with lines in
Windows-1252; the end markers and the endpoint records differ between the versions; a layout only
names its scale, and the gauge comes from the installation's `.xtq` file; a few parameter files hold
entries with typing errors, which an importer has to report one by one (R-IO-17).

Added 2026-12-25, read in the source repository at `428f1bd03d4b`, which answers what the wiki leaves
open. Only facts about the format were taken from it (06 §2):

- XTrackCAD 5.3.1 writes version 12, the development version 5.4.0 version 13. Both read every
  version from 1 on and refuse newer ones.
- The heads of the records differ: before version 3 they name no layer, before version 9 no height, and
  layers have their settings from version 7 on. Colours are numbers of a palette before version 9. The
  kind of a note and its texts are quoted from version 12 on.
- The segments have a version of their own from 0 to 5, behind the letter: heights from 3 on, the kind
  of a polygon and of its corners from 4 on.
- An end says whether its rail is interrupted: the right one, seen from the track that ends there.
- Parts of a way and joined ends may lie up to 0.1 inch apart.
- A parameter file may begin with any known keyword, describe scales itself (`SCALE`) and name other
  files (`INCLUDE`). None of the 351 files of version 5.3.1 does the last two.

**Parity** — XTrackCAD's areas and the requirements that cover them:

| Area | Our requirements |
|---|---|
| Track drawing, easements, editing, snapping | R-TRK-1 to R-TRK-6, R-TRK-14 |
| Heights, profile, helix | R-TRK-7, R-TRK-8, R-CHK-1, R-CHK-4 |
| Turnout designer, custom parts | R-TRK-9, R-LIB-4 |
| Layers, modules, scale conversion | R-TRK-10, R-TRK-11, R-TRK-17 |
| Drawing, notes, benchwork outline, background image | R-TRK-12, R-TRK-13, R-BLD-3 |
| Tunnels, bridges, roadbed | R-TRK-15 |
| Parameter files, library manager, update from library | R-IO-1, R-LIB-1, R-LIB-5, R-LIB-6 |
| Car inventory | R-COL-1, R-COL-2 |
| Parts and price list | R-BLD-1, R-BLD-2 |
| Train mode | R-SIM-3, R-SIM-5, R-SIM-11 |
| Control elements | R-CTL-1, R-CTL-5, R-CTL-6, R-CTL-8 (executed, not only stored) |
| Printing at 1:1, image, DXF and SVG export | R-BLD-5, R-IO-5, R-IO-6, R-UI-7 |
| Layout import | R-IO-2 |
| Autosave, checkpoints, undo | R-NF-7, R-NF-8 |
| Macros (record and playback) | Not adopted for 1.0; reconsidered on demand |

### 1.2 LiveRail

**Identification.** Two products carry the name. The one that matches the initial plan
(wiring, power flow and 3D for model railways) is **LiveRail at [liverail.io](https://liverail.io/)**,
commercial software of a sole trader in the United Kingdom. The other is a finished school
project that simulates a real railway line in Japan and is not a model railway tool. The plan
uses the first as the reference (A6), confirmed by @greluc on 2026-12-07 (O-18).

| | |
|---|---|
| What | Planning, wiring and simulation of model railways, with 3D |
| Age and version | Very young: first release note 0.9.8 in September 2026, current 2.2.0 (December 2026), 16 versions in about three months |
| Licence | Proprietary, licensed per person without expiry; reverse engineering, modification and redistribution forbidden; the licence key is checked online at start and daily |
| Price | Free up to 100 objects (wires not counted); full version £29.99 once, which unlocks unlimited objects, 1:1 printing, the shopping list and 3D |
| Platforms | Windows 10 and 11 (unsigned installer), Linux as a beta AppImage; no macOS |
| Languages | English, plus German, Spanish and French (not checked by native speakers, per the vendor) |

**Functions** (the product is organised in six stations):

- **Room:** walls, doors, windows, room shapes, power sockets (checks whether transformer and
  controller plugs reach), figures for scale.
- **Baseboard:** rectangle, circle, L and free shapes with curved and rounded edges; height and
  board thickness; board joints and segments; access islands; frames and legs down to the
  floor; marks where rails or buses cross a joint; a reference image scaled by a known length;
  templates.
- **Track planner:** manufacturer catalogues with article numbers (many systems marked
  "preview"); flex track in two clicks, up to five parallel tracks, "optimise"; heights and grades
  (per cent or 1 in X) with collision and clearance checks; turntables, transfer tables,
  uncoupling tracks, ramps; helix and traverser builders (preview); layers; a custom track wizard
  with import and export of track files (format not documented); custom scales; T-Trak and
  Hex-Trak modules; warning when uncuttable pieces lie on a board joint. The catalogue is split by
  scale; Märklin C track and Mini-Club appear as catalogue pieces, but the features page names no
  three-rail wiring, no dual-gauge track and no layout with several scales (checked 2026-12-08).
- **Wiring (the core "live" check):** powered rails in red and blue, unpowered in grey, states
  live, half-powered and dead; a short circuit is shown where it arises; each rail side is
  checked for continuity; frog types (insulated, live, switchable) known from the catalogue
  number; findings in plain English; buses and droppers; **wire sizing by current and length**
  against British PVC ratings; views for all, control only or accessories only, from above or
  below.
  - **DC:** controllers, sections, a section switch panel, reversing switches, switching between
    controllers.
  - **DCC:** command station, boosters, power districts with breakers, **auto-reverser**; turnout
    motors with panel switches; accessory decoders with automatic addresses and duplicate
    warnings.
  - **Since 2.2.0:** occupancy detection and feedback (detectors, point sensors, feedback bus to
    the command station, occupancy in the simulator), routes (named turnout groups), signals
    wired lamp by lamp and signal controllers, products of several manufacturers.
  - **Two simulation modes:** "Easy Run" (power spreads from a feed point) and "Precise Control"
    (only wired track runs; feeds, sections and polarity are checked).
  - How the power flow is computed is **not documented**; whether it is a circuit simulation or a
    rule-based topology and polarity check is **unverified**. The vendor calls it a planning aid,
    not an electrical certificate, for the low-voltage side only.
- **Control panels:** a panel builder with track diagram, LEDs, push buttons, toggles, route
  buttons, a master power button, controllers, reversing switches and section panels; works in
  the simulator and in 3D; **SVG export at full size**. Corrected 2026-12-09: this list named an
  emergency stop; the release notes of 2.2.0 name a master power button, and no public page of
  the vendor names an emergency stop.
- **Scenery:** ground painting, ballast, roads, platforms, buildings with roof types, trees,
  hedges, fences, walls, water, retaining walls, bridges (stone arch, viaduct, steel girder,
  trestle), tunnels under sculpted terrain, cars by decade, regional styles (United Kingdom,
  Europe, United States).
- **Simulator:** trains at scale speed with inertia and couplings; shunting with uncoupling
  ramps; numbered wagons for shunting puzzles; dead sections stop trains; turnouts thrown through
  wired switches; traction test on grades; clearance under bridges; a DC controller or a DCC
  throttle per locomotive with address and function keys, several trains at once.
- **3D (full version):** the whole layout with room, boards, track, bridges and buildings; orbit,
  fly and walk; live sync with the 2D plan; editing in 3D; trains with bogies and lamps; chase and
  cab cameras.
- **Workbench:** **1:1 print** tiled on A4 to A1 with cut marks, glue overlap and a 100 mm ruler
  that reveals "fit to page" misprints; **shopping list** of what is needed minus what the user
  owns ("my track box") at list prices with a total; ballast and glue estimate.
- **Other:** autosave and recovery, in-app guide and tour, UI scale 80 to 200 %, metric and
  imperial, touchpad gestures, signed self-installing updates.
- **Not present:** no control of real layouts: no DCC interface, no JMRI connection, no hardware
  communication; command stations, throttles and feedback exist only in the simulator.

**Formats and interfaces.** One `.liverail` file per layout, stored locally; the format is not
documented. Import (preview) of XTrackCAD and AnyRail 7 layouts, track and baseboards only.
Export as PNG, panel SVG, track files and the 1:1 print. No API, protocol or plugin system.

**Parity:**

| Area | Our requirements |
|---|---|
| Room and baseboard | R-TRK-13, R-BLD-3, R-CHK-6 |
| Track planner, modules, helix, checks | R-TRK-1 to R-TRK-11, R-CHK-1 to R-CHK-7 |
| Wiring and its live check | R-ELC-1 to R-ELC-9, R-ELC-11 to R-ELC-13 |
| Signals, signal controllers and accessory products of several manufacturers | R-LIB-11 |
| Wiring views by kind, from above or below | R-ELC-14 |
| Check that transformer and controller plugs reach the sockets | Not adopted for 1.0; reconsidered on demand |
| Simulation modes, simulator, traction test, shunting | R-SIM-2, R-SIM-3, R-SIM-5, R-SIM-11 |
| Control panels and their export | R-CTL-1, R-BLD-12 |
| Scenery and 3D | R-SCN-1 to R-SCN-5, R-TRK-15 |
| 1:1 print, shopping list, consumables | R-BLD-5, R-BLD-2, R-COL-4, R-BLD-10 |
| Templates, autosave, UI scale, units | R-UI-11, R-NF-7, R-UI-4, R-UI-8 |
| Import of XTrackCAD and AnyRail layouts | R-IO-2, R-IO-8 |
| *Beyond LiveRail:* real hardware, quantitative analysis, commissioning, wiring lists | R-HW-*, R-ELC-10, R-BLD-6 to R-BLD-8 |

### 1.3 JMRI

| | |
|---|---|
| What | Open-source Java suite for model railway control: decoder programming, panels, automation, operations, network servers |
| Version | Production 5.16 (2026-07-16); 5.18 planned for December 2026, not released on 2026-12-08 (release notes still a draft); test releases 5.17.7 and 5.19.1; very active. Re-checked 2026-12-18 on JMRI's GitHub releases: production 5.18 (2026-12-09), latest test release 5.19.2 (2026-12-12) |
| Licence | `LICENSE.txt`: GPL version 2 only, with a linking exception worded like the GNU Classpath exception; the 5.18 draft release notes say JMRI is now available only under the GPL, with an effect that is **unverified** (re-checked on 2026-12-08: `LICENSE.txt` still carries the exception; corrected 2026-12-08: the same sentence stands in the notes since JMRI 2.0 of 2007, O-23); documentation and website under CC BY-SA 4.0; JMRI and DecoderPro are registered marks. Re-checked 2026-12-18: 5.18 is out as a production release (2026-12-09) with the same sentence, and `LICENSE.txt` is unchanged (06 §2); jmri.org's copyright page also names PanelPro, DispatcherPro, OperationsPro, SignalPro, SoundPro, TrainPro, Logix and LogixNG as marks whose registration is in progress |
| Platforms | Windows, macOS, Linux, Raspberry Pi OS; Java 11 or later (21 recommended) |

**Applications:** **DecoderPro** (symbolic programmer, service mode and programming on the
main, decoder identification, roster); **PanelPro** (panel, control panel, layout and
switchboard editors, all tools); **OperationsPro** (car forwarding); **DispatcherPro**
(allocation and automatic running); **SoundPro**; **LccPro** (LCC node configuration, firmware
upgrade, backup, event table, traffic monitor; work in progress).

**Functions by area:**

- **Objects and tables:** turnouts with feedback and retries, sensors, lights, reporters,
  memories, string and analogue I/O, ID tags (RFID), audio; routes, sensor groups; blocks,
  sections, transits; signal heads, signal masts, signal groups, signal mast logic; "where used";
  permissions.
- **Signalling:** many head and mast types (including LCC and MQTT masts); signal mast logic
  generated from the layout editor; repeaters; signal system editor; cab signals; CTC tools.
  **52 signal systems** ship with JMRI, mostly North American and British; the only German one
  is "DB HV 1969", marked as missing its aspect mapping and unfinished; there is no Ks, Hl, Sh or
  Zs definition and nothing for Austria (checked on jmri.org on 2026-12-07).
- **Logic:** Logix (conditionals) and **LogixNG** (trees of actions and expressions, modules,
  tables, variables, formulas, a debugger, Jython integration) with a large catalogue of actions
  (turnouts, signals, throttles, sounds, warrants, MQTT, LocoNet, web requests and more);
  entry-exit routes.
- **Warrants:** blocks with portals and paths; recorded scripts with a learn mode, ad-hoc
  warrants; route search with via and avoid blocks; speed adapted to signals and occupancy;
  position estimation between sensors; train tracker.
- **Dispatcher:** allocation of sections along transits, priorities, automatic allocation with
  deadlock avoidance; automatic running with ramps (including a physics mode), signal-aware
  speeds, stopping by sensor, speed profile or train length, reversing, start at fast-clock
  times.
- **CTC tool:** code buttons, levers, traffic, turnout and indication locking, call-on, time
  locking, fleeting.
- **Timetable:** layout, train types, segments, stations, schedules, trains and stops; times
  from distance, speed and dwell; train graph; CSV import and export.
- **Fast clock:** internal clock with a rate or hardware clocks (LocoNet, CBUS, NCE); displays.
- **OperationsPro:** locations and tracks (spurs, yards, staging, interchange), schedules,
  custom loads; cars and locomotives with kernels; routes and trains with build modes, car routing
  over several trains; manifests and switch lists, CSV and JSON manifests, movement logs.
- **Roster, speed and sound:** roster with groups, media and function labels; speed profiling
  with three sensors per speed step forward and reverse, used by warrants and the dispatcher;
  speed matching with a speedometer; virtual sound decoder.
- **Driving:** software throttles, consists, power panel; game controllers; **WiThrottle
  server**, web throttle, **Z21 server** for the Z21 app and the WLANmaus; an ETCS driver display
  (display only); **simulated trains** that set occupancy and detect collisions and derailments,
  only in profiles whose connections are all simulators.
- **Scripting:** Jython 2.7; Python 3 through GraalPy (experimental).
- **Web:** panels, roster, web throttle, operations, tables.
- **Hardware:** more than 40 systems. The complete list of JMRI's hardware support page (checked
  on 2026-12-07; names, and the protocols on the systems' own pages, re-checked on 2026-12-08),
  the basis of full native parity (O-19, R-HW-18); the S88 interface HSI-88 is not on it:
  - *command stations:* Atlas Commander, CVP EasyDCC, DCC-EX (DCC++ deprecated), Digikeijs
    DR5000, Digitrax, ESU ECoS, Fleischmann Twin Centre (over LocoNet) and Z21, Hornby Elite and
    Select, Lionel TMCC, Märklin CS2, CS3 and CdB CC-Schnitte (all over MCAN; the CC-Schnitte is a
    USB interface to the Märklin CAN bus), MERG, MRC, NCE (PowerPro, PowerCab), Roco (MultiMaus
    and multiZENTRAL Pro over XpressNet, Z21), SPROG and SPROG Generation 5, TAMS Master Control
    (over P50X), TCS CS-105 (over LCC), Uhlenbrock Intellibox (LocoNet, serial, USB), Viessmann
    Commander, Wangrow System One, ZIMO MX-1, ZTC Controls. Corrected 2026-12-08: the CS3 was
    marked **unverified**; JMRI's Märklin page lists the "Central Station 3 (60226)" over TCP or
    UDP. Checked 2026-12-18: JMRI's XpressNet page lists the Viessmann Commander as untested,
    reached through its Low Speed Bus port, which the page says speaks XpressNet, and an external
    XpressNet interface; it adds that the Commander's USB port serves firmware updates and data
    transfer only. Asked by @greluc, Viessmann Modelltechnik answered by e-mail on 2026-12-18,
    which @greluc keeps, that the Commander offers no interface through which external control
    software can operate it, neither USB nor any other way, so no interface description exists.
    The two statements disagree; whether the XpressNet backend of R-HW-18 reaches a Commander stays
    **unverified** until it is tried on one;
  - *networks and protocols:* BiDiB, MERG CBUS, C/MRI, Digi XBee, IPOCS, LocoNet (PR3, PR4,
    LocoBuffer, Bluetooth LocoBridge, LbServer over TCP), Modbus, MQTT, NAC Services RPS, OpenDCC
    (through JMRI's XpressNet pages), OpenLCB/LCC, SRCP, power-line (X10, Insteon), XpressNet
    (Lenz LI100, LI101F, LIUSB, GenLi, ZTC640, XPA);
  - *multi-purpose and accessories:* Arduino, CTI Electronics Acela, IPOCSMR (over IPOCS),
    Raspberry Pi GPIO, Anyma DMX, Bachrus and KPF-Zeller speedometers, Dcc4Pc, DCC Specialties,
    Maple Systems touch panels, Oak Tree Systems RCI, PI Engineering RailDriver, Protrak
    Grapevine, RFID readers, TracTronics SECSI, WiFi throttles;
  - *programmers:* Digitrax PR2, PR3 and PR4, MERG, QSI Quantum Programmer, SPROG.

**Formats:** panel and table files, roster (`roster.xml` plus one file per locomotive),
operations (six files), timetable, programmer definitions and permissions as XML. **Decoder
definitions:** 905 definition files and about 1,245 include files in 38 manufacturer folders
(own count via the GitHub API on 2026-12-07), file headers "version 2 of the GNU General Public
License" (GPL-2.0-only). Corrected 2026-12-18: not all 38 folders are manufacturers'
(`nmra`, `parts`, `public_domain` and `rail_community` are not); `master` still holds 905
definition files, release 5.18 holds 890 in 36 folders, and the files in `public_domain` carry
the same GPL notice (06 §2).

**Network interfaces:**

| Interface | Port and transport | Notes |
|---|---|---|
| Web server | TCP 12080, HTTP | No native TLS documented |
| JSON over WebSocket | `ws://host:12080/json` | Also REST; type list and JSON Schemas per type from the server; protocol version 5.5.0 (5.19.1) |
| JSON socket server | TCP 2056 | Same messages, heartbeat |
| WiThrottle | TCP 12090 | Line protocol 2.0: throttles, roster, turnouts, routes, power, fast clock, consists, heartbeat with emergency stop; plain text, no authentication |
| Simple server | TCP 2048 | Power, turnouts, lights, sensors, signal heads, reporters |
| SRCP server | TCP 4303 | SRCP 0.8.3 |
| Z21 server | UDP 21105 | Driving, turnout mapping, stop; no CV programming |
| MQTT client | broker port 1883 | Turnouts, sensors, lights, signal masts, reporters, throttles, power; TLS not mentioned |
| LCC/OpenLCB | CAN, GridConnect, TCP | Event IDs |

**JSON object types** include sensor, turnout, light, memory, reporter, block, layoutBlock,
oblock, idTag, route, signalHead, signalMast, power, time, throttle, consist, audio, message,
operations (cars, engines, locations, tracks, trains) and roster. A `programmer` constant exists
but no service for it was found: **decoder programming over JSON is unverified and probably not
possible**. The dispatcher and warrants cannot be controlled as objects. Authentication is
optional through the permission system; a token in a GET query string can end up in logs.

**Parity:**

| JMRI area | Our requirements |
|---|---|
| DecoderPro, roster | R-DEC-1 to R-DEC-6, R-COL-1, R-COL-2, R-IO-4, R-IO-16 (roster export) |
| PanelPro editors, tables | R-CTL-1, R-CTL-5, R-CTL-6, R-CTL-11 |
| Signal heads, masts, logic, systems | R-CTL-7 to R-CTL-10 |
| Logix, LogixNG, scripting | R-AUT-8, R-AUT-9 |
| Warrants, dispatcher | R-AUT-1, R-AUT-5 to R-AUT-7, R-AUT-10, R-AUT-11 |
| CTC tool, cab signals | R-CTL-15, R-CTL-16 |
| Timetable, fast clock | R-OPS-1 to R-OPS-3, R-CTL-12 |
| OperationsPro | R-OPS-4 to R-OPS-6, R-IO-16 (operations files) |
| Speed profiling and matching | R-DEC-6 |
| Throttles, WiThrottle, Z21 server, web | R-CTL-2 to R-CTL-4, R-CTL-13 |
| Simulated trains, virtual sound | R-SIM-1, R-SIM-6, R-SIM-13, R-SIM-14 |
| Hardware systems | R-HW-3 (all of them through JMRI), natively R-HW-4 to R-HW-10 and R-HW-18 (O-19); systems JMRI does not list, R-HW-19 |
| Permissions | R-SEC-8 |
| LccPro node configuration and backup | R-HW-21, over the LCC backend R-HW-10 |
| Traffic monitors | R-HW-20 |

### 1.4 AnyRail

Read on 2026-12-08 from the vendor's website, its online manual (`AR7Docs/en/`) and omrif.com; the
PDF manuals, the example layouts and the installer were not downloaded. Version, free limit,
platforms, 3D export formats and the display options were re-checked by hand the same day.

| | |
|---|---|
| What | Track planner with manufacturer libraries, heights, a 3D viewer and exports to simulation, control and interchange formats |
| Vendor | DRail Software, Arnhem, Netherlands |
| Version | 7.24.0, listed as "7.24 (Dec 2026)" without a day; frequent point releases, mostly library updates; 7.24 added the OMRIF export |
| Licence and price | Proprietary. Free without time limit up to 50 track elements per layout; a personal licence key for one payment removes the limit, on several computers of the same user, with the updates of version 7 and the upgrade to 8, €55.00 on the buy page (checked 2026-12-08). No EULA on the website, the installer's terms not read; no account or online activation found |
| Platforms | Windows 10 (22H2) and 11 on x64 only; the 3D viewer needs DirectX 11; the vendor states that macOS is not supported |
| Languages | 17 UI languages; manual in English, German, French and Dutch |

**Functions by area:**

- **Track:** pieces from a library by click or drag; Shift-click appends to the last piece, keys
  flip the connection or move the piece to the next free endpoint; snapping with a set distance
  and angle; only track of one system connects unless mixing of one gauge is allowed; inaccurate
  connections are allowed on purpose (some manufacturer geometries do not close) and marked;
  disconnect, cut at the mouse position; select a stretch, all connected track, **the shortest
  route between two pieces**, or every piece of one article; "glue" locks track and objects;
  rotate by handle, angle or 90°; mirror replaces each piece by its mirrored article and lists the
  pieces without one; one-way marking; close small gaps by bending a connection by 1° to 2° (a last
  resort per the manual); turntables from the libraries; a helix from a single curve with its grade
  and clearance, previewed in 3D; copy and paste between two open layouts; undo and redo (depth
  **unverified**).
- **Flex track:** bend, stretch and trim by control points; exact straight, arc (angle and radius)
  and easement (angle, radius, side; curve type **unverified**); parallel flex at a distance;
  overstretched and too tight flex coloured live.
- **Libraries:** 287 library entries counted on the libraries page (H0/00 123, O 40, N 38, TT 13,
  Z, S and G 8 each, fine and narrow scales, slot cars, toy systems), signals of several makers,
  hand-laid track, module standards (T-TRAK, Hex-TRAK, NTRAK, PIKART, Maketis,
  Modellbahnmodule.de), control-panel symbols and scenery; modelled after the manufacturers'
  products, some from their CAD files, and updated with the program's point releases; "open used
  libraries"; no user-defined track pieces documented (**unverified**).
- **Objects:** predefined scenery, signals, trees and structures; user objects made of lines,
  surfaces and text, shared through the vendor's server after its approval.
- **Heights:** heights per endpoint; set, raise or lower, a slope from a point (start, end, per
  cent, direction), a linear slope between two points along one unbranched path, locked heights;
  grade in per cent and heights on the plan, grades above the maximum in red; **vertical
  clearance** where tracks cross, top of rail to top of rail, against a minimum; a horizontal slice
  that shows only what lies between two heights; height contours "for landscaping"; build styles
  hidden (a tunnel in 3D), embankment and bridge (piers in 3D); table tops at different heights;
  no height profile.
- **Plan aids:** layers; **sections** (a stretch between insulated joints with name, description
  and colour, as blocks for analogue control or occupancy detection) and a list of sections to
  count detectors; labels, article numbers and codes on each piece; centre-line, rail, detailed,
  roadbed and "trace" views (a band of a chosen width under all track to judge clearances by eye);
  text, lines and surfaces with image fill, rectangles, circles, groups of drawing objects (not of
  track), rulers that also show their length in the model scale, grid, movable origin with Y up or
  down, mm, cm or inches as fractions or decimals; notes per plan.
- **Benchwork:** table tops from templates, free form or as modules, carrying the elements on them;
  a background image in a surface with size and angle; no room or walls.
- **3D:** a separate viewer with orbit and first-person camera, switches for track, ground,
  tunnels and shadows, sky, six lights and a snapshot; ground shaped by embankments and tunnels;
  **3D file export** as STL, DAE, PLY, 3DS, STEP and OBJ by category; no trains.
- **Electrical:** insulated joints, sections and their list, and a display of reversing loops (the
  shortest of overlapping loops); nothing on feeders, wiring, boosters or electrical checks
  (absence **unverified**).
- **Checks:** curves too tight in three graded thresholds (red, orange, yellow), flex too long or
  too tight, inaccurate connections, grades above the maximum, vertical clearance, reversing loops;
  no overlap or collision check documented.
- **Output:** a list of materials (pieces and flex length) to paste into a spreadsheet, lists of
  sections and labels; printing at any scale and at 1:1 on tiled pages with alignment marks, page
  numbers, grid positions and the scale on each page, print preview and the page grid shown on the
  plan; pictures, PDF, and DXF of the 2D track outline for laser cutting.
- **Interchange:** the native `.any` format is not documented (files saved by version 7 no longer
  open in version 6); exports as picture, PDF, DXF, 3D file, **TrainPlayer** file, **JMRI** layout
  file (a PanelPro Layout Editor panel with turnouts, and blocks from the sections, per JMRI's
  page) and **OMRIF**; no import of other programs' formats.
- **Usability:** ribbon with context tabs, quick-access toolbar, hotkeys, colour defaults per item
  kind, autosave every 10 minutes into a separate folder with recovery, 38 example layouts, two
  video tutorial series, online and PDF manuals, a forum.
- **Not present:** simulation, running trains, control, electrical design, room, custom track
  pieces, import of other formats, macOS and Linux.

**OMRIF** (Open Model Railroad Interchange Format, [omrif.com](https://www.omrif.com), pages dated
2026-12-02 and 2026-12-03) is AnyRail's JSON format for track plans: schema 1.0 as JSON Schema
2020-12 (`OMRIFSchema.v1.0.json`), an example exported from AnyRail and a Python converter to SVG;
"free to use" without a named licence, for the schema and the script alike. It models attributes
(units, work area), endpoints with optional height and a direction (0° up, counter-clockwise; Y
pointing down as in SVG), connections, parts of 16 types with drawing, routes, switch points and
crossing points, sections (blocks), stretches and vertical clearance points. It carries no
manufacturer or article number, scale, gauge, layer, scenery, benchwork or wiring, so an import
gives free track pieces and an export loses the Catalogue articles. AnyRail exports it since 7.24
and imports nothing; JMRI, Rocrail, iTrain and TrainPlayer have announced import, none has it yet.
Corrected 2026-12-25: omrif.com states the MIT licence, "Copyright (c) DRail Software", for the format,
the schema and the scripts.

**Decisions:**

| AnyRail function | Decision | Requirement |
|---|---|---|
| Placing by click, drag and append; keys that flip a piece or move it to the next endpoint; snapping with set tolerances | Offered | R-TRK-1, R-TRK-14, R-UI-3 |
| One system per connection unless mixing is allowed; inaccurate connections allowed and marked | Offered: connections within the tolerance of the settings (04 §4.1); joints closed by bending, kinks and a change of system without a transition piece become findings | R-TRK-1, R-CHK-11 |
| Selecting stretches, connected track, the shortest route between two pieces, every piece of one article; glue; copy and paste between layouts | Offered | R-TRK-20 |
| Cutting, disconnecting, closing gaps by bending | Offered | R-TRK-6, R-CHK-11 |
| Mirror with mirrored articles, rotate | Offered | R-TRK-14 |
| One-way marking | Offered as direction rules of blocks and trains | R-AUT-6 |
| Turntables; a helix with its grade and clearance | Offered | R-TRK-1, R-CTL-11, R-TRK-8 |
| Flex track by control points, exact straights, arcs and easements, parallel flex | Offered | R-TRK-2 to R-TRK-5 |
| Flex too long or too tight, marked live | Offered | R-CHK-11 |
| Libraries for 287 systems, signals, hand-laid track, module standards, control-panel symbols | Offered through own definitions, the open article database and packages; AnyRail's libraries are proprietary and not used | R-LIB-2, R-LIB-8, R-LIB-9, R-LIB-11, R-TRK-11, R-CTL-1 |
| "Open used libraries" | Offered: a Project embeds the entries it uses | R-LIB-6 |
| Predefined objects (scenery, signals, trees, structures) | Offered | R-SCN-3, R-LIB-7 |
| User objects shared through the vendor's server | Not offered as a service (no account or cloud, R-SEC-1); reusable groups and packages from an index the user chooses instead | R-TRK-19, R-LIB-8 |
| Heights set, raised, sloped from a point, smoothed between two points, locked | Offered | R-TRK-7 |
| Grade and heights on the plan, grades above the maximum marked | Offered | R-TRK-7, R-CHK-1 |
| Vertical clearance against a minimum | Offered | R-CHK-4 |
| Horizontal slice between two heights | Offered | R-TRK-21 |
| Height contours | Offered | R-SCN-9 |
| Build styles hidden, embankment and bridge, shaping the 3D view | Offered | R-TRK-15, R-SCN-2 |
| Table tops at different heights, module table tops | Offered | R-TRK-10, R-TRK-11, R-TRK-13, R-BLD-3 |
| Layers | Offered | R-TRK-10 |
| Sections between insulated joints, with their list | Offered as feedback sections and blocks with their lists | R-ELC-9, R-CTL-5, R-BLD-6 |
| Reversing loops shown | Offered, with the reversing section checked | R-ELC-6 |
| Labels and article numbers on the plan; centre-line, rail, detailed, roadbed and trace views | Offered | R-TRK-21 |
| Text, lines, surfaces, rulers in model scale, drawing groups, grid, origin, units | Offered | R-TRK-12, R-TRK-14, R-UI-8 |
| Background image | Offered | R-TRK-13 |
| 3D viewer with orbit and first-person camera, lights and snapshot | Offered | R-SCN-1, R-IO-12 |
| 3D file export as STL, DAE, PLY, 3DS, STEP and OBJ | Offered as glTF for 3D programs and STL and 3MF for 3D printing; the other formats not adopted, because a written format needs a published specification or an ADR (R-IO-14) | R-SCN-8, R-BLD-11 |
| List of materials for a spreadsheet | Offered | R-BLD-1, R-IO-7 |
| Printing at scale and 1:1 on tiled pages with marks, page grid and preview | Offered | R-BLD-5, R-IO-5, R-UI-7 |
| PDF; DXF of the track outline | Offered | R-IO-5, R-IO-6, R-BLD-4 |
| OMRIF export | Offered, with import | R-IO-3 |
| Plans of AnyRail itself (`.any`) | Imported, learnt from plan files alone (ADR-0068) | R-IO-8b |
| JMRI layout file | Offered | R-IO-10 |
| TrainPlayer file | Not offered: the format is not published; TrainPlayer has announced OMRIF import | R-IO-3 |
| Autosave with recovery | Offered | R-NF-7 |
| Example layouts, video tutorials, manuals, 17 UI languages | Offered | R-UI-9, R-UI-11, R-DOC-1, R-L10N-2 |
| Ribbon with context tabs, quick-access toolbar | The design system decides the workbench's commands and look | R-UI-23 |
| Slot-car tracks | Not offered (§7) | – |
| Update check | Offered, off by default | R-SEC-11 |
| *Beyond AnyRail:* electrical design, simulation, control, macOS and Linux | | R-ELC-*, R-SIM-*, R-HW-*, R-NF-4 |

### 1.5 Trackplanner.io

Trackplanner.io is a proprietary, browser-based track planner. Its terms forbid access by scripts,
crawlers or AI agents beyond normal use and using the service or its data to develop a competing
product, and @greluc decided on 2026-12-08 that it is not evaluated (O-65): the survey holds no
description of its functions and none of its data, and no requirement rests on it.

Corrected 2026-12-08: the features that §2 and §7 listed for it (as "Trackplanner 2.0") and its
pages among the sources in §8 were removed; the requirements that cited it carry their other
sources (03 §2, O-65).

## 2. Planning and 3D programs

| Program | Licence and price | Platform | Status | Notable features |
|---|---|---|---|---|
| SCARM | Freemium, licence for unlimited objects | Windows | 2.1.0 (2026-11-12) | Easements in a few clicks; terrain generated from track heights; over 255 libraries ("accuracy not guaranteed" per vendor); a train simulator add-on for 2D and 3D test runs |
| AnyRail | Free to 50 track elements, then a one-time licence | Windows | 7.24 (2026-12) | Inspiration tool: inventory and decisions in §1.4 |
| WinTrack | €109.50 | Windows | V17.0 (2024-09-13), Service Pack 17.0.5 (2026-12-09) | **Formers (Spantenbau)** computed from track heights, printed 1:1 and as DXF; complex grades over multi-track sections with turnouts; helix; **plan conversion to another track system**; wiring planning with an electrical check; parts list with costs and stock; catenary libraries; cab and car rides, drone camera. Plans are `.tra` files (plus `.trs` up to V6.1) in a format the vendor does not publish; plans export only as DXF, JPG, BMP or WMF, and the trial version neither prints nor saves (checked 2026-12-17; import: R-IO-8a) |
| RailModeller Pro | Commercial (Express free) | macOS (+ iOS companion) | 6.7 (2026-07-02) | **Benchwork assistant** with templates of benchwork systems; helix assistant; 2.5D view (plan with height profile below); **1:1 PDF for the copy shop in one click**; JMRI export; price database, stock with CSV, shopping list for missing parts only |
| 3rd PlanIt | $124.95 | Windows | V11 | Point-to-point track with automatic curves and easements; track and roadbed splines for building; manufacturer DXF turnouts |
| Templot5 | GPL-3.0 per its `README.txt`, version clause **unverified** (06 §2) | Windows | updated 2025-07-29 | Prototype-accurate templates for hand-built turnouts and crossings, also curved, at 1:1; DXF for laser cutting; 3D-printed chairs (experimental) |
| Märklin track planning 2D/3D | €99.99 | Windows | V12.0 | Märklin and Trix systems; grades and clearance; wiring diagrams; benchwork; parts list |
| Atlas Track Planning Software | Commercial | Windows | 2.0 | Atlas track only; easements, helices, parallel routes |
| Trackplanner.io | Proprietary | Browser | – | Not evaluated (§1.5, O-65) |
| TRAX3D | Free | Browser | active | 149 systems; terrain, water, buildings; companion products for control and catenary (**unverified**) |
| Raily 5 | Free to 200 objects, then paid | Windows, macOS, Linux, browser, tablet | active | Terrain by brush or height-map import; sun position by date and place; stock list (needed, owned, missing, cost); **export SVG, DXF, HPGL, STL, 3MF, glTF; import STL, OBJ, 3MF, glTF**; trains obey signals, blocks and speed limits |
| TrackDrawer | Free for one small plan, Pro subscription | Browser | active | **Designs layouts from the user's own track stock**; grade and clearance check; tiled A4 print; photo of the table as background; export DXF, SVG, PNG and for XTrackCAD, Rocrail, JMRI |
| Pike Planner | Free, no account, plans stay local | Browser | active | Plans sorted by what is still to buy; 1:1 templates with build sheets; side view of each route; T-Trak tables; **checks for narrow aisles** and track over the table edge; **DC wiring plans** with blocks, switches, feeders and reversing loops; life-size AR view |
| Fourfoot Rail | Announced, testers only | Browser | not launched | Announced: benchwork designer with cut list and costs, low-clearance check, VR walk-through, simulator with panel and dispatcher, control of command stations and ESP32/Arduino nodes, collection management |
| EEP 18 | Commercial | Windows | active | 3D construction and operation simulation; Lua; signals, panels, routes; parts list of models; non-linear braking |
| 3D-Modellbahn Studio | Free standard, paid professional | Windows | V9 | Blocks, routes, Lua events; **API for external programs (for example Rocrail)**; Android panel app; automatic backups with versions |
| TrainPlayer / TrackLayer 9 | Commercial | Windows | 9.2 | Operations simulation with car forwarding; imports AnyRail plans in 3D |
| Small open-source pieces | MIT | Web, Python | early | `model-railway-planner` (stock-aware planning, DC/DCC check), `curveplate` (flex-track laying templates as DXF, PDF, STEP), helix calculators (NMRA RP-7.1 clearances) |

**OMRIF**, AnyRail's interchange format, is described with AnyRail in §1.4.

**Worth taking over** (beyond what the reference tools and the inspiration tool already bring):

| Feature | From | Requirement |
|---|---|---|
| OMRIF import and export | AnyRail | R-IO-3 |
| Plan check against standard tables (NEM 102, 103, 105, 112, 301; NMRA RP-7.1 to 7.3) with fixes | Pike Planner, TrackDrawer | R-CHK-2, R-CHK-3, R-CHK-7, R-CHK-9 |
| Stock, shopping list, price database with CSV | RailModeller, WinTrack, Raily, Pike Planner | R-BLD-1, R-BLD-2, R-COL-4 |
| Build sheets and a one-click 1:1 print package | Pike Planner, RailModeller, TrackDrawer | R-BLD-5 |
| Height profile and 2.5D view per route | RailModeller, Pike Planner | R-TRK-7 |
| Complex grades over multi-track sections with turnouts | WinTrack | R-TRK-7 |
| Helix assistant with clearance and double-track helices | several | R-TRK-8 |
| Background image or table photo, calibrated | RailModeller, TrackDrawer | R-TRK-13 |
| Crossover and gap-closing tools, parallel routes | 3rd PlanIt, WinTrack | R-TRK-3, R-TRK-6 |
| Autosave with version history | 3D-Modellbahn Studio | R-NF-7 |
| Benchwork designer with formers, cut list and DXF | WinTrack, RailModeller, Fourfoot | R-BLD-3, R-BLD-4 |
| 3D printing and exchange exports, own model import | Raily, WinTrack, AnyRail | R-BLD-11, R-SCN-8 |
| Virtual test run on simulated hardware | Raily, SCARM | R-SIM-1, R-SIM-6 |
| Wiring plan generated from the track plan | Pike Planner, WinTrack | R-ELC-2, R-BLD-6 |
| Terrain by brush and height map | SCARM, Raily, WinTrack | R-SCN-2 |
| Prototype turnout designer for hand-built track | Templot | R-TRK-9 |
| Module standards and arrangements | Pike Planner, WinTrack, FREMO | R-TRK-11 |
| Plan conversion to another track system | WinTrack | R-TRK-17 |

**Cross findings:** browser planners are the new competition in 2026, and several of them combine
planning, simulation and control already or by announcement (Fourfoot, TRAX). No surveyed
planner checks clearance on curves with concrete vehicles; all use fixed values (**unverified**,
no counter-example found). No surveyed program links live shop prices.

## 3. Control programs

| Program | Licence and price | Platform | Status | Notable features |
|---|---|---|---|---|
| TrainController (Freiwald, "Railroad & Co.") | Proprietary (Bronze, Silver, Gold) | Windows | **Discontinued:** announced 2026-02-10, sales ended 2026-06-30, downloads until 2026-08-31 (one source: 09-30); version 10 and later need an online licence check whose future is open | Blocks with brake and stop markers; train runs, spontaneous runs, AutoTrain; locomotive calibration with speed profile and brake compensation; add-ons for spatial sound, handhelds, freight, car system, programmer |
| Win-Digipet 2025 | Proprietary, €139 to €498 | Windows (**unverified**) | active | Route types (advancing, run-round, coupling and splitting, partial release, safety contacts); wrong-direction detection through RailCom; timetable automation by time and weekday with matrix of locomotive and train types; staging and timetable display modules; central clock, booster management, sound actions; wagons and loads; mobile apps; up to 12 digital systems at once; 103 digital systems |
| iTrain 6 | Proprietary, €139 to €399, private use only | Windows, macOS, Linux | active | Automation with or without predefined routes; stopping at the platform centre without extra sensors; several command stations at once; client and server; locomotive import from ECoS and CS3; wide hardware list |
| Rocrail | Originally GPL-3.0, proprietary since 2015 per Wikipedia (**unverified**, other sources still say GPL-3.0; the project's own pages refused automated access on 2026-12-08); donation key for extras | Windows, macOS, Linux, Raspberry Pi | builds continue | Server and clients, web UI, smartphone app, game pads; several digital systems at once; one sensor per block; route release by era, train length and type; priorities and reservations against deadlocks; route generator; staging; **trains manual or fully automatic, and mixed** |
| Koploper | Freeware | Windows | effectively ended (author died 2019) | Strong Dutch community |
| RailControl | GPL-3.0-or-later (06 §2), free | Windows, Linux (Ubuntu) | packaged in Debian (026, checked 2026-12-08) | Control through a web browser; HSI-88 among the supported interfaces |
| MBControl (Digisoft) | Commercial, 30-day trial | Windows | on sale (vendor site, 2026-12-08) | Layout control; ambient sound and announcements per the directory (§7) |
| MpC | Free to 5 cards, then licensed; own hardware | DOS, Windows panel | niche | Analogue block control with PWM per block; braking and starting curves; speed measurement sections without extra electronics; large external panels; popular with clubs |
| Z21 app | Free | iOS, Android | active | Locomotive library with data import by article number; track diagrams; routes; CV programming with curve and bit views; export and import of diagrams |
| Märklin CS3 | Command station software | device | 2.x | MCAN protocol over TCP, UDP or serial; additional web APIs |
| ESU ECoS | Command station | device | active | DCC with RailCom and RailComPlus, Motorola, Selectrix, M4; ECoSlink bus with detectors and boosters; open ASCII PC interface on TCP 15471. Checked 2026-12-09: "open" is ESU's word; the terms of the interface description restrict implementations (06 §3) |
| DCC-EX with EX-RAIL | GPL-3.0 | Arduino and others | active | Sequences, routes and automations on the command station; a train handed from a handheld to EX-RAIL by button; WiThrottle server built in |
| Engine Driver and the WiThrottle ecosystem | Free | Android | active | WiThrottle and native DCC-EX; up to 6 locomotives; servers in JMRI, DCC-EX, Digitrax LnWi, MRC |
| LCC tools | Specifications CC BY-SA 4.0 | – | 2024 standard set adopted 2025-01-24 | Train control and search, function descriptions, larger event payloads (RailCom, RFID) |
| BiDiB-Wizard, jbidibc | GPL-3.0 | Java | active | Node and macro configuration, simulated accessory messages |
| Traintastic | GPL-2.0 (only or later **unverified**), C++ | Windows, Linux | 0.3.1 | Lua scripting; web throttle; several PCs; train identification by RailCom and LISSY; independent LocoNet implementation; no automation, timetables or turntables yet |
| DCCExpressHub | GPL-3.0, .NET and React | Web | alpha | DCC-EX, Z21, LocoNet; train tracking, timetables, flows and scripts, sound |
| Trainmaster | MIT, TypeScript | Web | early | Click-to-drive between blocks; Hp and Sh aspects; flank protection; ghost-train detection with emergency stop |
| JCS | Apache-2.0, Java | Desktop | 0.0.3 | Autopilot, **virtual command station** |
| BTrain | MIT, Swift | macOS | experimental | Automatic routing, speed measurement with three sensors, CS3 simulator |
| TauStellwerk | GPL-3.0, .NET | Desktop, web | experimental | ECoS, DCC-EX |
| LocoLink | Subscription or lifetime licence | Windows, macOS, Linux, iOS, Android | new (2026-10-26) | Throttles, track diagram, decoder programming, automation for Z21, ECoS, DCC-EX, NCE and CS3; import of layouts and vehicles from TrainController, iTrain, Rocrail, Koploper, AnyRail, JMRI, CS2/CS3, Z21 and CSV; club and venue modes (§7) |
| Rust crates | various | – | small | Z21 clients, `dcc-rs` (MPL-2.0, basic packets), a P50X library, an ESP32 command station; **no mature control application in Rust** |

**Worth taking over:**

| Feature | From | Requirement |
|---|---|---|
| Simulator or virtual command station as a full backend | JCS, BTrain, JMRI | R-SIM-1, R-HW-2 |
| Several command stations at once | Win-Digipet, iTrain, Rocrail | R-HW-12 |
| Block-based train tracking with ghost-train detection | Trainmaster, TrainController | R-AUT-7 |
| Routes with flank protection and partial release; advancing, run-round and coupling routes | Win-Digipet, Trainmaster, MpC | R-CTL-6, R-CTL-7; coupling and splitting in automation R-AUT-14 |
| Route release by train attributes; priorities and reservations against deadlock | Rocrail, Win-Digipet | R-AUT-6, R-AUT-11 |
| **Mixed manual and automatic operation** | Rocrail, DCC-EX (hand-over by button) | R-AUT-2 to R-AUT-4 |
| Locomotive calibration, brake compensation, stopping precisely without extra sensors | TrainController, iTrain, MpC, BTrain, JMRI | R-DEC-6, R-AUT-1 |
| German signal systems with aspect logic per route and speed | Trainmaster (Hp, Sh), Win-Digipet | R-CTL-8 |
| Staging management (track by train length and type, rotation) | Win-Digipet, Rocrail | R-AUT-5 |
| Timetable, fast clock, departure displays, departures by weekday | Win-Digipet, JMRI, DCCExpressHub | R-OPS-1 (with days of operation), R-OPS-3, R-CTL-12 |
| Rules without programming, scripts for experts, sequences | JMRI LogixNG, Traintastic, Win-Digipet, EX-RAIL | R-AUT-8, R-AUT-9, R-EXT-6 |
| WiThrottle server and Z21 server for handhelds | DCC-EX, Traintastic, JMRI | R-CTL-3, R-CTL-4 |
| Web UI and web throttle | Traintastic, Rocrail, DCCExpressHub | R-CTL-13 |
| Roles for several operators | iTrain, TrainController, Traintastic | R-OPS-5, R-SEC-8 |
| Vehicle identification (RailCom, transponders), wrong-direction detection | Win-Digipet, Traintastic, iTrain | R-HW-14, R-HW-23, R-AUT-7 |
| Booster management | Win-Digipet, Traintastic, ECoS | R-HW-13 |
| Bus monitor, protocol log, replay of sessions | JMRI, LCC and BiDiB tools (replay offered by none, **unverified**) | R-HW-20 (monitor and log), R-SIM-9 (replay) |
| Spatial sound and announcements | TrainController, Win-Digipet | R-CTL-14 |
| Locomotive import from the command station or by article number | iTrain, Z21 app | R-DEC-7, R-IO-11; by article number R-COL-7, R-DEC-9 |
| Turntables and transfer tables | TrainController, iTrain, Win-Digipet | R-CTL-11 |
| Shuttle trains and simple sequences | ECoS, EX-RAIL | R-AUT-12 |
| Import of projects from discontinued and other control programs | gap after TrainController's end; LocoLink | R-IO-11, R-DOC-5 |
| Analogue block control | MpC, TrainController | R-ELC-12 (design), R-HW-17 (control) |
| No online obligation; fully offline | counter-example TrainController 10 | R-NF-5, R-SEC-1 |

## 4. Management, decoders and operations

**Collection apps** are mostly iOS-only: Rail Roster (maintenance log with costs, **duplicate DCC
address detection**, insurance report as PDF, JMRI roster import and export), Trainventory,
Model Railroad Record Keeper, iMoVe Pro and its desktop versions (**EAN and QR scanning, own QR
labels per model**, maintenance and conversion history, spare parts), MVS (club database),
Klinnect, KATO Rail-Navi, Rail Ops (web, CSV, JMRI plugin, car cards). Control programs keep
run times per locomotive (Win-Digipet maintenance interval, iTrain run time and distance).
TrainDatabase (GPL-3.0) imports Z21 app exports. No cross-platform, offline, open-source
collection tool with JMRI import exists.

**Decoder tools:** JMRI DecoderPro (speed table templates, function mapping, speed matching,
speed profiles); ESU LokProgrammer (sound projects, firmware); ZIMO ZCS (freeware, CSV
import and export, measured runs); ZIMO sound tools; **ZIMO KLAUS** (GPL-3.0, cross-platform
sound and update loader) and ZIMO's **open protocol libraries** for DCC, Z21, MDU, DECUP and
ZCAN (MPL-2.0, `zcan` MIT) and the ZPP file specification; PIKO SmartProgrammer (CV export as
CSV); Doehler & Haass programmer; TrainProgrammer (shared configurations). Standards: NMRA
S-9.2.2 (CVs), RCN-217 (RailCom), RCN-218 (DCC-A). Checked 2026-12-18: D&H keeps the USB interface
documentation of its programmer for vendors of commercial software and private users, so Spurwerk
does not support the programmer (06 §3); its FCC command station also programs decoders
(R-HW-19).

**Operations tools:** JMRI OperationsPro and Timetable; SwitchList and SwitchWithIt (switch
lists); TrainPlayer advanced operations; Railmops (traffic generation, maintenance and fuel
needs; GPL-2.0); Model Railroad System (car forwarder, timetable generator; GPL-2.0); **FREMO**
tools: XPLN timetables as spreadsheets, wagon card generators in FREMO format, operating
documents; Tellurian module registry and fast-clock app (open web API); ZugDispo; **FPLedit**
(GPL-3.0; train graph, working timetables, `.fpl` format shared with jTrainGraph); jTrainGraph
(conflict check); Z21 fast clock (LAN protocol chapter 12).

**Building support:** **no model-railway tool for wiring plans, feeder and cable lists,
terminal labels, address plans, budgets or build progress was found**, and forum threads say
the same. Parts of it exist: 3rd PlanIt (wiring diagrams per users), parts lists in planners,
address rules in manufacturer manuals (for example a feedback module occupying four accessory
addresses), LCC configuration backups in JMRI, and general build apps (planned against actual
cost, progress, photo diary).

**Features worth taking over:**

| Feature | From | Requirement |
|---|---|---|
| One vehicle model with EAN, era, company, number, purchase data, condition, storage place; several photos | collection apps | R-COL-1 |
| EAN scan and own QR labels that open the record | iMoVe, MVS, KATO | R-COL-9 (labels); scanning on a later mobile client (O-20) |
| Value and insurance report | Rail Roster, Trainventory | R-COL-6 |
| Maintenance by run time, distance and date, with due display | Win-Digipet, iTrain, JMRI, Rail Roster | R-COL-3, R-OPS-6 |
| Decoder data per vehicle and a global address conflict check | Rail Roster | R-BLD-7, R-DEC-4 |
| Import from JMRI roster and CSV; Z21 and CS2/CS3 locomotive lists after O-21 | Rail Roster, Rail Ops, TrainDatabase | R-COL-2, R-IO-4, R-IO-11 |
| Trains as compositions with order, direction, coupling, total length and mass checked against the train's limits | Rail Roster | R-COL-5 |
| CV snapshots with versions, differences, restore and CSV | JMRI, ZCS, PIKO | R-DEC-4 |
| Decoder identification by ID CVs, RailCom and DCC-A | JMRI, BiDiB | R-DEC-5, R-DEC-7 |
| Speed table editor with templates; measured speed; speed matching; profile reused by automation | JMRI, ZCS | R-DEC-3, R-DEC-6 |
| ZIMO sound and firmware updates through the MPL-2.0 libraries | ZIMO | R-DEC-8 |
| Car forwarding, switch lists, wagon cards and waybills in FREMO and North American formats | JMRI, SwitchList, FREMO tools | R-OPS-4 |
| Train graph with conflict check, working timetables, `.fpl` and XPLN exchange | FPLedit, jTrainGraph, JMRI | R-OPS-1, R-OPS-2, R-IO-9, R-SIM-7 |
| Fast clock as a service for several clients, bridged to command-station clocks | Tellurian, JMRI, Z21 | R-CTL-12 |
| Address database with conflict check and manufacturer rules | gap | R-BLD-7 |
| Wiring documentation linked to plan objects, labels | gap | R-BLD-6 |
| Build tasks, progress, photo diary, budget | general build apps | R-BLD-9 |
| Archive of hardware configurations (LCC and BiDiB nodes; CV sets) | JMRI | R-HW-21 (nodes), R-DEC-4 (CV sets) |

**Data sources:**

| Data | Licence | Use |
|---|---|---|
| JMRI decoder definitions | GPL-2.0-only | Import from the user's installation or a download the user starts; never shipped by the project; a package of the unmodified files only in the project's package index under ADR-0020 rule 3 and an ADR of its own (06 §5, O-23, O-60) |
| JMRI roster, operations and timetable files | Formats free to implement | Roster import (R-IO-4), timetables (R-IO-9), roster export and operations files (R-IO-16) |
| XTrackCAD parameter files | GPL-2.0-or-later (per Debian; upstream per file **unverified**; on 2026-12-08 five of six sampled files carried no licence statement, 06 §2) | Import from the user's installation or a download the user starts (R-IO-1); never shipped by the project; in its package index only files that state their licence, under ADR-0020 rule 2 (O-23) |
| Z21 app export, CS2/CS3 locomotive lists | Undocumented | Only after O-21 |
| ZIMO protocol libraries and ZPP specification | MPL-2.0 (`zcan` MIT) | Usable with notices once the source has a row in 06 §7 (ADR-0004 rule 1) |
| ESU and PIKO sound projects | Proprietary | Link only, or start the manufacturer's tool |
| XPLN spreadsheets, `.fpl` | Formats free to implement | Import and export (R-IO-9) |
| railML | CC BY-NC-ND (CC BY-ND after certification) | Not usable |
| Manufacturer article databases | Closed, no open API found | Not usable |
| An open cross-manufacturer article database | **None exists** | Our own, under the ODbL, started for 1.0 (O-22, R-LIB-9) |

## 5. Protocols and specifications

Track protocols (DCC, Motorola, mfx, Selectrix, RailCom) are spoken by the command station, not
by the app; for the app the address spaces, speed steps, functions and feedback matter. The last
column is the survey's rating of 2026-12-07. The order in which native backends are built is
decided by O-17 (DCC-EX first, then Z21 and LocoNet; then BiDiB, Märklin CS2/CS3, ECoS, LCC and
the further systems of R-HW-18), which supersedes the column; the terms of each specification are
in 06 §3.

| Protocol | What | Specification and terms | PC transport | Spread | Survey rating (superseded by O-17) |
|---|---|---|---|---|---|
| DCC (NMRA S-9.1, S-9.2.x; RCN-2xx) | Track protocol | Public PDFs, NMRA copyright on the documents | through the command station | dominant | indirect |
| RailCom (NMRA S-9.3.2, RCN-217) | Decoder back-channel (address, CV, state) | Specified; "RailCom" is a Lenz mark | reports through BiDiB, LocoNet, Z21, ECoSlink, LCC | growing in DACH | high, as a data model |
| mfx, RailComPlus, DCC-A (RCN-218) | Automatic registration | mfx proprietary; RailComPlus manufacturer-specific; DCC-A open (**unverified**) | through the command station | mfx wide (Märklin) | indirect |
| Motorola (MM1, MM2) | Märklin legacy | No official specification | through the command station | Märklin stock | indirect |
| Selectrix (SX1, SX2) | Track protocol and SX bus | SX1 in NEM 680/681 | serial or USB interfaces | niche | low |
| LocoNet | Peer bus | **Personal Edition: private, non-commercial use only**; independent implementations exist | serial, TCP (LbServer), UDP multicast | Digitrax, Uhlenbrock, Z21 gateway | medium, terms first (O-21) |
| XpressNet | Master-slave bus | Freely available documentation, no formal licence | serial, USB, LAN interfaces | Lenz, Roco | low to medium |
| Z21 LAN | Network protocol of the Z21, bundles LocoNet, R-Bus and CAN | Free PDF (version 1.13), no stated terms; ZIMO reference library MPL-2.0. Corrected 2026-12-08: the Z21 FAQ says no licence is needed to use it, while the website terms limit downloads to private, non-commercial use (06 §3, O-21). Corrected 2026-12-08: the PDF does state terms; its legal section keeps the copyright and needs express consent to reproduce the information or use it in other electronic or printed publications (06 §3) | UDP | very wide, Z21-compatible devices too | **high** (client and server) |
| BiDiB | Bidirectional bus | Royalty-free with obligations (06 §3; twelve conditions in revision 1.30, checked 2026-12-08) | BiDiBus, USB, netBiDiB (TCP) | DACH | medium to high |
| LCC/OpenLCB (NMRA S-9.7) | Event network, train control since 2024 | Open, CC BY-SA 4.0 | CAN, TCP | growing in the USA | low to medium |
| S88 / S88-N | Feedback shift register | Community specification | through command stations or HSI-88 (direct HSI-88: R-HW-19) | wide (Märklin) | medium |
| ECoS PC interface | ASCII object protocol | Free after forum registration, terms unknown (O-21). Checked 2026-12-08: ESU's FAQ calls it an open protocol; the document's own terms are behind the login (06 §3). Corrected 2026-12-09: edition I (June 2007, protocol version 0.1) is a public download whose terms allow client software on PC systems and forbid implementing it in a server or in software that runs on other than PC systems, developing further communication methods based on it and passing the document on (06 §3, O-21); a newer edition is for members of ESU's support forum, its terms unread. Checked 2026-12-09 in edition I: TCP port 15471, ASCII commands to objects with IDs, registration for viewing and for control; its one accessory object is marked as not yet in the first version; no RailCom and no ECoSDetector; feedback only as S88 modules | TCP 15471 | ECoS | high (DACH) |
| Märklin CAN (CS2/CS3) | CAN tunnelled over Ethernet | Published PDF, terms **unverified** (O-21). Corrected 2026-12-08: Märklin publishes a CS2 document only, behind a software licence that allows interoperability where the law does; no CS3 document was found (06 §3). Checked 2026-12-08: that licence also limits the files offered for download to the use Märklin provides, and it is not accepted before the O-21 review (06 §3). Changed 2026-12-22: Märklin allows the free use of the protocol, and @greluc accepted the licence (06 §3) | UDP 15730/15731, TCP, serial | very wide in Germany | **high** |
| DCC-EX native | Text commands | Open, firmware GPL-3.0 | serial, TCP | DIY, growing fast | **high** |
| WiThrottle | Handheld protocol | Documented by JMRI | TCP, mDNS | JMRI, DCC-EX and many apps | **high** (as a server) |
| SRCP | Generic text protocol | Open (0.8.4) | TCP 4303 | declining | low |
| MQTT | Publish-subscribe for DIY nodes | No model railway standard; JMRI conventions | TCP 1883 | DIY | medium |
| P50 / P50X | Intellibox serial protocol | Community documentation. Checked 2026-12-18: the author of OpenDCC allowed implementing the command set of the OpenDCC command station, whose command reference covers P50X and XpressNet, and asked that the reference not be replicated (06 §3) | serial, USB | Intellibox, Tams, OpenDCC; JMRI speaks it to the TAMS Master Control | low |
| ZCAN | ZIMO CAN protocol | Documented, libraries MIT and MPL-2.0 | CAN, Ethernet, serial | ZIMO | low to medium |
| D&H FCC | USB interface of the Doehler & Haass command station (Selectrix 1 and 2, DCC, MM) | USB interface documentation of 2011-08-20 a free download, newer editions on request only; D&H allows implementing the protocol (06 §3) | USB with a USB-to-serial converter, 230,400 bit/s | D&H FCC, no longer available | not rated (added 2026-12-18) |
| JMRI JSON | JMRI remote API | Protocol of a GPL project; free to implement | WebSocket, REST, socket | everything JMRI supports | **high** (as one backend) |

**Consequence for the architecture** (ADR-0003): a narrow hardware abstraction by capability
(track power, locomotive control, accessories, feedback with source timestamps,
identification, programming, booster diagnostics, clock), the automation always in our own
runtime and JMRI only as an I/O driver, contract tests per backend against the virtual layout and
recorded traffic. JMRI alone is not enough: it lacks decoder programming over JSON and mfx
support for CS2/CS3, its German signal coverage is weak, it adds a process and network hop to
time-critical feedback, its system names would leak into the model, and users would maintain two
configurations and a Java runtime. Every new open-source control project has its own
abstraction.

## 6. Market findings

- **TrainController ends**, leaving many paying users without a future; a migration path and
  familiar concepts are valuable (R-IO-11, R-DOC-5, R-AUT-1).
- **German signal systems** are hardly covered by JMRI; signal systems as data are a clear
  advantage in German-speaking countries (R-CTL-8).
- **Building support has no competitor** (R-BLD-6 to R-BLD-9).
- **No mature Rust control application** exists.
- **Browser planners** are converging on planning plus simulation plus control; the product's
  answer is depth (electrical analysis, interlocking, real hardware) and local-first privacy.
- **Collection apps** are mostly iOS-only and closed; an open, offline, cross-platform collection
  with JMRI import is missing (R-COL-*).
- **No open article database** exists across manufacturers; the project starts one under the
  ODbL (O-22, R-LIB-9).
- **LiveRail** is new and closed; its strengths (live wiring check, 3D, workbench) are matched by
  R-ELC, R-SCN and R-BLD, and it has no real-hardware control at all.
- **AnyRail** is mature and broad in libraries and languages but ends at the track plan: no
  electrical design beyond sections and reversing loops, no simulation, no control; its exports to
  JMRI, TrainPlayer and OMRIF show where its users go next (R-IO-3, R-IO-10, O-64).
- **LocoLink** (2026) is the newest cross-platform competitor in control and shows that importing
  TrainController projects is feasible; importing control-program projects is the strongest lever
  for users who switch (R-IO-11, after O-21).

## 7. modellbahnsoftware.de

[modellbahnsoftware.de](https://www.modellbahnsoftware.de/) is a German link directory of model
railway software. All 137 program pages were read on 2026-12-07, together with the manufacturer
pages of the most relevant entries. Most entries have one to three sentences and rarely state a
licence, price or status; many programs date from the DOS to Windows XP era, and several
manufacturer sites no longer load (which is no proof that the product ended).

| Category | Entries | Notable for this project |
|---|---|---|
| Track planning | 21 | WinTrack, WinRail (panel planning, formers), RailModeller, MODELLGLEIS S21 (prototype turnout geometry), Templot, 3D-Modellbahn Studio |
| Control | 39 | TrainController, Win-Digipet, iTrain, Rocrail, MpC, **Modellbahn-eSTW** (German electronic interlocking with training layout, client and server, plug-ins for real relay groups and panels, many joysticks, train numbers), ModellStellwerk (relay and Swiss interlocking styles), ESTWGJ (German interlocking logic), STP by ZIMO (panels over CAN, nine networked PCs, train-number display), SRC60 (physical panels, stopping to the centimetre before a stop signal), MODEST4w (train tracking without feedback), MobaSound (ambient sound), Gamesontrack (ultrasound positioning), **LocoLink** |
| Management | 13 | GS Modellbahn-Verwaltung (wish list, sales, documents), catalogue databases of German and East German manufacturers, MobaVer (custom fields, label designer with barcodes, queries without SQL), MVS (multi-user club database with offline apps) |
| Other | 6 | FBS (timetable documents: graphs, working timetables, circulation plans, posters, station timetables), model railway calculators, line-map drawing, photo archive |
| Simulations | 51 | Cab simulators (Zusi, Loksim3D, openBVE, Open Rails), layout simulations (EEP, TrainPlayer), signal-box simulators (StellwerkSim with delays carried between players, ESTW-Simulator, SimSig), transport games |
| Screen savers | 7 | – |

JMRI, LiveRail, FPLedit and the BiDiB tools are not listed; XTrackCAD is the only reference tool
in the directory.

**Functions not yet in the plan, and the decision:**

| Function | Offered by | Decision | Requirement |
|---|---|---|---|
| Ambient sound and announcements | MobaSound, MBControl | Later; only free samples, no railway operators' recordings | R-CTL-14 |
| Lighting scenes and a day and night cycle on the fast clock | lighting computers, simulations | Adopt | R-CTL-17 |
| Road traffic and animated level crossings | TrainController, EEP, 3D-Modellbahn Studio | Later, through open decoders for stopping places | R-CTL-18 |
| Analogue block control without decoders | MpC Classic, Visual Train, CoNtrol | Later | R-HW-17 |
| Self-built I/O (Arduino, relays, servos) | CoNtrol, Modellbahn-eSTW plug-ins | Adopt | R-HW-16 |
| Physical control panels | SRC60, STP, Modellbahn-eSTW | Adopt | R-CTL-19, R-BLD-12 |
| Ultrasound or radio positioning | Gamesontrack | Not for 1.0; a continuous-position feedback type would fit the simulation model | – |
| Game controllers, joysticks, cab desks | Modellbahn-eSTW, LocoLink | Adopt on the desktop; watch and voice control belong to native mobile apps (O-20) | R-CTL-20 |
| Exhibition and club mode (opening hours, guest sessions, demonstration screen) | LocoLink | Later; guest sessions without personal data, no push service | R-OPS-7 |
| Passenger information (departure boards, posters) | LocoLink, FBS | Adopt | R-OPS-8 |
| Line maps | LineMap Draw | Not adopted | – |
| Training scenarios with scoring | Zusi, Modellbahn-eSTW, shunting simulator | Later | R-SIM-15 |
| Generated shunting tasks | shunting simulator | Later | R-SIM-11 |
| Prototype cab simulation (train protection at 1:1) | Zusi, Loksim3D, Open Rails | Not adopted | – |
| Economic and building games | OpenTTD and others | Not adopted; car forwarding covers the demand model | R-OPS-4 |
| Tram, metro and bus | ATS, World of Subways | Through data (track libraries, signal systems) | R-LIB-8, R-CTL-9 |
| Slot-car tracks | WinRail | Not adopted | – |
| Camera paths and videos in 3D | WinTrack | Later; video through an external encoder, never linked | R-SCN-6 |
| Community package index | 3D-Modellbahn Studio, WinTrack, EEP | Adopt, packages with a licence each, pinned by hash in a signed index (ADR-0024) | R-LIB-8, R-EXT-5 |
| Manufacturer and prototype catalogues | catalogue databases, LOKLISTE | Later, from imports and open data only (O-22) | R-COL-7 |
| Model railway calculators | Modellbahn-Rechner | Adopt | R-BLD-13 |
| Photo archive | GS Eisenbahnbilder-Verwaltung | Not adopted | – |
| Garden and large gauges | AP Modellbahn | Through scale and library data | R-LIB-3, R-LIB-8 |
| Beginner mode | toy planners | Later | R-UI-13 |
| Own 3D object editor | WinTrack, WinRail | Not adopted; glTF import instead | R-SCN-8 |
| Screen savers | several | Not adopted | – |

**Functions partly in the plan, now completed:**

| Function | Offered by | Requirement |
|---|---|---|
| Prototype interlocking operation styles (German relay and electronic interlockings, auxiliary operations with counters, line block) | Modellbahn-eSTW, ModellStellwerk, ESTWGJ, STP | R-CTL-21 |
| Several operators and monitors, operator areas, train reporting, delays carried between areas | STP, Modellbahn-eSTW, StellwerkSim | R-OPS-5, R-UI-2 |
| Browser clients | RailControl, LocoLink | R-CTL-13; cloud operation not adopted (R-SEC-1) |
| Train numbers in the panel | STP, Modellbahn-eSTW | R-CTL-22 |
| Timetable documents and circulation plans | FBS | R-OPS-9 |
| Driving with simulated mass, precise stopping by hand | SRC60, Modellbahn-eSTW | R-CTL-23, R-AUT-4 |
| Operation without feedback | MODEST4w | R-AUT-13 (estimates only, never for safety) |
| Catenary, reusable track groups, turnout templates as DXF | WinTrack, 3rd PlanIt | R-TRK-18, R-TRK-19, R-IO-6 |
| Import of other planners' and control programs' projects; panel export for Rocrail and JMRI | LocoLink, TrackDrawer | R-IO-8, R-IO-10, R-IO-11 |
| Prices | RailModeller, WinTrack, Raily | Manual prices and CSV only: no price feeds or affiliate links (privacy gate); R-BLD-14 |
| Collection extras (wish list, sales, item types, documents, custom fields, labels, queries) | GS, MobaVer, MVS | R-COL-8, R-COL-9 |
| 3D mirror of live operation | LocoLink | R-SCN-7 |

**Protocols named in the directory:** XpressNet, SRCP, NCE and P50X (which JMRI speaks to the
TAMS Master Control), all supported by JMRI, are in R-HW-18; Selectrix, ZCAN and S88 through the
HSI-88 interface, which JMRI does not list, are in R-HW-19 (by demand), and so is the D&H FCC; a
PC generating the track signal itself and the MpC parallel-port hardware are not adopted.
Corrected 2026-12-08: P50/P50X was counted among the protocols JMRI does not list, and the HSI-88
was not mapped. Changed 2026-12-18 (@greluc): the D&H FCC was not adopted; it moved to R-HW-19
after D&H allowed implementing its protocol (06 §3). JMRI's hardware list names neither D&H nor
the FCC (checked 2026-12-18).

## 8. Sources

Reference tools:

- XTrackCAD: <https://sourceforge.net/projects/xtrkcad-fork/>, source repository
  <https://sourceforge.net/p/xtrkcad-fork/xtrkcad/>, project wiki pages FileFormats,
  ParameterFileInformation, ParameterFile, ArchiveFormat, LayoutElements; Debian package 5.3.1GA
  sources and `debian/copyright` on <https://sources.debian.org/src/xtrkcad/>
- LiveRail: <https://liverail.io/>, `/features`, `/releases`, `/terms`, `/wiki/`, `/roadmap`
- JMRI: <https://www.jmri.org/download/>, `/copyright.shtml`, release notes 5.16 and 5.18,
  hardware and tool help pages (hardware list: `/help/en/html/hardware/index.shtml`; system
  pages `marklin/`, `tams/`, `loconet/Fleischmann.shtml`, `loconet/Uhlenbrock.shtml`,
  `openlcb/TCS.shtml`, `ipocsmr/`, `XPressNet/`), <https://github.com/JMRI/JMRI> (`LICENSE.txt`,
  `xml/signals`, `xml/decoders`, `java/src/jmri/server/json`), WiThrottle protocol page, JSON
  servlet page

Inspiration tool (read on 2026-12-08):

- AnyRail: <https://www.anyrail.com/> with `/download`, `/buy`, `/faq`, `/libraries`, `/examples`,
  `/tutorials`, `/documentation`, `/about`, the online manual under `/AR7Docs/en/` (every chapter
  of the getting-started guide and the ribbon reference); OMRIF: <https://www.omrif.com> with
  `/spec/`, its subpages and `OMRIFSchema.v1.0.json`; JMRI's AnyRail page
  `/community/connections/AnyRail/`

Planning programs: <https://www.scarm.info/>, <https://www.wintrack.de/>,
<https://www.railmodeller.com/>,
<https://www.eldoradosoft.com/>, <https://sourceforge.net/projects/opentemplot/> (and `/files/`),
<https://trax3d.com/>, <https://www.enigon.com/raily/>,
<https://trackdrawer.com/>, <https://pikeplanner.app/>, <https://fourfootrail.com/>,
<https://www.3d-modellbahn.de/>, <https://www.trainplayer.com/>; standards NEM 102, 112 (MOROP)
and NMRA RP-7.2, RP-7.3

Control programs: <https://www.freiwaldsoftware.de/>, <https://tc-wiki.de/>,
<https://www.windigipet.de/wiki/>, <http://berros.eu/en/itrain/>,
<https://en.wikipedia.org/wiki/Rocrail>, <http://www.mpc-modellbahnsteuerung.de/>,
<https://www.z21.eu/>, <https://www.esu.eu/>, <https://dcc-ex.com/>,
<https://github.com/DCC-EX/CommandStation-EX>, <https://enginedriver.mstevetodd.com/>,
<https://openlcb.org/>, <https://bidib.org/>, <https://traintastic.org/>, GitHub pages of
DCCExpressHub, Trainmaster, JCS, BTrain, TauStellwerk; <https://github.com/ZIMO-Elektronik>;
RailControl: <https://github.com/teddych/railcontrol> and its Debian package on
<https://sources.debian.org/>; MBControl: <https://modellbahn.digisoft.de/>

Management and operations: JMRI roster, speed matching, operations and timetable help pages;
App Store pages of the collection apps named in §4; <https://www.zimo.at/>;
<https://fremo-net.eu/>; <https://fahrplan.manuelhu.de/> and <https://github.com/fpledit/fpledit>
(FPLedit);
<https://github.com/tellurianinteractive>; <https://www.railml.org/en/licence>

Directory: <https://www.modellbahnsoftware.de/> (sitemap, category pages and all program pages);
<https://locolink.io/>; <https://stellwerksim.de/>; <https://www.irfp.de/> (FBS)

Specifications: <https://www.nmra.org/>, LocoNet Personal Edition PDF (Digitrax), XpressNet
documentation (OpenDCC, Lenz), NEM 680/681, Z21 LAN protocol PDF, BiDiB protocol pages,
<https://srcpd.sourceforge.net/srcp/>, ECoS PC interface description (ESU); Doehler & Haass
FCC product page and digital-system downloads with their archive, on <https://doehler-haass.de/>
(checked 2026-12-18, no PDF opened)

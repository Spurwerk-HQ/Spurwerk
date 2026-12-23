# Requirements

> **Doc type:** Living spec — proposed. Last reviewed: 2026-12-23.

The requirements of the product, derived from the owner's goal, the [initial plan](00-initial-plan.de.md),
its [review](01-review.md) and the [tool survey](02-tool-survey.md). The architecture that meets
them is [04](04-architecture.md), with modularity and extensibility in
[07](07-modularity-and-extensibility.md) and the extension system in [08](08-extension-system.md);
the milestone that delivers each one is in the coverage table of [05](05-roadmap.md). Open decisions are in the [register](../open-points.md).

## 1. Goal

One open-source desktop application in which a model railway is **planned, simulated, built,
managed, operated and controlled**, on one Project and one layout model. It offers the feature
set of XTrackCAD, LiveRail and JMRI, the functions of the inspiration tool AnyRail where they fit
the product's principles (O-64), and selected features of other planning, control and management
programs (02), so that no second tool is needed between the first sketch and the operating
session.

"The feature set" means **feature parity per area** with the priorities below (O-19): every area
of the reference tools has requirements; within an area the long tail is prioritised by benefit.
For the inspiration tool every function has a decision in 02 §1.4: offered through the
requirement named there, or not offered for the reason given there, which is a conflict with a
principle (local-first without account or cloud, the privacy gate, one editor per Project (A1),
ADR-0004) and names a local alternative where one exists. Trackplanner.io is not evaluated, and
no requirement rests on it (O-65).
In hardware the goal is **full native parity**: every system JMRI supports gets a native backend
(R-HW-4 to R-HW-10, R-HW-18); until its backend exists, a system is reached through the JMRI
backend (R-HW-3), which stays available afterwards. Full native parity follows after release 1.0
(O-26).

## 2. How to read this document

- **IDs** are stable and never reused: `R-<AREA>-<n>`, assumptions `A<n>` ([`AGENTS.md`](../../AGENTS.md)).
  A dropped requirement keeps its row as `Withdrawn (YYYY-MM-DD)` with the reason and its
  replacement. A new or moved ID updates the coverage table in 05 in the same commit.
- **Priority (P):**
  - **M** — must: required for release 1.0;
  - **S** — should: planned for 1.0, moved to the first release after it if the milestones need
    the room;
  - **C** — could: after 1.0, kept so the architecture leaves room for it.
  - **Conditional M** — a must worded "Once … exist(s)": binding from the milestone that delivers
    what it names; where that comes after 1.0, so does the requirement, and 1.0 does not wait for
    it. The coverage table in 05 lists such rows under the milestone of their trigger.
- **Release** — a version published from 1.0 on. The milestone builds before it are pre-releases:
  signed and with an SBOM like a release, but with provisional installer and data formats, named
  `1.0.0-alpha.N`, `1.0.0-beta.N` and `1.0.0-rc.N`, and sharing no data with each other or with a
  release (O-70); R-NF-6, R-NF-16 and the conformance statement of R-UI-27 apply from release 1.0
  (05 §1).
- **Hard requirement** — a must marked "Hard requirement" in its text: no other requirement,
  decision, setting, component, deadline or milestone scope may weaken it, a conflict is decided in
  its favour, and only @greluc changes it.
- **Source** — where the feature comes from:
  - **XTC** XTrackCAD, **LR** LiveRail ([liverail.io](https://liverail.io/), O-18), **JMRI**;
  - **AR** AnyRail ([anyrail.com](https://www.anyrail.com/)), the inspiration tool (O-64);
  - **PP** other planning programs, **CP** other control programs, **MP** management programs,
    each as listed in 02;
  - **Owner** — asked for by @greluc; **Own** — no surveyed tool offers it (a gap in the market).
- Requirements describe behaviour, not implementation; where the architecture fixes how, the
  requirement links 04.

## 3. Assumptions

| ID | Assumption | Consequence if wrong |
|---|---|---|
| A1 | Users are hobbyists, clubs and module groups; a Project is edited by one person at a time | Concurrent editing would need a merge model for the Project format (ADR-0005) |
| A2 | Performance targets refer to the reference hardware that @greluc decided on 2026-12-08 (O-52): one x86-64 desktop under Windows 11, measured in the reference profile, which approximates a mid-range laptop with an integrated GPU (§4.17). Windows on arm64, Linux and macOS have no reference hardware, and no performance target is measured on them; a native Linux reference added later measures under Wayland and checks X11 for function only. The decision replaces the assumption of a mid-range laptop for each desktop platform and architecture | Targets in R-NF-1, R-NF-3, R-NF-10, R-NF-19 to R-NF-21, R-NF-24 and R-SAFE-11 are re-measured on the new reference |
| A3 | A large layout has about 5,000 track pieces, 300 feedback sections, 150 blocks, 400 routes, 200 signals, 300 feeders in 10 power districts, 500 accessory addresses, 50 trains running and 1,000 vehicles in the Collection, each with up to 20 photos of up to 15 MB and up to 200 maintenance records, with up to 50 CV backups per decoder (added 2026-12-10, O-9) | Benchmarks and limits (R-SEC-2, R-NF-10, R-NF-20) are re-sized |
| A4 | Users who want XTrackCAD or JMRI data have those tools installed or download the files themselves (O-60) | A package of that data in the project's package index under ADR-0020 rule 2 (O-23); JMRI's with an ADR of its own (O-60) |
| A5 | Hardware and JMRI hosts sit on a trusted LAN segment; their protocols have no authentication (04 §9.1; cited by R-HW-15 and R-SEC-4). Changed 2026-12-11 (ADR-0026): Spurwerk Link devices are not covered, because over IP they authenticate in a Noise session; the assumption holds for the third-party systems after 1.0 (ADR-0025). Changed 2026-12-18 (@greluc, ADR-0031): it holds for the Z21 and JMRI from M0c. Changed 2026-12-20 (@greluc, ADR-0044): it also holds for third-party cameras without TLS (R-HW-26), whose credentials cross the segment readable with Basic and weakly protected with Digest-MD5 | Additional transport security per backend |
| A6 | "LiveRail" in the initial plan is the product at liverail.io (O-18, confirmed by @greluc on 2026-12-07). Resolved 2026-12-08: O-18 is decided, so this is no longer an assumption; the row keeps its ID | – |
| A7 | The electrical design covers the low-voltage side of a layout; mains wiring is out of scope (cited by R-ELC-1 and R-ELC-10) | – |

## 4. Requirements

### 4.1 Track planning (R-TRK)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-TRK-1 | Place Catalogue track articles (sectional track, turnouts, crossings, slips, turntables, transfer tables) by snapping their endpoints to open endpoints; the Catalogue is filtered by scale, gauge and manufacturer | M | XTC, LR, PP |
| R-TRK-2 | Draw free track as straight, arc (from endpoint, tangent, centre or chord), circle, cubic Bézier and clothoid (curvature changing linearly), and convert between them where the geometry allows | M | XTC |
| R-TRK-3 | Lay parallel track at a given track-centre distance, for one or several tracks at once | M | XTC, LR |
| R-TRK-4 | Choose the easement per connection (none, sharp, normal, broad, clothoid) and see the resulting offset; the presets take their values per scale from the Project's rule table (R-CHK-9) or, without one, from the defaults of the scale (R-LIB-3) | M | XTC |
| R-TRK-5 | Flex track snaps to the nearest open endpoint and keeps the Project's minimum radius (R-CHK-1) | M | XTC, LR |
| R-TRK-6 | Join, connect, split and cut track; close small gaps; place insulated joints in one or both rails | M | XTC |
| R-TRK-7 | Set endpoint heights directly, derive them from neighbouring endpoints or enter a target grade in per cent along a path. After each height or geometry edit, calculate and show the signed grade of each affected stretch in per cent on the plan. Provide a printable height and grade profile along any route. | M | XTC, LR, AR, Owner |
| R-TRK-7a | Edit endpoint heights and grades in the 3D view. Show the resulting percentages and warnings on the affected track in 3D and keep the plan and profile in step (R-TRK-7, R-CHK-1a, R-UI-25). | M | Owner |
| R-TRK-8 | Helix assistant: from radius, turns and required clearance it derives grade and height and places the helix | S | XTC, LR, AR |
| R-TRK-9 | Turnout designer for regular, curved, wye, three-way, crossing, single and double slip and crossover turnouts from length, offset and angle or frog number; the result becomes a Catalogue entry | S | XTC, PP |
| R-TRK-10 | Layers with visibility, lock, colour and module flag; multi-level layouts with each level on its own layers | M | XTC, LR |
| R-TRK-11 | Modules: module standards with defined interfaces (track positions and heights at the module ends); a module plan can be imported into a layout and checked at its interfaces | S | XTC, LR |
| R-TRK-12 | Drawing objects: lines, dimension lines, shapes, text, notes with text, links or attached documents (embedded in the Project, never linked by a local path), ruler and protractor | M | XTC |
| R-TRK-13 | Room and benchwork outline: walls, doors, windows, sockets, table shapes (rectangle, L, free form, rounded edges), access hatches; a background image scaled by a known length and embedded in the Project | M | LR, XTC |
| R-TRK-14 | Snap grid, magnetic snap, exact coordinate entry, rotate and align, mirror (left and right turnouts swap) | M | XTC |
| R-TRK-15 | Tunnels with portals, bridges of several kinds, roadbed and hidden track, each shown as such in the plan | S | XTC, LR |
| R-TRK-16 | Dual-gauge and three-rail track; several scales and gauges in one Project | S | Own |
| R-TRK-17 | Convert a plan to another scale or gauge | C | XTC |
| R-TRK-18 | Catenary planning with manufacturer libraries: masts, spans, wire lengths, and the parts in the parts list | S | PP |
| R-TRK-19 | Reusable groups of track pieces, saved to the Catalogue and placed like an article | S | PP |
| R-TRK-20 | Selection and measuring: select the run to the next turnout, all connected track, the shortest route between two pieces with its length, and every piece of one article; measure distances along the track; lock pieces and objects against moving; copy and paste between open Projects, with the Catalogue entries the pieces use | M | AR, Owner |
| R-TRK-21 | Display modes of the plan: track as centre line, rails, rails with sleepers or roadbed footprint, and a band of a chosen width around it; labels with article number, name or section per piece; a horizontal slice that shows only what lies between two heights, with track above and below the slice or the current level shown shaded | S | AR, Owner |
| R-TRK-22 | Sectional-track aids: a piece appended to the last one placed or at a chosen endpoint; a straight placed beside a track snaps parallel at its system's track-centre distance, a curve to the system's next radius; a turnout dropped into a laid line replaces the track there and fills the remaining length with pieces of the system; a run is lengthened or shortened with straights of its system; a turnout slides along its line with the attached track while loops stay closed; each is one undoable command | S | Owner, AR |
| R-TRK-23 | Automatic connection: from an open endpoint to a target endpoint or track, an assistant proposes a connection of Catalogue pieces or flex track that keeps the Project's minimum radius, track-centre distance and clearance and avoids other track at the same height; shown as a preview against the state before, applied as one undoable command | S | Owner |
| R-TRK-24 | Benchwork outline assistant: an outline generated around chosen track with a margin, as a rectangle, a bounding shape or following the track; edges set by typed lengths, corners rounded one by one or all at once, further boards joined flush to existing ones | S | Owner |
| R-TRK-25 | Manufacturer elevation systems: pier sets, bridge piers and helix kits are Catalogue articles; a ramp assistant chooses the pier for each joint and reports heights the pier system cannot build, the helix assistant (R-TRK-8) proposes the kits that fit, and the parts list counts them | S | Owner |

### 4.2 Libraries and Catalogue (R-LIB)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-LIB-1 | Catalogue of track articles with manufacturer, article number, geometry, conductors and frog type, clearance data and, once replaced, the article that replaces it, without a delivery status or prices (ADR-0028 rule 5, ADR-0055 rule 12); scale-dependent and scale-independent entries; every entry records its origin and licence, and an entry of third-party data (from another tool's installation, a download the user starts or a package of third-party data) is only referenced by a Project or an export, never embedded, and never goes into a package the app builds or into the article database (ADR-0020 rule 1, O-23). Amended 2026-12-13 with @greluc's approval: a delivery status instead of the price (ADR-0028). Amended 2026-12-23 with @greluc's approval: no delivery status (ADR-0055) | M | XTC, LR |
| R-LIB-2 | A starter set of own track definitions for the most common track systems: every track system that Märklin (with Trix and LGB), Modelleisenbahn GmbH (Roco, Fleischmann), PIKO and Tillig currently offer in H0 two-rail and three-rail, N, Z and G, and Tillig's H0e and dual-gauge H0-H0e and H0-H0m track (the 19 systems of ADR-0030 rule 3, checked again before each is captured), and every track system whose manufacturer consents and sends its data; each system complete with every current track article and its whole geometry (ADR-0053 rule 7), its joiners and feeders, or left out until it can be, the articles of @greluc's own layouts always in it; every value naming its kind of source, the source and the date checked, from the sources ADR-0028, ADR-0030 and ADR-0053 allow: the product, its packaging and instructions (also as the manufacturer's file), a manufacturer's product page per article for the articles of @greluc's own layouts, its range overviews for those articles and, once it has answered neither the request nor the follow-up, for its whole range, its whole range from its product pages only with its consent or, after an unanswered follow-up, under ADR-0053, and our own measurements (O-23); values still provisional ship and are shown as such. Amended 2026-12-13 with @greluc's approval: the sources per value of ADR-0028, which supersedes ADR-0020 rule 4. Amended 2026-12-18 with @greluc's approval: the track systems, their completeness and the sources of ADR-0030. Amended 2026-12-23 with @greluc's approval: track makers that do not consent, and what complete means, ADR-0053 | M | Own |
| R-LIB-3 | Scales and gauges catalogue including narrow gauges, with their standard values (NEM, NMRA) | M | XTC |
| R-LIB-4 | Catalogue editor for own track articles, structures and vehicle types | S | XTC, LR |
| R-LIB-5 | Catalogue search with fit filters (exact, compatible) and favourites | S | XTC |
| R-LIB-6 | A Project embeds the Catalogue entries it uses, except entries of third-party data, which it references while the Catalogue keeps the version it uses (O-23); a Catalogue update reaches placed pieces only on request and shows the differences (04 §2) | M | XTC |
| R-LIB-7 | Catalogue of structures and vehicle types with their dimensions, of vehicle articles with manufacturer, article number (or set article and position), vehicle type, length over buffers, mass and decoder interface, each value known or unknown, and of set articles with their contents; the starter set (R-LIB-2) holds the vehicles of @greluc's own layouts and, as the most common locomotives and wagons of its track systems, every current starter pack of their makers with its contents and the vehicle articles the makers link to it, the list read at capture and again before 1.0, every value from the sources ADR-0028 and ADR-0039 allow (ADR-0028 rule 6, ADR-0039). Amended 2026-12-13 with @greluc's approval: vehicle articles. Amended 2026-12-20 with @greluc's approval: the starter packs and set articles of ADR-0039 | S | XTC, LR |
| R-LIB-8 | Packages (track libraries, structures, signal systems, decoder definitions, language packs) from an index the user chooses, which is signed and pins every package by its hash (ADR-0024), with a licence per package, downloaded only when the user starts it (04 §9.3 D2); the package envelope is R-EXT-5; a package of third-party data enters the project's index only under ADR-0020 rule 2 (O-23); when the user refreshes an index, the app names an installed data package version that the index revokes, with the reason, and offers the current one, without removing anything by itself (ADR-0053 rule 9). Amended 2026-12-23 with @greluc's approval: revoked data packages | S | PP, Own |
| R-LIB-9 | An open, community-maintained article database under the ODbL, its contents under the DbCL (ADR-0055 rule 11): our own Catalogue definitions (R-LIB-2) are published as its first release, contributions from M2 are reviewed outside the app and follow ADR-0028 on sources (O-23) and the source register and deny list of ADR-0055, and the app imports its releases as a package (R-LIB-8); set-up ADR-0054 and ADR-0055 (O-27); started for 1.0 (O-22); each manufacturer's articles form a data set of their own that can be left out of a release (ADR-0053 rule 8); every published article has a name in German and in English (ADR-0054 rule 9). Amended 2026-12-13 with @greluc's approval: ADR-0028 replaces ADR-0020 rule 4. Amended 2026-12-23 with @greluc's approval: the data sets of ADR-0053; names in two languages, ADR-0054. Amended 2026-12-23 with @greluc's approval: contributions, contents licence and removal from the history, ADR-0055 | M | Owner |
| R-LIB-10 | Planning from the user's own stock: a Catalogue filter for the articles the Collection holds, with the number of each still unused in the Project, and the Project templates and sample layouts marked for which the owned articles suffice | S | Owner, PP |
| R-LIB-11 | Catalogue of turnout motors, signals and accessory decoders, each with manufacturer, article number, replacing article, origin and licence as in R-LIB-1 and its values sourced as in R-LIB-2: a turnout motor with its kind (for example solenoid, slow-motion motor or servo), operating voltage and current, switching time, end-of-travel cut-off, position contacts and the turnouts it fits, and for a servo drive sold without its servo the servos it takes and its travel; a signal with its signal system (R-CTL-8), the aspects it can show, its lamps with their circuit and current or its arm drive, and its built-in decoder if it has one; an accessory decoder with its outputs and their current, the accessory addresses it occupies and how they are set, and what it reports (nothing, RailCom, DCC-A). The accessory wiring (R-ELC-13), the address plan (R-BLD-7) and the parts list (R-BLD-1) take their values from it, and what an article reports tells the app whether its turnout positions and signal aspects can be confirmed (R-HW-24). The user adds a missing article with these values; the starter set (R-LIB-2) holds those of @greluc's own layouts and the most common turnout motors, signals and accessory decoders for its track systems, chosen as ADR-0030 rule 9 says, with their values from the sources ADR-0028 and ADR-0030 allow, and further ones come through the article database (R-LIB-9) and packages (R-LIB-8). Added 2026-12-13 (@greluc). Amended 2026-12-13 with @greluc's approval: the most common accessories in the starter set. Amended 2026-12-18 with @greluc's approval: what counts as most common (ADR-0030 rule 9). Changed 2026-12-21 (@greluc): servo drives sold without a servo. Amended 2026-12-23 with @greluc's approval: no delivery status (ADR-0055) | M | Owner, LR |

### 4.3 Plan checks (R-CHK)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-CHK-1 | Minimum radius and maximum grade per Project, checked live; a violation is marked where it occurs | M | XTC, LR |
| R-CHK-1a | Set maximum grades per scale and gauge in the Project. Check each stretch live against the Project maximum (R-CHK-1) and all applicable gauge limits, including those from any selected rule table (R-CHK-9). Where the absolute grade exceeds a limit, show a warning at the track with the gauge, calculated grade, exceeded limit and its source. Once dual-gauge track is available (R-TRK-16), check each gauge separately. | M | Owner |
| R-CHK-2 | Clearance with real vehicle envelopes (overhang on curves, longest vehicle) and with standard clearance profiles (NEM, NMRA) | M | Own, PP |
| R-CHK-3 | Track-centre distance on straight and curved track | M | PP |
| R-CHK-4 | Height clearance above lower track (bridges, tunnels, helix) | M | XTC, LR |
| R-CHK-5 | Unconnected endpoints, gaps, overlaps and stranded track | M | XTC |
| R-CHK-6 | Aisle width, reach from the table edge, and pieces that cannot be cut lying across benchwork joints | S | LR |
| R-CHK-7 | Every finding has a reason code, a location, an explanation in plain language and, where possible, a proposed fix that is applied as one undoable command | M | LR, Own |
| R-CHK-8 | Reverse curves without an intermediate straight long enough for the longest vehicle (buffer locking) | S | Own |
| R-CHK-9 | Rule tables (NEM, NMRA, own) chosen per Project | S | Own |
| R-CHK-10 | Usable length of sidings, platform tracks and staging tracks, shown and checked against the longest train meant to use them | S | CP |
| R-CHK-11 | Joints and flex track: a joint closed only by bending beyond the connection tolerance, a kink or a height step at a joint above the rule table's limit, a change of track system without a transition piece, and flex track longer than its article or bent tighter than the article allows are findings | S | AR, Owner |
| R-CHK-12 | Findings have a severity (error, warning, note); a limit such as the minimum radius can have graded thresholds, each with its own severity; the findings of one rule are grouped with their locations; a finding can be ignored at its location with an optional reason, and ignored findings stay listed and can be restored | S | AR, Owner |
| R-CHK-13 | Vertical alignment: turnouts and changes of curvature on a grade, a change of grade without a vertical curve long enough for the longest vehicle, the effective grade with a curve allowance (in a helix too), and the number of vehicles a train can take up a grade, estimated from mass, adhesion and rolling resistance and shown as an estimate | S | Owner, Own |
| R-CHK-14 | Building checks: track too close to the benchwork edge; structures and accessories outside the benchwork or in the clearance; turntable and transfer-table approaches; bridges shorter than the gap they span; turnout motors and other underfloor parts against benchwork edges, cross members (R-BLD-3), other objects and the clearance of track below; heights a chosen pier system cannot build (R-TRK-25) | S | Owner, PP |
| R-CHK-15 | Operational design notes: terminal stations without a run-around track, sidings without a headshunt, a layout without staging, turnouts facing against the intended direction of traffic, uncoupling tracks on a grade or a curve, stations without a name; shown as notes, never as errors | S | Owner |

### 4.4 Electrical design and analysis (R-ELC)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-ELC-1 | Conductor model for two-rail DC and DCC and three-rail AC with centre studs, on the low-voltage side of the layout (A7, 04 §4.2); catenary and dual-gauge track join it with R-TRK-18 and R-TRK-16 | M | LR, Own |
| R-ELC-2 | Electrical design objects: insulated joints, feeders, buses and droppers, wires with gauge and length, command station outputs, boosters, DC throttles, auto-reversers, frog polarisers, circuit breakers, switches, diodes, relays and current detectors | M | LR |
| R-ELC-3 | Live polarity analysis: every conductor segment shows the polarity terminal of its source for the current turnout positions | M | LR |
| R-ELC-4 | Short circuits are found and marked where they arise, with their cause | M | LR |
| R-ELC-5 | Dead and partly powered sections are found and marked | M | LR |
| R-ELC-6 | Reversing figures are found over all turnout positions, and each needs a reversing section that is insulated at both ends, switched by an auto-reverser or a turnout contact, and longer than the longest train using it | M | LR, Own |
| R-ELC-7 | Turnout-position-dependent checks: frog types (insulated, powered, switchable), frog shorts and dead sections for each position, reported with the positions that cause them | M | LR |
| R-ELC-8 | Power district and booster boundaries: a conductor reached by two sources must be insulated; districts and their boosters are shown and checked | M | LR, Own |
| R-ELC-9 | Feedback sections (current detection, contact sections in three-rail track, point sensors) are part of the design and map to blocks | M | LR |
| R-ELC-10 | Quantitative analysis: voltage drop over wire and rail resistance and booster load from vehicle current draw, on the low-voltage side (A7); raised to M by @greluc on 2026-12-08 as the core of the electrical design | M | Own, Owner |
| R-ELC-11 | Wire gauge recommendation from current and length against a selectable rule table | S | LR |
| R-ELC-12 | DC operation analysis: which throttle feeds each section for every position of the section and reversing switches (cab control), with several throttles; the objects themselves are R-ELC-2 | S | LR |
| R-ELC-13 | Accessory wiring: turnout motors, signals with their lamps or arms, accessory decoders with automatic address assignment and a warning on duplicate addresses | M | LR |
| R-ELC-14 | Wiring views filtered by kind (track power, feedback, accessories, control) and mirrored as seen from below the benchwork, on screen and in print | S | LR |

### 4.5 Simulation (R-SIM)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-SIM-1 | Every Project can be simulated without hardware: the virtual layout implements the same hardware interface as the real backends, so control configuration, control panel and automation, and timetables once they exist (R-OPS-3), run on it unchanged (ADR-0003) | M | Owner |
| R-SIM-2 | Electrical simulation with vehicles on the track: wheelsets bridging insulated joints, frogs under a train, boosters tripping, reversing sections switching; a simple mode (power spreads from a feed point) and an exact mode (only wired track is powered) | M | LR |
| R-SIM-3 | Train movement from speed profiles, train mass and grade: acceleration, braking, momentum and stalling on a grade | M | LR, CP |
| R-SIM-4 | Decoder behaviour from its CVs (speed table, start voltage, momentum, speed steps), so a virtual run brakes and stops like the real model | S | Own |
| R-SIM-5 | Trains shown running on the 2D plan and in 3D, with follow and cab cameras | S | LR, XTC |
| R-SIM-6 | Full operating sessions on the virtual layout with fast-forward: routes, signals and automation, and the fast clock, timetables and car forwarding once they exist (R-CTL-12, R-OPS-1, R-OPS-3, R-OPS-4) | M | Owner, JMRI |
| R-SIM-7 | Capacity and conflict analysis of timetables and automated runs: occupancy over time, conflicts, waiting times | S | JMRI, MP |
| R-SIM-8 | Mixed real and simulated hardware: real backends for part of the layout, the virtual layout for the rest (missing feedback, unbuilt sections, hidden staging) | S | Own |
| R-SIM-9 | Recording and replay of the event log of real or simulated sessions against the same configuration | S | Own |
| R-SIM-10 | Fault injection on the virtual layout: stuck turnout, lost feedback message, dirty section, decoder that ignores a command, lost connection; the safety tests of R-SAFE-3, R-SAFE-4 and R-SAFE-11 use it | M | Own |
| R-SIM-11 | Shunting in simulation: coupling, uncoupling at uncoupling tracks, numbered wagons, a crash when coupling too fast, and generated shunting tasks on the user's own track and wagons | C | LR, XTC, CP |
| R-SIM-12 | Simulated hardware advertises the capabilities of a chosen real device (for example a command station with RailCom), so a configuration can be tried before the hardware is bought | S | Own |
| R-SIM-13 | Collision and derailment detection (turnout thrown under a train, signal passed at danger) with a log entry | S | JMRI |
| R-SIM-14 | Locomotive sound in simulation from sound profiles | C | JMRI |
| R-SIM-15 | Training scenarios with goals, time limits and scoring, evaluated from the session recording | C | CP |
| R-SIM-16 | Test drive in the Plan workspace: a train from the Collection or a standard train of the scale is placed on the plan and driven with a throttle without any control configuration, with coupling, uncoupling at uncoupling tracks, a warning when a vehicle stands past a fouling point, and a follow camera; the standard trains of each scale also serve the plan checks until the user has entered vehicles (R-COL-10) | S | Owner, XTC, LR |

### 4.6 Building (R-BLD)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-BLD-1 | Parts list per article with quantities, manufacturers and the prices the user keeps or imports (R-BLD-14; the Catalogue holds none, ADR-0028 rule 5), including the parts that connections and wiring imply (rail joiners, insulated joiners, feeder wire and connectors), as CSV, JSON and print. Amended 2026-12-13 with @greluc's approval: prices from the user | M | XTC, LR, Owner |
| R-BLD-2 | Shopping list: what the Project needs minus what the Collection holds, with totals | M | LR |
| R-BLD-3 | Benchwork: frames, legs, cross members (open grid, L-girder, flat top), segments and joints, with a cut list in finished lumber and board sizes | S | XTC, LR |
| R-BLD-4 | Roadbed shapes, cut-outs and risers as DXF for CNC and laser cutting | S | PP |
| R-BLD-5 | 1:1 templates on tiled pages (A4 to A1, Letter) with alignment marks, glue overlap, a test ruler, centre lines and the roadbed outline; printer margin calibration | M | XTC, LR |
| R-BLD-6 | Wiring documentation: wiring, feeder, bus and cable lists with wire gauges and lengths, terminal and connector plans | M | Own |
| R-BLD-7 | Address plan of locomotive, accessory and feedback addresses with duplicate checks, printable; a new vehicle is offered the next free address by default, and duplicates are checked before every write. Changed 2026-12-10 (@greluc): the default for vehicle addresses | M | LR, Own |
| R-BLD-8 | Commissioning assistant: each power district and feedback section is tested in turn against the design, and the results are recorded. Feedback channels are assigned from the wiring plan and stored against the permanent identifier the device reports, not its position on the bus; a slow run of a RailCom vehicle through all sections, started by the user, checks the assignment, and the user assigns what remains by selecting the section. Changed 2026-12-10 (@greluc): assignment and its check | S | Own |
| R-BLD-9 | Build tracking: tasks per section (benchwork, track, wiring, scenery), progress and notes | C | Own |
| R-BLD-10 | Consumables estimate: ballast, glue, cork, screws | C | LR |
| R-BLD-11 | 3D printing exports (STL, 3MF) for structures, portals, bridges and roadbed pieces | C | PP |
| R-BLD-12 | Control panel fronts at 1:1 as SVG, PDF and DXF for building physical panels, with the panel's wiring list | S | LR, CP |
| R-BLD-13 | Calculators: scale speed, scale conversion, grade, minimum radius for a vehicle length, LED series resistor, voltage drop, booster current budget | S | CP |
| R-BLD-14 | Shopping list by pack: articles rounded up to their pack sizes, a set proposed where it costs less than its articles, the list grouped by the dealer the user assigns per article, with prices the user keeps or imports (no price feeds or shop links, 04 §9.3); marking the list as bought adds its articles to the Collection (R-COL-4) | S | Owner, PP |
| R-BLD-15 | 1:1 templates show article numbers and mark and label the drill holes for feeders, turnout motors, uncoupling tracks and signals from the electrical design | S | Owner |

### 4.7 Scenery and 3D (R-SCN)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-SCN-1 | 3D view of the whole layout (room, benchwork, track, terrain, structures), updated live from the 2D plan; orbit, fly and walk | S | LR, PP |
| R-SCN-2 | Terrain as a height field, sculpted with brushes, derived from track heights or imported from a height-map image; tunnels under terrain with portals | S | LR, PP |
| R-SCN-3 | Structures, roads, platforms, water, trees, fences and walls from the Catalogue | S | LR, PP |
| R-SCN-4 | Vehicles as glTF models in 3D | C | LR |
| R-SCN-5 | Regional styles (signals, default assets) per country | C | LR |
| R-SCN-6 | Camera paths with key frames in 3D, exported as an image sequence | C | PP |
| R-SCN-7 | The 3D view mirrors live operation of the real layout, with trains at their tracked positions | S | CP |
| R-SCN-8 | glTF export of the layout model, and glTF import of own models of structures | C | PP |
| R-SCN-9 | Contour lines: the terrain shown in the 2D plan as contour lines with their heights, and contour lines drawn in 2D shaping the terrain | S | AR, Owner |
| R-SCN-10 | Backdrops along the benchwork edge that follow its corners, shown in 3D and listed with their dimensions in the build documents | C | Owner |

### 4.8 Collection and management (R-COL)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-COL-1 | Rolling-stock inventory: vehicles with manufacturer, article number, EAN, era, railway company, number, dimensions, current draw, condition, storage place, photos, purchase data and value, extending the records of R-COL-10 | M | XTC, JMRI, MP |
| R-COL-2 | Collection import and export as CSV; JMRI roster import (R-IO-4) | M | XTC, JMRI |
| R-COL-3 | Maintenance: run hours and distance from operation, service intervals and reminders, maintenance records | S | MP, CP |
| R-COL-4 | Spare articles (track, accessories) owned by the user, used by the shopping list (R-BLD-2) | M | LR |
| R-COL-5 | Trains as named compositions of vehicles, with their total length and mass checked against the limits of the train (R-AUT-6); needed by the plan checks, the electrical design and the simulation (R-CHK-10, R-ELC-6, R-SIM-3) | M | JMRI, CP |
| R-COL-6 | Search, filters, groups and reports (value, insurance list) | S | MP |
| R-COL-7 | Catalogue data for rolling stock from CSV or JSON imports and open community data sets, never from scraped manufacturer catalogues (O-22), except the product pages of a manufacturer that consented, read under ADR-0052; the vehicle articles of the starter set and the article database follow ADR-0028 and ADR-0039 (R-LIB-7). Amended 2026-12-13 with @greluc's approval: the vehicle articles the project ships. Amended 2026-12-22 with @greluc's approval: the exception of ADR-0052 | C | MP |
| R-COL-8 | Wish list and sales records; literature, software and accessories as item types; spare parts and documents per item; user-defined fields | S | MP |
| R-COL-9 | Labels and reports with barcodes or QR codes from a designer; queries without a query language | C | MP |
| R-COL-10 | Vehicles with the data that planning, the electrical design and the simulation need, before the full inventory (R-COL-1): dimensions and clearance envelope as specified below, mass, current draw, address and a speed profile entered by hand or taken from the vehicle type where the Catalogue has one (R-LIB-7); stored in the Collection and used by R-CHK-2, R-CHK-8, R-ELC-10, R-SIM-3 and R-AUT-1 | M | Own |
| R-COL-11 | Spurwerk Depot is a separate, optional inventory service. Its dedicated interface is off by default. After enabling it and authorising read access, a user can search Depot, preview permitted fields and availability, and link an article, vehicle or stock lot by stable ID. A match needs confirmation. Linking never moves stock or counts the same item twice. The local Collection works without Depot or an account (R-SEC-1, R-EXT-3). | M | Owner |
| R-COL-12 | Authorised users can create and edit articles and owned items from either side, including vehicles, track, turnouts, signals and scenery. Read access alone never authorises a write. Spurwerk shows what it will share and sends only explicitly saved, approved changes. Incoming edits are checked, undoable commands and remain unsaved until the user saves (ADR-0023). Show pending changes, conflicts and the last confirmed availability when offline. A retry applies a change at most once. Conflicting edits or stock movements require review. Unlinking preserves both records and stops further exchange for that link. | M | Owner |
| R-COL-13 | Before 1.0, users of both the desktop and an installable headless build must be able to complete R-COL-11 and R-COL-12 against a running Spurwerk Depot, with independently revocable permissions per user, installation and inventory. The headless workflow includes authorisation, explicit save and conflict resolution without a desktop. Depot has no hardware access or control over operation. Its failure never blocks local editing, the operation runtime or the emergency stop (R-SAFE-8 to R-SAFE-11). | M | Owner |

Refined 2026-12-17 at the owner's request (R-COL-10). For each Vehicle record length over
buffers and length over couplings independently, maximum width and height above the rail head
with pantographs lowered, raised in use and fully extended where applicable. Record the
required clear height and width for each configuration, including lateral space on both sides
of the track centre line on straight track and curves. Preserve unknown and inapplicable values
separately. Include permitted measurements in the two-way exchange (R-COL-12, ADR-0029).

Added 2026-12-17 (O-86). The dedicated Spurwerk Depot interface is required before 1.0.
The general integration API for companion programs (R-EXT-20, O-33) and the full operating
server (R-NF-9, R-NF-12) remain after 1.0.
[ADR-0029](../adr/0029-spurwerk-depot-inventory-interface.md), accepted on 2026-12-21, records how the interface works.
O-87 requires @greluc's approval of the data flow, storage, credentials and trust model before
implementation (04 §9.3, R-SEC-1, R-SEC-4). Changed 2026-12-20: @greluc approved them under
O-87; O-14 and O-54 followed on 2026-12-21 (ADR-0046), and ADR-0041 sets the formats,
sizes and metadata rules of the photos and documents of R-COL-1 and R-COL-8.

### 4.9 Decoders (R-DEC)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-DEC-1 | Decoder definitions (CVs, functions, programming panes): an own definition of the standardised CVs of RCN-225 (07.12.2026) comes with the app and is completed by what the decoder reports itself (DCC-A data spaces, the RailCom block) and by manufacturer-specific CVs as individual facts per article with their source or entered by the user (ADR-0028); definitions from the user's JMRI installation (R-IO-4) are an addition. Changed 2026-12-10 (@greluc): the own definitions are the base, so that no other program is needed | M | Own, JMRI |
| R-DEC-2 | Read and write CVs in service mode and by programming on the main, through every backend that offers it. On the main, a change of single bits uses the bit-write form of RCN-214 (24.11.2025) §2.2, so that the other bits of the CV stay as they are; before writing, the app keeps the last known value of the CV in the CV backup (R-DEC-4), and afterwards it reads the result back over RailCom (RCN-214 §6.2). Without RailCom the write is shown as unconfirmed. Changed 2026-12-10 (@greluc): writing on the main | M | JMRI, Own |
| R-DEC-3 | Symbolic programming panes: speed table, function mapping, lights, sound, momentum, addresses | M | JMRI |
| R-DEC-4 | CV backups with history and differences; restore to a decoder | M | JMRI, Own |
| R-DEC-5 | Decoder identification: the DCC-A unique ID where the decoder has DCC-A; otherwise the manufacturer ID (CV 8, CV 107/108) with the serial number of the RailCom block (CV 31 = 0, CV 32 = 255) where the decoder sets one; otherwise an identifier the app assigns and the user confirms once for the vehicle. The matching definition is proposed from manufacturer, product and version. Changed 2026-12-10 (@greluc): identity beyond the manufacturer and version CVs | S | JMRI, Own |
| R-DEC-6 | Speed profiling with feedback sections (measured speed per speed step, forward and reverse) and speed matching between locomotives | S | JMRI, CP |
| R-DEC-7 | Automatic locomotive registration (RailComPlus, mfx, DCC-A) where the hardware supports it. With DCC-A the address comes from the address plan (R-BLD-7) and is assigned permanently after a warning, switchable per vehicle to a temporary assignment, as RCN-218 (27.07.2026) §3.6 recommends; the app keeps the address the decoder had before. Changed 2026-12-10 (@greluc): the kind of assignment. Before 1.0 only DCC-A, through Spurwerk Link (ADR-0025, ADR-0026) | S | CP |
| R-DEC-8 | Decoder firmware and sound updates through manufacturer protocols | C | MP |
| R-DEC-9 | Vehicle article from DCC-A: where a decoder fills data space 7 (manufacturer name and product number, RCN-218 (27.07.2026) §5.9), the app looks the article up in the Catalogue and offers its values for the vehicle's record (R-COL-10); where data space 7 names a set article, the app offers the set's vehicles to choose from (ADR-0039 rule 9); without a match it creates an own entry from what the decoder reports for the user to complete and offers to submit it to the article database (R-LIB-9) (ADR-0028 rule 6). Added 2026-12-13 with @greluc's approval. Amended 2026-12-20 with @greluc's approval: set articles (ADR-0039) | S | Owner |

### 4.10 Hardware (R-HW)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-HW-1 | One hardware abstraction with capability descriptors; backends are interchangeable and the UI shows only what the active backend can do (ADR-0003) | M | Own |
| R-HW-2 | The virtual layout is a backend like any other (R-SIM-1) | M | Owner |
| R-HW-3 | JMRI backend over JMRI's JSON protocol: power, turnouts, sensors, lights, signal masts, reporters, memories and throttles. Moved after 1.0, optional, on 2026-12-10 by @greluc (ADR-0025). Changed 2026-12-18 (@greluc, ADR-0031): part of 1.0, in M0c after the Z21 backend | M | Owner, JMRI |
| R-HW-4 | Direct backend for the Z21 LAN protocol, including feedback and RailCom reports it forwards, built under the Z21 conditions of O-21. Changed 2026-12-10: the LocoNet messages the Z21 tunnels follow LocoNet after 1.0 (R-HW-6, O-21). Moved after 1.0, optional, on 2026-12-10 by @greluc (ADR-0025). Changed 2026-12-18 (@greluc, ADR-0031): part of 1.0, the first backend for real hardware, in M0c | M | CP |
| R-HW-5 | Direct backend for DCC-EX over serial and TCP. Moved after 1.0, optional, on 2026-12-10 by @greluc (ADR-0025) | C | JMRI, CP |
| R-HW-6 | Direct backend for LocoNet over TCP, implemented from independent sources after O-21. Moved after 1.0 on 2026-12-10 (O-21): the research does not show that independent sources and Digitrax's patents allow a backend under GPL-3.0-or-later; until then LocoNet is reached through the JMRI backend (R-HW-3). Changed 2026-12-11 (@greluc): the JMRI backend is itself after 1.0 and optional (ADR-0025), so before 1.0 LocoNet is not reached at all. Changed 2026-12-18 (@greluc, ADR-0031): the JMRI backend comes in M0c, so before 1.0 LocoNet is reached through it | C | JMRI, CP |
| R-HW-7 | Direct backend for BiDiB, after the process its terms require (06 §3). Refined 2026-12-10 (O-21): built under the twelve conditions of its terms and released only with the working group's consent to the term "BiDiB"; without that consent, after 1.0. Moved after 1.0, optional, on 2026-12-10 by @greluc (ADR-0025) | C | CP |
| R-HW-8 | Direct backend for Märklin CS2 and CS3, after the terms of its specification are read (O-21). Moved after 1.0 on 2026-12-10 (O-21): the CAN document sits behind a licence @greluc does not accept, and the CS3 has no published document; until then through the JMRI backend (R-HW-3). Changed 2026-12-11 (@greluc): the JMRI backend is itself after 1.0 and optional (ADR-0025), so before 1.0 the CS2 and CS3 are not reached at all. Changed 2026-12-18 (@greluc, ADR-0031): the JMRI backend comes in M0c, so before 1.0 the CS2 and CS3 are reached through it as far as JMRI supports them (JMRI names the CS3 and tests the CS2, jmri.org, read 2026-12-18). Changed 2026-12-22: Märklin allows the free use of the protocol, @greluc accepted the licence, and the CS2 document is the only published one for the CS3 too (06 §3) | C | JMRI, CP |
| R-HW-9 | Direct backend for ESU ECoS, after the terms of its specification are read (O-21). Moved after 1.0 on 2026-12-10 (O-21): the terms of the description allow only client software on PC systems, which the research does not reconcile with GPL-3.0-or-later and the server variant; until then through the JMRI backend (R-HW-3). Changed 2026-12-11 (@greluc): the JMRI backend is itself after 1.0 and optional (ADR-0025), so before 1.0 the ECoS is not reached at all. Changed 2026-12-18 (@greluc, ADR-0031): the JMRI backend comes in M0c, so before 1.0 the ECoS is reached through it | C | JMRI, CP |
| R-HW-10 | Direct backend for LCC/OpenLCB | C | JMRI |
| R-HW-11 | Withdrawn (2026-12-07): "further systems by demand" no longer matches the goal of full native parity (O-19); replaced by R-HW-18 for the systems JMRI supports and R-HW-19 for the others | – | – |
| R-HW-12 | Several command stations and backends at once (for example one for driving, one for accessories, a separate feedback bus), with a map of which object uses which backend | M | CP |
| R-HW-13 | Booster management: state and short-circuit reports per power district, power on and off per district | S | CP |
| R-HW-14 | Feedback: occupancy, RailCom addresses, transponders and RFID tags, point sensors | M | JMRI, CP |
| R-HW-15 | Connections only to configured hosts and ports on a trusted LAN segment (A5); while the connection dialog is open, service discovery (mDNS) on the local link finds devices that announce themselves, and each found device is shown for the user to confirm before any connection (O-50). Changed 2026-12-11 (ADR-0026): Spurwerk Link devices on the LAN are reached only through a Noise session whose keys were paired over USB; the trusted LAN segment of A5 applies to third-party systems after 1.0. Changed 2026-12-18 (@greluc, ADR-0031): to the Z21 and JMRI from M0c. Changed 2026-12-20 (@greluc, ADR-0044): also to third-party cameras (R-HW-26), which the user enters by hand or confirms from the same discovery | M | Own |
| R-HW-16 | Generic backend for self-built nodes (Arduino, ESP32, relay boards): MQTT through brokers the user enters (O-50) and a documented serial text protocol for inputs, outputs and servos, with servo end-position calibration. Moved after 1.0, optional, on 2026-12-10 by @greluc (ADR-0025); until then self-built nodes speak Spurwerk Link (R-HW-22) | C | JMRI, CP |
| R-HW-17 | Analogue block control: track power per block through relays or PWM controllers, with the safety logic in the interlocking | C | CP |
| R-HW-18 | Native backends for every further hardware system JMRI supports (list in 02 §1.3, checked on 2026-12-07, protocols per system on 2026-12-08): LocoNet over serial, USB and Bluetooth interfaces, XpressNet with its interfaces (Lenz, Roco, Hornby, Atlas, Viessmann, ZTC), NCE, EasyDCC, SPROG, TAMS Master Control (P50X), Fleischmann Twin Centre (LocoNet), Märklin CdB CC-Schnitte (the Märklin CAN bus over USB, with R-HW-8), Uhlenbrock Intellibox serial and USB, ZIMO MX-1, Digikeijs DR5000, OpenDCC, Lionel TMCC, Wangrow System One, MRC, MERG CBUS, C/MRI, CTI Acela, Modbus, SRCP, Digi XBee, IPOCS (IPOCSMR), Raspberry Pi GPIO, X10 and Insteon power-line controllers, NAC Services RPS, Dcc4Pc, DCC Specialties, Oak Tree Systems, Protrak Grapevine, TracTronics SECSI, Maple Systems panels, RFID readers, Anyma DMX, speedometers (Bachrus, KPF-Zeller), the RailDriver and the QSI Quantum Programmer; the TCS CS-105 through LCC (R-HW-10); each after the terms of its specification are cleared (ADR-0021); after 1.0 (O-26) | C | JMRI, Owner |
| R-HW-19 | Direct backends for systems and protocols JMRI does not list, by demand (Selectrix, ZIMO ZCAN, S88 through the HSI-88 interface, the Doehler & Haass FCC); P50X belongs to R-HW-18. Corrected 2026-12-08: JMRI speaks P50X to the TAMS Master Control (02 §1.3). Changed 2026-12-18 (@greluc): the D&H FCC added after D&H allowed implementing its protocol (06 §3); the D&H Programmer is not supported, because D&H keeps its interface documentation for vendors of commercial software and private users | C | CP |
| R-HW-20 | Protocol monitor per backend: the messages sent and received, decoded where the protocol is known, filterable, and saved on request to a file the user chooses, without secrets | S | JMRI, CP |
| R-HW-21 | Configuration of LCC and BiDiB nodes, with an archive of node configurations and their differences | C | JMRI, CP |
| R-HW-22 | Devices built for Spurwerk through Spurwerk Link (ADR-0026): command stations, boosters, detectors, accessory nodes (including outputs for hobby servos, whose end positions and travel speed the user sets, where a node has them), handheld throttles (R-CTL-24) and stop inputs over USB, the LAN and the node chains behind a command station; a stop lane of its own on every transport and the heartbeat of O-45; Noise over IP after a pairing over USB; DCC-A with the addresses Spurwerk decides; firmware updates with images the user chose; each device states the stop inputs a person operates on it, and every stop it holds is reported with its cause (ADR-0032); the specification in `docs/spec/link/`. Added 2026-12-11 (@greluc). Changed 2026-12-12 (@greluc): handheld throttles. Changed 2026-12-18 (@greluc, O-69): stated stop inputs and reported stops. Changed 2026-12-21 (@greluc): servo outputs of accessory nodes | M | Owner |
| R-HW-23 | Vehicle identification on real hardware: every vehicle whose decoder reports its address through RailCom (RCN-217), locomotives and wagons alike, is identified and located per feedback section; a section that draws current while no address is heard is shown as occupied, not identified; a wagon's functions are switched through its own decoder address; the runtime groups the identified vehicles into the train that holds the Block, and the virtual layout reports the same for its vehicles. Added 2026-12-11 (@greluc) | M | Owner |
| R-HW-24 | Signal-aspect feedback: a signal reports the aspect it actually shows and every failed lamp; the control panel shows the commanded and the reported aspect; a mismatch, a report missing after the timeout or a failed lamp is a fault, and until it is cleared the interlocking and the automation treat the signal as showing its most restrictive aspect (R-SAFE-4). Spurwerk Link devices report it; a backend that cannot shows the aspect as unconfirmed (R-HW-1), and the virtual layout reports the same, including a failed lamp injected as a fault. Added 2026-12-11 (@greluc) | M | Owner |
| R-HW-25 | Order of the vehicles in a train: it comes from the train's composition as the user entered it (R-COL-5), and the identification of R-HW-23 checks it. The control panel warns when a vehicle of the composition is not heard with the train, when a vehicle outside the composition is heard with it, or when the order in which the vehicles' addresses appear in the next feedback section contradicts the composition, as far as the rate of the detector's reports resolves it; the user corrects the composition or the identification, and the check never changes the composition on its own. The virtual layout reports the same for its vehicles, including a wagon placed out of order as an injected fault. Added 2026-12-12 (@greluc) | M | Owner |
| R-HW-26 | Third-party cameras on the layout, over LAN and WLAN: RTSP 1.0 with RTP interleaved over TCP (H.264, H.265, MJPEG; H.265 shown only by builds with the Cargo feature `hevc`, which no release contains, and otherwise named in a text notice, O-93) and MJPEG or JPEG over HTTP and HTTPS; entered by hand or confirmed from the discovery of R-HW-15; the live picture in a panel (R-UI-2, R-UI-30); a camera can be tied to a place on the plan. A camera without TLS only on the trusted LAN segment of A5, with a warning about its credentials; an HTTPS camera verified as R-SEC-4 says, its certificate pinned by fingerprint when the trust store does not hold it; credentials in `store-secrets`. A camera picture is never feedback, occupancy or a safety input, and video shares nothing with the emergency-stop path or the operation runtime (ADR-0011). Desktop app only. Added 2026-12-20 (@greluc, ADR-0044); H.265 behind `hevc` since 2026-12-21 (@greluc, O-93, ADR-0047 rule 7) | S | Owner |
| R-HW-27 | Train cameras: a camera of R-HW-26 tied to a vehicle of the Collection, shown with the throttle of that vehicle or of a train it runs in (R-CTL-2). Added 2026-12-20 (@greluc, ADR-0044) | S | Owner |
| R-HW-28 | Snapshots and recordings of a camera of R-HW-26 or R-HW-27; a recording stores the camera's stream unchanged in fragmented MP4, starting with the last key frame before the user asked for it (ADR-0047); a camera snapshot is the decoded picture as PNG. Both go into folders the user chooses, outside the data root and its backups, without metadata beyond colour information or the recording's creation time; a recording ends after a length the user sets (default 60 minutes) or before less than 2 GiB stays free; a snapshot can become a Collection photo or a Project attachment through the ordinary import; the app sends neither anywhere (ADR-0048). Added 2026-12-20 (@greluc, ADR-0044); changed 2026-12-21 (@greluc, ADR-0047, ADR-0048) | S | Owner |
| R-HW-29 | Once the server variant exists (R-NF-9), it connects to cameras and relays their video to its paired clients: the camera's stream copied without decoding or re-encoding, over the TLS of `server`, on threads apart from the operation runtime and the stop listeners, with a limit of clients per camera; the camera's credentials never leave the server. Added 2026-12-20 (@greluc, ADR-0044) | C | Owner |

### 4.11 Control (R-CTL)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-CTL-1 | Control panel: a track diagram generated from the track plan or drawn on a grid, with turnouts, signals, blocks, routes, buttons, indicators and labels; usable with mouse and keyboard, and by touch as R-UI-6 states | M | JMRI, CP, LR |
| R-CTL-2 | Software throttles with function keys, several at once, and consist control | M | JMRI, CP |
| R-CTL-3 | Handheld throttles through a WiThrottle-compatible server. Moved after 1.0, optional, on 2026-12-10 by @greluc (ADR-0025) | C | JMRI |
| R-CTL-4 | A server compatible with the Z21 app and the WLANmaus, built under the Z21 conditions of O-21. Moved after 1.0, optional, on 2026-12-10 by @greluc (ADR-0025) | C | JMRI |
| R-CTL-5 | Blocks derived from feedback sections and signals and editable, with their length from the track plan | M | CP |
| R-CTL-6 | Routes generated from the topology and edited; entry-exit operation; queued route requests | M | JMRI, CP |
| R-CTL-7 | Interlocking: conflicting routes, flank protection, overlaps, locking and section-by-section release behind the train | M | CP, Own |
| R-CTL-8 | Signal systems as data (aspects, rules, speed meanings); German signals Hp/Vr, Ks, Hl, Sh and Zs including speed indicators are part of 1.0; aspects follow from the interlocking state; the data is our own, built from the ESO and DB InfraGO's Ril 301 (ADR-0021 rule 2, O-72) | M | Own |
| R-CTL-9 | Further countries' signal systems (Austria, Switzerland, Netherlands, United Kingdom, North America) | S | JMRI |
| R-CTL-10 | Signal system editor | S | JMRI |
| R-CTL-11 | Turntables and transfer tables with positions, controlled through their decoders | S | JMRI, CP |
| R-CTL-12 | Fast clock with a rate, synchronised with the clocks of command stations that have one, and clock displays | S | JMRI |
| R-CTL-13 | Web control panel for phones and tablets in the browser (O-20) | C | JMRI |
| R-CTL-14 | Sound and announcements triggered by events (station announcements, ambient sound) | C | CP |
| R-CTL-15 | CTC-style dispatcher panel (code buttons, traffic locking) | C | JMRI |
| R-CTL-16 | Cab-signalling display in the cab view | C | JMRI |
| R-CTL-17 | Lighting scenes and a day and night cycle following the fast clock, through accessory decoders, decoder functions and self-built outputs (R-HW-16) | S | CP |
| R-CTL-18 | Road vehicles with stopping places as accessories, and animated level crossings in simulation. Reworded 2026-12-19 (@greluc, O-52): "stopping places", as a stop point is the computed stop of a train (GLOSSARY) | C | CP, PP |
| R-CTL-19 | Physical control panels: buttons, switches and indicators of a built panel mapped to control panel elements through self-built nodes, BiDiB, or LCC once R-HW-10 exists | S | CP |
| R-CTL-20 | Game controllers and USB joysticks as throttles, with configurable axes, buttons and response curves | S | CP |
| R-CTL-21 | Interlocking operator styles as data packages (panel look and operating rules), German relay and electronic interlockings first, with counted auxiliary operations (substitute signal, written order) and line block | C | CP |
| R-CTL-22 | Train numbers in the control panel's blocks, stepped along with the train from train tracking and identification | S | CP |
| R-CTL-23 | Driving with simulated train mass and a brake handle in the throttle, momentum computed in the software instead of the decoder | S | CP |
| R-CTL-24 | Handheld throttles that speak Spurwerk Link (ADR-0025 rule 5), connected by cable to a Spurwerk Link device that forwards their messages: selecting a vehicle or train, speed and direction, function keys, and the state the vehicle reported; a stop key that is an emergency-stop input of its own (R-SAFE-10); a train whose throttle is lost brakes to a standstill and never resumes driving on its own (R-SAFE-3); the virtual layout offers the same throttle through the device emulator. Added 2026-12-12 (@greluc) | M | Owner |
| R-CTL-25 | Once the server variant exists (R-NF-9), its web interface serves several operating positions at once, on phones, tablets and computers: each a page of the web interface paired under R-SEC-5, with a name, the control panel of its operator area and its throttles (R-CTL-13). The positions share the operation of one layout: every command of a position, a handheld throttle (R-CTL-24) or the automation goes through the one operation runtime and the interlocking in the order it arrives and is either applied whole or refused with its reason, and every position shows the same state live, with the position that holds each train, operator area and route. No position, alone or together with others, can cause a conflict: R-CTL-26, R-CTL-27 and R-SAFE-12 set the rules, and the virtual layout tests each of them with several positions at once. Added 2026-12-13 (@greluc) | M | Owner |
| R-CTL-26 | Once the server variant exists (R-NF-9), operating positions (R-CTL-25) work with the dispatcher role and the operator areas of R-OPS-5: one position holds the dispatcher role, which passes only to a position that accepts it or, while the dispatcher's position is not connected, to a position that takes it after a confirmation; the dispatcher assigns each operator area to at most one position and holds every area that has none; only the position of an area operates the turnouts, signals and routes in it, and a route that a position sets into a neighbouring area is set only once that area's position accepts it; the routes the automation requests for automatic trains go through the interlocking alone and need no acceptance (R-CTL-27). Added 2026-12-13 (@greluc). Changed 2026-12-13 (@greluc): routes of automatic trains cross area boundaries without an acceptance | M | Owner |
| R-CTL-27 | Once the server variant exists (R-NF-9), trains pass between operating positions (R-CTL-25) only by these rules: a train is driven by exactly one throttle at a time or by the automation (R-AUT-3); the dispatcher (R-CTL-26) assigns each train to a position, and assigns a train anew only at a standstill; a handheld throttle (R-CTL-24) drives for the position the dispatcher assigns it to; at the boundary of an operator area a train in manual mode or manual with protection (R-AUT-2) passes to that area's position at a standstill or at a block boundary the interlocking accepts, once that position has accepted it, and until then the runtime stops it before the boundary (R-AUT-4); a train in automatic or timetable mode crosses the boundary without stopping and passes to that area's position as it enters, which sees it arrive; when a position's connection is lost, its trains brake to a standstill and never resume on their own (R-SAFE-3), its routes stay locked until the interlocking releases them, and only the dispatcher assigns its trains and its area anew. Added 2026-12-13 (@greluc). Changed 2026-12-13 (@greluc): only a hand-driven train stops at an area boundary; an automatic train crosses it | M | Owner |

### 4.12 Automation (R-AUT)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-AUT-1 | Automatic block-to-block train control: routes requested through the interlocking, stopping at brake and stop points computed from the speed profile and feedback | M | CP |
| R-AUT-2 | **Mixed operation:** every train has a control mode (manual or automatic, and manual with protection and timetable once R-AUT-4 and R-OPS-3 exist), so some trains are driven by hand while others run fully automatically; automatic trains treat blocks held by manual trains as occupied and never route into them (04 §4.3) | M | Owner, CP |
| R-AUT-3 | A Train changes its control mode during operation, only at a standstill or at a block boundary the interlocking accepts; a train is never controlled by a throttle and the automation at the same time | M | Owner |
| R-AUT-4 | Manual with protection: the runtime stops a hand-driven train before a signal at danger or an occupied block | S | Owner |
| R-AUT-5 | Destination-based and random runs, sequences of destinations, and staging (shadow station) management with selection rules (length, type, waiting time) | M | CP |
| R-AUT-6 | Train attributes for automation: length, type, maximum speed, direction rules, allowed and forbidden blocks | M | CP |
| R-AUT-7 | Train tracking from feedback (which train is where), detection of unexpected occupancy and, where RailCom reports it, of a train running in the wrong direction, and manual correction | M | JMRI, CP |
| R-AUT-8 | Event rules and sequences (conditions, actions, timers) without programming | S | JMRI, CP |
| R-AUT-9 | Sandboxed user scripts (O-10) that drive and switch only through the runtime and the interlocking, as an extension kind (R-EXT-16); one script language, chosen with O-10, ships with the app (O-32) | M | JMRI |
| R-AUT-10 | Learn mode: record an operator's driving and play it back | C | JMRI |
| R-AUT-11 | Deadlock avoidance when blocks and routes are allocated automatically | S | JMRI |
| R-AUT-12 | Shuttle trains, push-pull trains and reversing in terminal stations | S | CP |
| R-AUT-13 | Estimated train positions from speed profiles and commands where feedback sections are missing, shown as estimates; the interlocking and the automation never release a lock or confirm a command on an estimate (R-SAFE-4) | S | CP |
| R-AUT-14 | Coupling and splitting trains in automation at places the user defines, with the train records (R-COL-5) updated | C | CP |

### 4.13 Operations (R-OPS)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-OPS-1 | Timetables with stations, train types, stops, dwell times and days of operation; running times computed from distance and speed | S | JMRI, CP |
| R-OPS-2 | Train graph (time-distance diagram) view and print | S | JMRI |
| R-OPS-3 | Timetable-driven automation with the fast clock (control mode "timetable", R-AUT-2) | S | CP |
| R-OPS-4 | Car forwarding: industries, sidings, yards, staging, waybills and car cards, switch lists and manifests | S | JMRI |
| R-OPS-5 | Operating sessions with roles (dispatcher, yardmaster, driver) on several devices, operator areas, train reporting between areas and delays that carry over. Changed 2026-12-13 (@greluc): the dispatcher role and the operator areas become binding with the operating positions of the server variant (R-CTL-26); the rest stays after 1.0 | C | JMRI, CP |
| R-OPS-6 | Session log and statistics (punctuality, run hours that feed R-COL-3) | S | JMRI, CP |
| R-OPS-7 | Exhibition mode: unattended operation within opening hours, each opening started by a person, because track power comes on only by a user action (R-SAFE-2) and the layout never resumes driving on its own after a fault (R-SAFE-3); guest throttle sessions with limited rights (R-SEC-8) and time and without personal data; a demonstration screen | C | CP |
| R-OPS-8 | Passenger information from the timetable and live operation: departure boards in a window or on a second screen, timetable posters as PDF, small displays through self-built nodes | S | CP |
| R-OPS-9 | Timetable documents: working timetables, station timetables, posters and rolling-stock circulation plans | S | CP, JMRI |

### 4.14 Interchange (R-IO)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-IO-1 | Import XTrackCAD parameter files from the user's installation into the Catalogue | M | XTC |
| R-IO-2 | Import XTrackCAD layouts (`.xtc`, `.xtce`) into Projects | M | XTC, LR |
| R-IO-3 | OMRIF import and export | S | AR |
| R-IO-4 | Import JMRI decoder definitions, roster entries and signal systems from the user's installation | M | JMRI |
| R-IO-5 | Export plans as PDF (R-IO-12, R-IO-13), SVG and PNG; an SVG carries the title, the language and the alternative texts of its figures, and a PNG the title and the alternative text in text chunks with the language, as far as each format can hold them (ADR-0013 rule 12). Amended 2026-12-20 with @greluc's approval: the accessibility information of SVG and PNG | M | XTC, LR |
| R-IO-6 | DXF export of plan, roadbed and benchwork; DXF import of a room outline and of manufacturer turnout templates | S | XTC, PP |
| R-IO-7 | CSV import and export for lists (parts, wiring, address and route lists); the Collection's CSV is R-COL-2; every CSV file the app writes follows RFC 4180 in UTF-8 with a header row, the comma, CRLF line breaks, decimal points, the unit in the column header and no byte order mark, and the user guide shows how spreadsheet programs import it (ADR-0013 rule 11). Amended 2026-12-20 with @greluc's approval: the CSV profile | M | XTC, JMRI |
| R-IO-8 | Import of other planning programs' layouts (AnyRail, SCARM, 3rd PlanIt, RailModeller; WinTrack is R-IO-8a) only where the format is documented, or after O-21 | C | LR, CP |
| R-IO-8a | Import track plans of WinTrack 9.0 and later (`.tra`) into Projects, so that plan collections published in that format, such as manufacturers' layout suggestions, open as editable Projects. WinTrack documents no plan format (wintrack.de, checked 2026-12-17), so the format is analysed only after O-21's review covers it and an accepted ADR, and the import comes after 1.0 (O-21); pieces are matched per R-IO-17. The plan files are never committed; tests use synthetic files and, opt-in, the user's own plans. Until then a picture of such a plan serves as a scaled background (R-TRK-13) | S | Owner |
| R-IO-9 | Timetable import and export (FPLedit, XPLN, CSV, JMRI) | C | JMRI, CP |
| R-IO-10 | Export of the control configuration as a JMRI or Rocrail panel file | C | AR, PP |
| R-IO-11 | Import of control-program projects (Rocrail, iTrain, TrainController, Win-Digipet) and of command-station vehicle lists (Z21 app, CS2/CS3) for users who switch, where the format is documented or after O-21; before 1.0 only documented formats, the undocumented ones after it (decided 2026-12-10, O-21) | S | CP, Owner |
| R-IO-12 | PDF export of every document kind that a feature in the release produces, each with print preview (R-UI-7), paper size and scale, in the print style (ADR-0010); the document kinds and the requirement each belongs to are listed below this table, and each kind is due with its requirement; a layout book combines chosen documents with a cover and contents (ADR-0013) | M | Owner, XTC, LR |
| R-IO-13 | Every PDF is PDF 2.0 (ISO 32000-2) and conforms to PDF/A-4 (ISO 19005-4) for archiving and to PDF/UA-2 (ISO 14289-2) and Well-Tagged PDF (WTPDF) for accessibility and reuse, each in the edition the format register (04 §6.1) names: fonts embedded, text kept as text and drawings as vectors, a tagged structure with reading order, document language, headings, tables and an alternative text for every figure, an sRGB output intent, metadata without user names, host names or paths (R-SEC-3); on request PDF/A-4f with the document's data embedded as CSV or JSON; every export is checked against these standards by an independent validator in CI (O-39); before writing, the export dialog shows what the export check finds (a missing title or language, a figure without an alternative text that is not marked decorative) with a fix for each, and a PDF is written only when none is open; the alternative text the user gives an image of their own is stored with it and used again (ADR-0013 rules 9 and 10); the criteria of PDF/UA-2 that need a person are checked by a checklist, before 1.0 once by @greluc on the release candidate that becomes 1.0 with a layout book of every document kind and NVDA, and a finding does not hold 1.0 up (ADR-0013 rule 7, O-73). Amended 2026-12-20 with @greluc's approval: the editions of the register instead of the latest ones, the export check, the stored alternative texts and the check before 1.0 | M | Owner |
| R-IO-14 | Every file format the app writes conforms fully to its published standard or specification, in the edition the format register (04 §6.1) names with version and date checked; the editions are checked before every release, and a newer edition becomes an open point that @greluc decides; adopting it changes the register, which records which readers stay compatible, and a release conforms to the edition the register names: JSON per RFC 8259 and ECMA-404 in the stricter I-JSON profile (RFC 7493), JSON Schema for every published schema (R-DOC-3), and ZIP, Zstandard, CSV, SVG, PNG, PDF, DXF, glTF, 3MF, TOML, Fluent and every other written format; a format without a published specification is not written without an ADR; every writer has conformance tests, with an independent validator where one exists; files that only the app reads (the lock file of the data root, caches) and the logs (R-NF-22) are outside this requirement (ADR-0013 rules 1 and 2). Amended 2026-12-20 with @greluc's approval: a newer edition by decision, and the files outside the register | M | Owner |
| R-IO-15 | Withdrawn (2026-12-19): "real 3D in PDF", the model of the 3D view as an interactive 3D annotation under PDF/A-4e, dropped by @greluc (O-42); replaced by the 3D view as an image in PDF (R-IO-12, R-SCN-1) | – | – |
| R-IO-16 | Export of roster entries to JMRI, and import and export of JMRI operations files (locations, cars, trains) | C | JMRI |
| R-IO-17 | Every import shows a preview before it changes anything: what was recognised (track systems, articles, heights, layers), what will be placed, and what could not be matched; track pieces are matched to Catalogue articles by article number where the source names one, and imported as free track otherwise | M | LR, Owner |

**Document kinds (R-IO-12).** A kind is part of a release when the requirement it belongs to is;
05 checks the list in M9.

| Document kind | Requirement |
|---|---|
| A view of the layout: the 2D plan with chosen layers and overlays | R-IO-5 |
| The 3D view as an image | R-SCN-1 |
| The track plan to scale with dimensions, grid and legend | R-IO-5 |
| 1:1 templates | R-BLD-5, R-BLD-15 |
| Parts lists of track, turnouts, decoders and every other article; the shopping list | R-BLD-1, R-BLD-2, R-BLD-14 |
| Wiring, feeder, power district and feedback section lists | R-BLD-6 |
| Address plan | R-BLD-7 |
| Commissioning records | R-BLD-8 |
| Control panel diagram, signal and route tables | R-CTL-1, R-CTL-6, R-CTL-8 |
| Control panel fronts | R-BLD-12 |
| Height and grade profiles | R-TRK-7 |
| Benchwork cut lists | R-BLD-3 |
| Plan-check and electrical-analysis reports | R-CHK-7, R-ELC-3 to R-ELC-10 |
| Collection inventory; vehicle and decoder data sheets with their CVs | R-COL-1, R-DEC-4 |
| Maintenance log | R-COL-3 |
| Timetables and the train graph | R-OPS-1, R-OPS-2 |
| Car cards, waybills and switch lists | R-OPS-4 |
| Timetable posters and timetable documents | R-OPS-8, R-OPS-9 |
| Session reports | R-OPS-6 |
| Layout book | R-IO-12 |

### 4.15 User interface (R-UI)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-UI-1 | One workbench with five workspaces (Plan, Simulate, Build, Manage, Operate) that share the Project and the selection (04 §7.1) | M | Own |
| R-UI-2 | Docking layout over one or several monitors, kept per user. Under Wayland each window keeps its panels and size, the compositor places the windows and the user moves them to another monitor, and "Move to…" moves panels between windows; restore by the compositor and a drop onto another window follow once the toolkit supports them there, without a promise for 1.0 (amended by @greluc on 2026-12-20, O-89, ADR-0040) | M | CP |
| R-UI-3 | Every command reachable by keyboard; configurable shortcuts, except that the emergency-stop shortcut can be changed but never unassigned (R-SAFE-10) | M | Own |
| R-UI-4 | Screen-reader support through AccessKit; UI scale from 80 to 200 % | M | LR, Own |
| R-UI-5 | Overlays and states never rely on colour alone; patterns and labels make them readable for colour-blind users | M | Own |
| R-UI-6 | Touch operation of the control panel and throttles | S | CP |
| R-UI-7 | Print preview for every printable output | M | XTC |
| R-UI-8 | Metric and imperial units, decimal and fractional inches | M | XTC, LR |
| R-UI-9 | Guided first start: import from an XTrackCAD or JMRI installation, a sample layout, a tour | S | LR |
| R-UI-10 | Five bundled themes: Dark (the theme the app starts with), Light, High contrast light, High contrast dark and Dimmed for darkened layout rooms (O-35), with values from the design system (R-UI-23); where the platform reports them, the app follows the operating system's light or dark preference and its high-contrast setting (O-34), and where the platform hands over its contrast colours, as Windows contrast themes do, it builds a sixth theme from them at run time, System contrast (O-78) (ADR-0010). Amended 2026-12-09 with @greluc's approval: the System contrast theme (O-78) | M | Owner |
| R-UI-11 | Project templates: save a Project as a template and start from one | S | LR |
| R-UI-12 | A read-only viewer to share a Project with people who do not edit it (O-8) | C | Own |
| R-UI-13 | A simplified beginner profile of the workbench | C | PP |
| R-UI-14 | Theming: every colour, font, text size, spacing, stroke, pattern, icon and animation duration of the workbench, the plan canvas, the control panel and the 3D view comes from named design tokens, never from literal values in view code; themes are packs of token values loaded at run time and switched without a restart (ADR-0010) | M | Owner |
| R-UI-15 | Users create, install, update and remove their own themes as theme packs, from a folder or ZIP file they choose, and as packages once R-EXT-5 exists; a theme inherits every token it does not set from its base theme, so a theme that changes one colour is complete | M | Owner |
| R-UI-16 | Bundled themes meet WCAG 2.2 level AA contrast for text and components, the high-contrast themes level AAA for text, checked by `cargo xtask check`; user themes are checked on install; for the safety tokens (emergency stop, track power, short circuit, occupied, signal at danger, error findings) a theme below AA falls back to its base values; no theme removes the patterns, symbols and labels of a state (R-UI-5) or replaces the emergency-stop and track-power symbols | M | Owner, Own |
| R-UI-17 | Theme tools in the app: export a template with a comment per token, a gallery of every widget, state, canvas overlay and control panel element, a theme check (syntax, unknown and obsolete tokens, contrast) with file and line, and reload on request | M | Owner |
| R-UI-18 | A theme editor in the app: derive a user theme from the current one, change tokens with colour pickers and live preview, and save it as a theme pack | S | Owner |
| R-UI-19 | The plan canvas and the control panel can each use a theme other than the workbench's, for example a dark control panel on a second screen | S | Owner |
| R-UI-20 | Theme packs may bring fonts and icon sets under a licence that allows redistribution; icons are SVG in a restricted subset without scripts or external references | S | Owner |
| R-UI-21 | The UI and UX follow established best practices for desktop applications and the published design guidelines of each supported platform (O-36): Microsoft's "Design Windows apps", Apple's Human Interface Guidelines and, on Linux, the GNOME Human Interface Guidelines, with the design system filling and justifying what they leave open for a workbench application; ISO 9241-110, -112 and -171 serve as orientation without a conformance claim; all as found by the research of R-UI-22 and laid down in the design system (R-UI-23); usability and accessibility are acceptance criteria of every UI change, not a later polish (ADR-0012). Amended 2026-12-08 with @greluc's approval: the standards chosen after the research are named (O-36) | M | Owner |
| R-UI-22 | Before the UI is implemented beyond the M0 spike, a documented research with sources in `docs/design/`: UI and UX best practices for desktop, drawing and control applications, usability standards, the accessibility standards and legal requirements that apply to the app and its distribution, the accessibility interfaces of each platform, and how comparable tools solve the same tasks; each source in its latest version, with version and date checked; its results become requirements, the design system and the conformance target (O-36) (ADR-0012) | M | Owner |
| R-UI-23 | One design system for the whole app, developed from the research before UI decisions are made and before the UI is built, kept as a living spec in `docs/design/`: principles, the design-token set (ADR-0010), typography, layout and spacing, colour and state palettes, iconography, components with their states and their keyboard and screen-reader behaviour, interaction patterns (selection, canvas tools, drag and drop, confirmation, undo, errors, empty states, progress, notifications), control-panel and throttle patterns, the reserved safety controls, the writing style of UI texts, motion, and the brand: the logo and the app icon with their colours and wordmark (O-77); every UI element follows it, and `ui-kit` implements its components (ADR-0012). Amended 2026-12-08 with @greluc's approval: the brand is part of the design system (O-77) | M | Owner |
| R-UI-24 | The UI conforms to WCAG 2.2 level AA as interpreted for software by the W3C's WCAG2ICT Note and to EN 301 549 V4.1.1 in clauses 5, 11 and 12 as far as their preconditions apply; documents the app writes conform to its clause 10, and web pages of Spurwerk to WCAG 2.2 level AA as web content and its clause 9; no AAA success criterion is part of the target (O-36). The UI is prepared for assistive technology from the first UI: screen readers through the platform accessibility interfaces (R-UI-4), full keyboard operation with a visible focus (R-UI-3), scaling (R-UI-4), no state by colour alone (R-UI-5), high contrast (R-UI-10), and announcements of the state changes that matter in operation (occupancy, signal aspects, findings, emergency stop) (ADR-0012). Corrected 2026-12-08: the default named clause 11 "Software"; in EN 301 549 V4.1.1, the current version, it is "Non-web software" (O-36). Amended 2026-12-08 with @greluc's approval: the default became the decided target, extended by clauses 5, 9, 10 and 12 (O-36). Before each minor release the editions of the target are checked at their sources; a newer edition becomes an open point, and the target moves to it only by @greluc's decision (ADR-0012 rule 3). Amended 2026-12-20 with @greluc's approval: the check for newer editions | M | Owner |
| R-UI-25 | Everything shown or done on the plan canvas and the control panel is also reachable by keyboard and screen reader through an accessible alternative (focusable objects on the canvas, an object list, the inspector); the 3D view shows nothing that is not also available elsewhere (ADR-0012) | M | Own |
| R-UI-26 | The app follows the operating system's accessibility settings where the platform reports them: high contrast (R-UI-10), reduced motion, and text scaling between the text floor of the design system and the platform's maximum, multiplied with the UI scale of R-UI-4, so that a factor below 1.0 makes text smaller but never smaller than the floor (O-34, O-37, O-78, O-83). Amended 2026-12-09 with @greluc's approval: text scaling up to the platform's maximum (O-78). Amended 2026-12-20 with @greluc's approval: a factor below 1.0 is followed down to the text floor (ADR-0012 rule 5) | M | Own |
| R-UI-27 | Accessibility is verified: automated UI tests check names, roles, states and focus order in the accessibility tree; once testers with screen readers are available, the critical workflows (plan, wire, drive, emergency stop) are tested with the screen readers of each platform before every release (O-74); until then @greluc checks them once, on the release candidate that becomes 1.0, with NVDA and Narrator on Windows and Orca in the Linux virtual machine, and a finding becomes an issue without holding 1.0 up (O-73); each release publishes an accessibility conformance statement, a report per criterion of the conformance target with its status, how it was checked and the version in which it was last checked, that names the workflows, platforms and document kinds not tested with a screen reader and claims conformance only when every applicable criterion is met (ADR-0012 rule 6). Amended 2026-12-08 with @greluc's approval (O-73). Amended 2026-12-20 with @greluc's approval: the check before 1.0 and the form of the statement (O-73) | M | Owner, Own |
| R-UI-28 | Usability tests of the critical workflows with users, including users of assistive technology; findings become issues. Amended 2026-12-10 with @greluc's approval: moved from M (before release 1.0) to C, because @greluc is the only tester and the plan does not count on others; nothing replaces these tests before 1.0, and consent and data handling are decided before the first test with another person (O-66, O-74) | C | Owner |
| R-UI-29 | Touch and pen operation of the plan canvas: drag and drop, pinch to zoom, a long press for the context menu, and switches for multiple selection and snapping | C | Owner |
| R-UI-30 | Every window, the workbench and each floating panel window, can go full screen on a monitor the user chooses, on every platform, and returns there after a restart; when that monitor is not recognised again (it is gone, or the monitor in its place differs in size or refresh rate), the window opens as a normal window (added by @greluc on 2026-12-20, O-89, ADR-0040) | S | Owner |

### 4.16 Localisation (R-L10N)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-L10N-1 | All UI texts live in Fluent catalogues, `en-GB` and `de-DE` from the first UI milestone, never inline in view code; `en-GB` is the complete source catalogue with a translator comment per message (ADR-0006) | M | Owner |
| R-L10N-2 | Further languages are added as language packs (Fluent files and a manifest) that the app loads at run time, without code changes, a rebuild or a new release (ADR-0006) | M | XTC, LR, Owner |
| R-L10N-3 | Numbers, dates and units are formatted for the language and region of the selected language pack, from its formatting conventions | M | Own |
| R-L10N-4 | User guide in English and German | S | Own |
| R-L10N-5 | Users install, update and remove language packs themselves, from a folder or ZIP file they choose, into their data root; a user pack can override single messages of a bundled language or add a regional variant that falls back to its parent (for example `de-AT` to `de-DE`) | M | Owner |
| R-L10N-6 | Every message falls back along the pack's fallback chain to `en-GB`; the UI never shows a raw message ID; the language selector shows each language's completeness; the language changes without a restart | M | Owner |
| R-L10N-7 | Translator tools in the app: export the `en-GB` catalogue with its comments as a template, and check a pack for Fluent syntax errors, missing and obsolete messages and variables that differ from `en-GB`, with file and line | M | Owner |
| R-L10N-8 | A pack being edited is reloaded on request without restarting the app | S | Owner |
| R-L10N-9 | Languages in scripts the bundled fonts do not cover, through a font the pack brings or names; complex scripts that run left to right, and right-to-left scripts once egui supports bidirectional text (O-28, register of egui deviations in [design system 08](../design/system/08-component-format.md) §2). Amended 2026-12-09 with @greluc's approval: right-to-left scripts wait for bidirectional text in egui (O-28); until then a user pack with right-to-left text installs with a warning | S | Owner |

### 4.17 Non-functional (R-NF)

**Measuring the performance targets (O-52).** Decided by @greluc on 2026-12-19. R-NF-1, R-NF-3,
R-NF-10, R-NF-20, R-NF-21 and, since 2026-12-22, R-NF-24 are measured on the reference hardware
(A2) in the reference profile, in three runs, and each run meets its target. A frame rate counts the intervals between presented
frames with vertical sync off, at the 95th percentile, as the spikes of M0a did. Each target joins
the benchmark run that @greluc records per milestone and before every release from the milestone
that builds its function, where the median of the three runs is compared with the last recorded
result (04 §12). R-NF-19 is checked deterministically in CI on the virtual layout.

| ID | Requirement | P | Source |
|---|---|---|---|
| R-NF-1 | The plan canvas pans and zooms at 60 frames per second on a large layout (A3) on the reference hardware (A2): over a scripted pan and zoom, 95 % of the frames take at most 16.7 ms (O-52) | M | Owner |
| R-NF-2 | The UI never blocks on I/O or long computations; derived data is recomputed in the background, and a slow frame never delays a stop command (04 §5) | M | Own |
| R-NF-3 | The window is usable within 3 seconds of a cold start and within 1 second of a warm start, without a Project, on the reference hardware (A2): measured from the creation of the process to the first presented frame of the workbench in which a scripted input has been handled. A cold start is a start after a restart of the machine, other than the first start after installation; a warm start follows right after the program of a cold start has exited (O-52). Changed 2026-12-19 (@greluc, O-52): the warm start and the measurement | S | Own |
| R-NF-4 | The desktop variant runs on Windows and Linux (Wayland and X11), each on x86-64 (AMD64) and arm64, and on macOS on Apple Silicon from the first release, on each as a native program built for that CPU architecture, without an emulation or compatibility layer (such as Rosetta 2, Windows' x64 emulation on Arm or WSL) and without a browser shell; each operating system has a minimum version in the platform table below (O-40, ADR-0014) | M | Owner |
| R-NF-5 | Every function works offline | M | Owner |
| R-NF-6 | Every Project written by a released version opens in every later version (forward-only migrations, ADR-0005); an older version opens a Project of a newer schema read-only, with a message that says so | M | Own |
| R-NF-7 | Atomic save and recovery after a crash, with an autosave that the user switches on and off and configures: the interval and how many earlier versions its ring keeps per Project; on by default, with an interval of 10 minutes and 5 earlier versions per Project (decided 2026-12-09, O-43). Autosave writes snapshots of every open Project and of the Collection with unsaved changes into the data root (R-NF-14), never into the user's Project file or over the saved Collection (ADR-0023); after a crash the app offers the newest snapshot, and the user can open any earlier version in the ring. Switching autosave off says that a crash then loses every change since the last save (04 §6) | M | XTC, LR, Owner |
| R-NF-8 | Undo and redo across all facets of a Project (04 §4.5) | M | XTC |
| R-NF-9 | The operation runtime runs headless as the server variant (for example on a single-board computer at the layout) with the `server` as its interface; platforms and packages: R-NF-12 | C | Own |
| R-NF-10 | The live electrical analysis shows the result of an edit within 100 ms on a large layout (A3) on the reference hardware (A2), measured from the edit command to the updated result at the 95th percentile of a fixed scripted series of mixed edits (insulated joints, feeders, turnout positions) (O-52). Changed 2026-12-19 (@greluc, O-52): the percentile and the series of edits | M | Own |
| R-NF-11 | A browser version with the full feature set, after 1.0; until then the architecture keeps it possible (platform services behind ports, 04 §8, O-8) | C | Owner |
| R-NF-12 | Once the server variant exists (R-NF-9), it runs on Linux as a native program for each CPU architecture of the platform table, is used through the network services of `server` (for example the web control panel, R-CTL-13), and is packaged as a DEB package and an OCI container image that runs in Docker and Podman (no Flatpak; Flatpak is for the Linux desktop app, R-NF-13). Every package keeps R-SEC-5 (the documented container start publishes ports on the host's loopback address only), R-SAFE-2 and the hard requirements R-SAFE-8 to R-SAFE-11 with the inputs it has, and is a release artefact under R-SEC-6 (04 §8, ADR-0014) | M | Owner |

**Platform table (R-NF-4, R-NF-12).** The minimum versions of the desktop variant were decided by
@greluc on 2026-12-08 (O-40); the server variant's are fixed with R-NF-9 (O-75). They come from
the vendors' support lifecycles and the floors of the toolchain and the graphics stack read at the
source, and are re-checked before every release. A minimum version is raised with the first
release after its vendor ends security updates for it (ADR-0014 rule 2). The CPU architectures
were decided by @greluc on 2026-12-07. The headless build of R-COL-13 ships as
`spurwerk-headless` in every desktop package except the AppImage and has the minimum versions of
the desktop variant (ADR-0014 rule 1, decided by @greluc on 2026-12-20).

| Variant | Operating system | CPU architectures | Minimum version |
|---|---|---|---|
| Desktop | Windows | x86-64 (AMD64) and arm64 | Windows 11 version 24H2 (build 26100), Enterprise LTSC 2024 included |
| Desktop | Linux with Wayland or X11, as a Flatpak, an AppImage, a DEB package or an RPM package | x86-64 (AMD64) and arm64 | DEB package: Debian 13 and Ubuntu 26.04. RPM package: Red Hat Enterprise Linux 10 and Rocky Linux 10. AppImage: all four; its program and that of both packages needs at most glibc 2.39. Flatpak: the Freedesktop runtime 26.08. Kernel: that of each of these releases |
| Desktop | macOS | arm64 (Apple Silicon); Intel Macs are not a target | macOS 26 |
| Server | Linux: DEB package, OCI container image | x86-64 (AMD64) and arm64 | Fixed with R-NF-9 (O-75): Debian releases of the DEB package, container base image |

Security updates of the desktop minimum versions, checked at the vendors on 2026-12-08:

| Minimum version | Security updates until | Source |
|---|---|---|
| Windows 11 24H2 | 2027-10-12 for Enterprise and Education, 2029-10-09 for Enterprise LTSC 2024; ended for Home and Pro | Microsoft, Windows 11 release information |
| macOS 26 | No date published; last patched on 2026-11-09 | Apple security releases |
| Debian 13 | 2028-08-09, then LTS until 2030-06-30 | Debian |
| Ubuntu 26.04 | End of standard support in May 2031 | Ubuntu release cycle |
| Red Hat Enterprise Linux 10 | Full support until 2030-05-31, maintenance support until 2035-05-31 | Red Hat product life cycles |
| Rocky Linux 10 | General support until 2030-05-31, security support until 2035-05-31 | Rocky Linux release notes |

The Flatpak moves to a newer Freedesktop runtime before 26.08 reaches its end of life. Red Hat
Enterprise Linux 10 and Rocky Linux 10 ship no X server apart from Xwayland, so the app runs there
on Wayland. The graphics floors of the stack (wgpu 30, ADR-0001), confirmed by the M0
spike: Direct3D 12 at feature level 11_0 with resource binding tier 2 on Windows, Metal on macOS,
a conformant Vulkan 1.1 driver (or Vulkan 1.0 with two extensions) on Windows and Linux, and
best-effort fallbacks to OpenGL 3.3 on Windows and OpenGL ES 3.0 on Linux. The sources:
[the research of O-40](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/minimum-os-versions/docs/research/minimum-os-versions.md)
and ADR-0014.

**Reference hardware and test machines (A2, O-52, O-73).** Decided by @greluc on 2026-12-08. The
reference hardware is the machine on which the performance targets and the emergency-stop budget
are measured; a test machine is a machine, virtual machine or hosted CI runner on which a desktop
target is checked for function, minimum version and accessibility. One machine may hold both
roles.

The reference hardware is an x86-64 desktop under Windows 11 with an AMD Ryzen 9 9950X3D (16
cores, 32 threads), 96 GB of RAM, the processor's integrated AMD Radeon graphics and an NVIDIA
GeForce RTX 5090. It measures in the **reference profile**, which approximates a mid-range laptop:
rendering on the integrated GPU, the process limited to four cores with eight threads, processor
boost off, and a 1920 × 1080 window at 100 % scale. The first spike that measures verifies how each
setting is applied and writes it into the runbook: the plan canvas spike did so on 2026-12-18, in
[the reference profile procedure](../runbook/reference-profile.md). There, as @greluc chose on
2026-12-18, the four cores lie on the die without 3D V-Cache, a power scheme of its own switches
the boost off for the run, and the frames reach the monitors on the RTX 5090 through a copy
across the two adapters.

| Desktop target | Reference hardware | Test machine | Manual screen-reader check |
|---|---|---|---|
| Windows, x86-64 | The desktop, in the reference profile | The desktop (Windows 11 26H2); for the minimum build 26100 the hosted Windows Server 2025 runner, which shares it with Windows 11 24H2 (O-68) | Narrator and NVDA in the AccessKit spike, by @greluc (O-37) |
| Windows, arm64 | None; performance is not measured | Hosted CI runner with Windows 11 25H2 (O-68) | None |
| Linux, x86-64, Wayland and X11 | None; performance is not measured | A virtual machine on the desktop, set up in the text and theme spike (O-28, O-34) on 2026-12-09: VirtualBox 7.2.22, which runs there through the Windows Hypervisor Platform because Hyper-V is active, with Debian 13.8, GNOME 48 in a Wayland and an X11 session, Orca, two virtual monitors and audio, and software rendering through Mesa, because 3D acceleration fails under this backend (chosen by @greluc on 2026-12-09). Changed 2026-12-18: VirtualBox 7.2.24 with Debian's kernel 6.12.122, one virtual CPU, no paravirtualisation interface and the HPET as clock source (`clocksource=hpet`), because the guest calibrates its timestamp counter about five times too low under this backend and with four virtual CPUs froze under load (O-37); hosted CI runners with Ubuntu 26.04 and containers of Debian 13 and Rocky Linux 10 (O-68) | Orca in the AccessKit spike (O-37) |
| Linux, arm64 | None; performance is not measured | Hosted CI runners with Ubuntu 26.04 and containers of Debian 13 and Rocky Linux 10 (O-68) | None |
| macOS, arm64 | None; performance is not measured | Hosted CI runner with macOS 26 (O-68) | None; VoiceOver waits for a Mac (O-74) |

Hosted CI runners run automated builds, installation checks and UI tests only. A container has no
desktop session: it runs the install, update, uninstall and leftover checks of the DEB package, the
RPM package and the AppImage (ADR-0015 rule 9). Red Hat Enterprise Linux 10 is checked through
Rocky Linux 10, which is designed to be bug-for-bug compatible with it. No test machine runs
Windows 11 24H2 on arm64; each release's notes say so (O-40). On the hosted Windows arm64 runner
no process can take the foreground, so a UI test that needs window activation can fail there
only (O-68). Milestone
acceptances check accessibility automatically, with the accessibility-tree tests and the PDF
validators. The screen-reader tests before each release and the human checks of exported PDFs
wait for testers with screen readers, VoiceOver also for a Mac (O-74); testers who join test on
their own machines, and the runbook records per test only the platform, the screen reader and its
version.

**Installation, data, updates and backups (R-NF-13 to R-NF-18).** How these work per platform and
package: 04 §6, §8.1 and ADR-0015.

| ID | Requirement | P | Source |
|---|---|---|---|
| R-NF-13 | Every desktop platform gets an installer; Windows and Linux also get a portable version, macOS none (decided by @greluc on 2026-12-19, O-25, ADR-0035). The installer installs per user without administrator rights (machine-wide where the package format offers it, except the Windows MSI, which installs per user only; the DEB and RPM packages always install machine-wide with administrator rights, as their format requires) and registers only the file types `.spwk` and `.spwkpkg` (ADR-0024) with the identifiers of ADR-0038, the launcher entry and its uninstall entry, in the Windows MSI one value per component under `HKCU\Software\Spurwerk` as that component's key path and its folder in the user's `PATH` (ADR-0035 rule 2, decided by @greluc on 2026-12-19; one value per component as ICE38 requires, amended by him on 2026-12-20, O-91, ADR-0038) with the journal of its `PATH` helper under `HKCU\Software\Spurwerk-Installer` (`HKCU\Software\SpurwerkPrerelease-Installer` for a pre-release; added by @greluc on 2026-12-20, ADR-0043), and in the DEB and RPM packages one udev rule that gives the logged-in user access to Spurwerk Link devices (ADR-0026, added by @greluc on 2026-12-11), from the first release after a Spurwerk Link device has a product ID of pid.codes and never for a test ID (ADR-0042, amended by @greluc on 2026-12-20, O-84): no service, autostart, driver or other system change. The portable version runs without installation from any folder the user can write to, a removable drive included (on Linux one whose file system keeps the execute permission, such as exFAT, NTFS or ext4, not FAT32, as @greluc decided on 2026-12-19 after the AppImage spike, O-25), and writes nothing outside its folder apart from what the operating system or a graphics driver writes on its own (R-NF-14): no file type, launcher entry, registry entry or data root elsewhere. If it cannot create or write its data folder, it names the folder and exits without writing anywhere, never falling back to the data root of an installation (amended by @greluc on 2026-12-20, ADR-0015 rule 4). On Linux the desktop app ships as a Flatpak, an AppImage, a DEB package and an RPM package, and the AppImage is the portable version (decided by @greluc on 2026-12-08, the RPM package added by him the same day with O-40; O-58, ADR-0014 rule 3); the AppImage's portable check was met on 2026-12-19 (ADR-0015 rule 4). On Windows the installer is a per-user MSI and the portable version a ZIP archive; on macOS the installer is a DMG; no further Linux format is planned for 1.0 (ADR-0035) | M | Owner |
| R-NF-14 | Everything the app writes for a user lives under one data root per user and installation (one folder per platform, O-43): settings, Collection, Catalogue, user language packs, themes and other packages, extensions and their data, autosave versions, safety copies, logs and caches (corrected 2026-12-20: the list named backups, which are saved where the user chooses, R-NF-17). A data root chosen by override must be a missing or empty folder or a data root already, and the default data root lists it if it exists (amended by @greluc on 2026-12-20, ADR-0015 rule 1). The app writes nothing to the Windows registry (apart from what the installer registers, R-NF-13), to other folders of the user profile or to system folders, and nothing into the installation directory except the data folder of the portable version. Project files and exports are files the user saves where they choose, by default in the user's documents folder. What the operating system or a graphics driver writes on its own (for example shader caches, the system file dialog's recent-files list, or the window state a Wayland compositor keeps to restore the app's windows, O-89) is avoided where the app can and listed in the user guide | M | Owner |
| R-NF-15 | Uninstalling leaves nothing behind: it removes the program, its file types, launcher and uninstall entries (on Windows also its registry values and `PATH` entry, R-NF-13, but not the default values of the extension keys `.spwk` and `.spwkpkg`, which stay as Microsoft advises, in case another app has taken an extension over; amended by @greluc on 2026-12-20, O-91, ADR-0038; nor the journal of the `PATH` helper, which the helper keeps by design, nor an entry for the program folder that was in `PATH` before the install, which stays the user's; amended by @greluc on 2026-12-20, ADR-0043), then asks whether to delete the data root as well, with "delete" preselected, offers a backup of it first (R-NF-17), and with a yes deletes it completely; an unattended uninstall deletes it unless a documented option keeps it, and an uninstall that is part of an update never touches it (R-NF-16, O-43). Removing a pre-release deletes only its own folder, never a release's data; the removal also offers the data roots chosen by override that the default data root lists, none preselected, and an unattended uninstall leaves those; a data root that another running process holds is never deleted (amended by @greluc on 2026-12-20, ADR-0015 rules 6 and 10). Project files and exports saved elsewhere stay the user's. Where there is no uninstaller of ours (macOS, the Flatpak, the AppImage, the desktop DEB package, the RPM package, the portable version), the app offers the same removal of its data root as a command, and the user guide names the remaining step: `flatpak uninstall --delete-data` for the Flatpak, deleting the file for the AppImage, removing the package for the DEB and RPM packages, which leaves each user's data root to that command. A test after uninstall finds no file, folder or registry entry of the app apart from those two default values and the helper's journal on Windows and the items that R-NF-14 lists as written by the operating system or a graphics driver (O-43) | M | Owner |
| R-NF-16 | A newer version installs over an existing installation without uninstalling first, in the same installation scope, and never changes the data root during installation; the portable version is updated by replacing its program files and keeps its data folder. On its first start the new version takes over settings, Collection, Catalogue, installed packages and all other data of the data root through forward-only migrations tested from every released version, after saving the previous state as a safety copy in the data root; a failed migration leaves the data unchanged and says so. Projects of every released version open as R-NF-6 states. An older version never overwrites data of a newer schema: it opens it read-only or offers the safety copy of its own version | M | Owner |
| R-NF-17 | Backup and restore of all data and settings: the user saves the whole data root or chosen parts of it (settings, Collection, Catalogue, packages and extensions with their data) and, if they choose, Project files (the recent Projects or chosen folders) as one backup archive, and restores all of it or chosen parts on the same or another computer, between the installed and the portable version and across platforms. Before a restore the app shows what the backup holds, checks its integrity and saves the current state, so a restore can be undone; a damaged backup changes nothing; restored Projects go to a folder the user chooses and never overwrite a file without asking. The archive has a schema version and is migrated like the data root; secrets such as pairing tokens are left out | M | Owner |
| R-NF-18 | Automatic backups (R-NF-17) that the user switches on and off and configures: when they run (on a schedule or when the app closes), the target folder (for example an external drive), what they include and how many are kept. They stay off until the user chooses a target folder, and a missed or failed backup is reported, never silent. A target inside the data root is refused (amended by @greluc on 2026-12-20, ADR-0015 rule 7) | S | Owner |

**Performance targets and logs (R-NF-19 to R-NF-22, R-NF-24).** The targets are measured as
stated at the start of this section (O-52).

| ID | Requirement | P | Source |
|---|---|---|---|
| R-NF-19 | Automatic stopping accuracy: on the virtual layout, a train under automation (R-AUT-1) brings the front of its leading vehicle, in its direction of travel, to a standstill within 1 m in the prototype of its computed stop point, converted with the scale: 11.5 mm in H0, 6.25 mm in N, 4.5 mm in Z, 44.4 mm in G at 1:22.5. Every stop of a fixed set of scenarios (decoders, approach speeds, momentum, hauled and propelled trains) meets it, checked deterministically in CI on the virtual layout in fast-forward with every reaction of the runtime delayed by the maximum of R-NF-20 (O-52). Changed 2026-12-19 (@greluc, O-52): the value and its measurement | M | Own, CP |
| R-NF-20 | Runtime reaction: with 50 trains running on a large layout (A3) on the virtual layout, 99 % of the feedback events lead to the command they cause within 10 ms and none takes longer than 50 ms, on the reference hardware (A2) over a scripted session of 10 minutes, measured from the virtual layout's feedback event to the arrival there of the command it causes: the commands of the interlocking and, once it exists, of the automation (O-52). Changed 2026-12-19 (@greluc, O-52): the value and its measurement | M | Own |
| R-NF-21 | The 3D view (R-SCN-1) keeps 60 frames per second on a large layout (A3) with terrain on the reference hardware (A2): with the terrain, 900 structures and 11,250 trees of the 3D view spike (04 §7.3) and 50 running trains of 10 textured vehicles each, every vehicle casting its shadow, 95 % of the frames take at most 16.7 ms over a scripted orbit, fly-over, walk-through and cab ride at 4× multisampling (O-52). Changed 2026-12-19 (@greluc, O-52): the value and its measurement, fixed now instead of before M8 | S | Own |
| R-NF-22 | Local logs: the app logs into its data root (R-NF-14), as UTF-8 text with one event per line in a line format that 04 describes, rotated and limited in size, free of personal data and secrets, and never sends them anywhere; the user can open and delete them and passes them on only by choice. Amended 2026-12-20 with @greluc's approval: the line format (ADR-0013 rule 2) | M | Own |
| R-NF-23 | One running instance per data root: a second start with the same data root tells the user that the app is already running with it and exits without changing anything, and a crash leaves no lock behind (ADR-0015 rule 10, O-9). The headless build takes the same lock, and a data root or pre-release folder is deleted only under its lock, so one in use is left untouched and named (amended by @greluc on 2026-12-20) | M | Own |
| R-NF-24 | Camera view (R-HW-26): on the reference hardware (A2), with emulated cameras that each send 25 frames per second in H.264 High or MJPEG, every camera shows at least 24.5 frames per second and no frame is dropped before its decoder. From the moment the client hands over a complete frame to the end of the GPU work that draws it, 95 % of the frames take at most 50 ms with nine cameras at 1920 × 1080 or one at 3840 × 2160, and at most 120 ms with four at 3840 × 2160. The desktop composition and the monitor are not included. H.265, which no release contains, has no target (ADR-0047 rule 8, O-52). Added 2026-12-22 (@greluc) | S | Owner |

### 4.18 Security and privacy (R-SEC)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-SEC-1 | No account, cloud, telemetry, analytics, crash reporting or remote logging; network traffic only to the destinations of the data-flow inventory (04 §9.3) | M | Owner |
| R-SEC-2 | Every parser of untrusted input has limits for size (compressed and decompressed), count and depth and a fuzz target; a path from an archive is never used as a file path | M | Owner |
| R-SEC-3 | Saved Project files and exported files carry no user names, host names, absolute local paths or other hidden metadata; files attached to a Project are embedded (R-TRK-12, R-TRK-13), and hardware connections live in the settings, not in the Project (04 §2). Amended 2026-12-20 with @greluc's approval: an attachment is named by the hash of its content, not by its file name; an attached image loses its embedded metadata except orientation and colour profile; any other attached file keeps its own metadata, and the app says so when it is attached (ADR-0005 rule 3). A backup (R-NF-17) is the user's own copy, not an export: it keeps the configured hardware hosts and the paths of the Projects it holds, and the app says so before saving it | M | Own |
| R-SEC-4 | TLS wherever a peer offers it, verified with the operating system's trust store or a pinned certificate; peers without TLS are reached only on the trusted LAN segment of A5. Changed 2026-12-11 (ADR-0026): Spurwerk Link devices over IP use a Noise session instead of TLS. Changed 2026-12-21 (@greluc, ADR-0046): TLS through `rustls` with `aws-lc-rs`, verified by the operating system; on Linux its trust store is the system's CA files, without revocation checking, which the user guide states; on Windows and macOS the operating system may fetch revocation data and certificates (04 §9.3 D9); a pinned certificate is checked against the pin alone | M | Owner |
| R-SEC-5 | Every network service of the product (WiThrottle, Z21, web) is off by default and bound to loopback until the user enables the LAN; pairing token and rate limits; an mDNS advertisement of a service only with a switch of its own, off by default, and only while the service runs and is reachable on the LAN (O-53) | M | Own |
| R-SEC-6 | Signed release artefacts and an SBOM per release: a CycloneDX SBOM and Sigstore Cosign signatures (O-46) | M | Owner |
| R-SEC-7 | Once user scripts exist (R-AUT-9), they are extensions (R-EXT-16) and run in the sandbox of R-SEC-9, without file system or network access, acting only through the runtime and the interlocking | M | Own |
| R-SEC-8 | Optional operator roles for club sessions: guests drive but cannot change the configuration; the roles of R-OPS-5 and the guest sessions of R-OPS-7 build on them. Changed 2026-12-13 (@greluc): the rights of the dispatcher and of the positions of operator areas (R-CTL-26, R-CTL-27) become binding with the operating positions of the server variant | C | JMRI |
| R-SEC-9 | Once extensions exist (R-EXT-6a), they run in the sandbox of 08 §6: no file system, network, processes, threads or wall-clock time; limits for memory, operations and time per call; only the capabilities the user granted; a failing extension is stopped and switched off without affecting the rest of the app | M | Own |
| R-SEC-10 | Once extensions or companion programs exist (R-EXT-6a, R-EXT-20), each sees only the data its capabilities grant; the Collection, which holds personal data, needs its own capability; extensions get no user names, host names, paths, environment, clipboard or screen (08 §11) | M | Own |
| R-SEC-11 | An update check the user switches on: off by default; when on, one anonymous request to the project's release feed at start, showing a newer version and where to get it; it never downloads or installs anything (O-13, 04 §9.3 D3) | S | Owner |
| R-SEC-12 | Release builds are reproducible: the same source, lock file and toolchain give bit-identical artefacts, checked in CI by an independent second build (O-51) | M | Owner |

### 4.19 Operational safety (R-SAFE)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-SAFE-1 | Withdrawn (2026-12-08): it repeated the hard requirements in a weaker form ("a priority path to every backend"); replaced by R-SAFE-8 to R-SAFE-10 | – | – |
| R-SAFE-2 | No track power at startup unless the user switches it on | M | Own |
| R-SAFE-3 | On connection loss the emergency stop is triggered for the whole layout and automation stops; the lost backend receives the stop when its link returns, also after a release in between, and nothing resumes driving on its own. When a connection counts as lost and when the stop is triggered is R-SAFE-13. Changed 2026-12-20 (@greluc, ADR-0011): the emergency stop for the whole layout as a fixed rule, instead of a configured safe state whose default stopped only automation | M | Owner |
| R-SAFE-4 | Automation treats a command as done only when feedback confirms it, or as a fault after a timeout | M | CP, Own |
| R-SAFE-5 | Speed limits and safety settings can only be made stricter by settings | M | Own |
| R-SAFE-6 | The documentation states that the software is not a safety device and that the layout's own protection stays the last line | M | Own |
| R-SAFE-7 | Once extensions or companion programs exist, none of them switches track power on, loosens a safety limit, or delays or releases an emergency stop; their commands go through the runtime and the interlocking with a rate limit, only while the user has switched them on for the operating session; when one fails or is switched off, the runtime stops the trains it directed (08 §9.3) | M | Own |
| R-SAFE-8 | **Hard requirement.** The emergency stop works under all circumstances: in every workspace, mode and state of the app (during dialogs, saving, loading, imports, long computations, high load, in safe mode, with any theme, language pack, setting, package or extension), and nothing can block, delay, suppress, override, hide or release it: no other part of the app, no automation, script, extension, companion program, network client, setting or failing component. It is never optional, needs no confirmation and is released only by an explicit action of the user (ADR-0011) | M | Owner |
| R-SAFE-9 | **Hard requirement.** The emergency stop has a path of its own from every input to every connected command station and booster that shares no thread, lock, queue or rate limit with other work: each input reaches the latch through a channel of its own; a stop message from a network client is recognised before any queue or rate limit; the latch hands the stop to every backend without waiting on any one of them, and each backend writes it through a writer of its own ahead of every queued command. It reaches all connected backends at once with the effect of O-38, the stop to the locomotives before track power off, and is repeated until feedback confirms it or the connection counts as lost; a command station or booster that connects while it is triggered receives it before any other frame; until the release every backend drops queued drive and track-power commands and refuses new ones; the UI shows for each backend whether the stop is confirmed (ADR-0011). Changed 2026-12-20 (@greluc, ADR-0011): a backend that connects during the stop | M | Owner, Own |
| R-SAFE-10 | **Hard requirement.** Several independent inputs trigger the emergency stop: an on-screen control in every workspace and every window that shows or controls operation that no dialog, menu or view covers or disables; a keyboard shortcut that works wherever the focus is and can be changed but never unassigned; handheld throttles (R-CTL-24, after 1.0 also R-CTL-3 and R-CTL-4) and, after 1.0, the stop control on every page of the web interface (O-48); dedicated stop devices read outside the UI thread, which are USB push buttons and foot switches at the computer and buttons of game controllers assigned as a stop, a device that types a key only where it is read outside the UI thread (on Windows, which opens devices of the keyboard and mouse classes exclusively for itself, a stop device therefore reports a HID usage of its own; @greluc, 2026-12-21), and losing an enabled one triggers it; every stop that a connected device or command station holds and reports without Spurwerk having sent it, its stop loop and stop keys among them (ADR-0032); and stop requests of extensions and companion programs, which can trigger it but never release it. A watchdog triggers it when the UI (3 s) or the operation runtime (1 s) stops responding during operation, and a backend switches on the command station's own connection watchdog where the hardware offers one, so the layout stops when the app is lost; where Spurwerk sets that watchdog's limit, the latch thread drives its heartbeat, every 200 ms with a stop after 1 s without one (O-45). While track power is on and no input outside the UI thread is enabled, the desktop shows a lasting notice; a Spurwerk Link device counts when it states a stop input that a person operates, a Z21 or a command station behind JMRI once the user confirms that a stop key of it is within reach; the server variant switches track power on only while a stop input that a person can operate is enabled (ADR-0011, ADR-0014, ADR-0032). Changed 2026-12-12 (@greluc): handheld throttles of Spurwerk Link. Changed 2026-12-18 (@greluc, O-69): the classes of stop devices, a lost stop device and the stops the hardware reports. Changed 2026-12-20 (@greluc, ADR-0011): the control in every window that shows operation (ADR-0033), the web interface after 1.0 | M | Owner, Own |
| R-SAFE-11 | **Hard requirement.** The emergency stop is proven by fault-injection tests (R-SIM-10) in CI against the virtual layout and in every backend's contract suite: blocked UI thread, hung runtime, full command queues, a flooding or hanging network client and, once they exist, extension, high load, and quitting, disconnecting and a lost connection (R-SAFE-13). From input to the stop's arrival at the command station, or at JMRI for the JMRI backend, it stays within a latency budget of 50 ms, an upper bound set by @greluc (O-45) that M0c confirms by measurement on the reference hardware (A2, O-52); for a watchdog the budget counts from the moment the heartbeat is overdue, and for the end of supervision from its trigger (R-SAFE-13); CI checks every change against a CI-specific bound with repeated runs, and the reference hardware checks the budget before every release. The user guide states its limits (no software stops a layout when the computer, its power supply or the connection fails) and that a physical stop on the command station or booster within reach stays necessary (R-SAFE-6). Changed 2026-12-18 (@greluc, ADR-0031): the budget is confirmed in M0c, which builds the path before the Z21 backend, instead of M4. Changed 2026-12-19 (@greluc, O-45): the budget counts to the stop's arrival, not to its write, because a stop cannot overtake frames already below the app. Changed 2026-12-20 (@greluc, ADR-0011): the end of supervision in the suite and the budget | M | Owner, Own |
| R-SAFE-12 | Once the server variant exists (R-NF-9), the emergency stop with several operating positions (R-CTL-25): every position triggers it (R-SAFE-10); only the position that triggered it releases it, and a stop triggered by a handheld throttle, a stop device or a watchdog, or by a position that is no longer connected, is released by any position after a confirmation; switching track power on after a stop, or after a position switched it off, follows the same rule; every position shows which input triggered the stop, which position released it and which switched track power on. The rule only narrows who releases under R-SAFE-8 and never delays a trigger; a release at a position is the explicit action of its user. Added 2026-12-13 (@greluc) | M | Owner |
| R-SAFE-13 | When Spurwerk ends its control of a backend whose layout runs on without it (every backend but the virtual layout) while that backend's track power is on or unknown, it triggers the emergency stop for the whole layout. Quitting the desktop app asks once and triggers it on confirmation, before the running calls end; a logoff or shutdown of the operating system and an ordered shutdown of the server variant trigger it without asking. Disconnecting a backend asks once and triggers it on confirmation. A lost connection triggers it when the backend's last reported track power was on or unknown; a connection counts as lost when its peer has not answered for 3 s (O-45), a limit settings can only shorten. A connection closes, and the app ends, only once its backend has confirmed the stop or counts as lost. While the emergency stop is triggered, quitting and disconnecting ask nothing more; without track power on such a backend, nothing is triggered. The latency budget of R-SAFE-11 counts from the confirmation, the operating system's notice or the moment the connection counts as lost (ADR-0011 rule 11). Added 2026-12-20 (@greluc) | M | Owner |

### 4.20 Documentation (R-DOC)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-DOC-1 | User guide for every workspace, with tutorials | M | XTC, JMRI |
| R-DOC-2 | Context help in the app, linked to the guide | S | XTC, LR |
| R-DOC-3 | Published JSON Schemas of the Project format and the interchange formats | S | Own |
| R-DOC-4 | Hardware compatibility list with the tested backends and their capabilities, and the models of command stations, devices, handheld throttles and stop devices that passed an opt-in run on real equipment. Changed 2026-12-18 (@greluc, O-69): the models tested on real equipment | M | JMRI |
| R-DOC-5 | Migration guides for users of TrainController, XTrackCAD, JMRI and LiveRail | S | Owner |
| R-DOC-6 | A user-guide chapter "Adding a language" (export the template, translate, check, install, share, contribute upstream) and a "Translations" section in `CONTRIBUTING.md` on how a pack becomes a bundled language (ADR-0006) | M | Owner |
| R-DOC-7 | A user-guide chapter "Packages and extensions" (install, update, remove, signatures, licences; capabilities, safe mode and quarantine once extensions exist); with the development kit (R-EXT-13) a developer guide "Writing an extension" and the generated API reference; with the integration API (R-EXT-20) its protocol reference (ADR-0008, ADR-0009) | S | Owner |
| R-DOC-8 | A user-guide chapter "Creating a theme" (export the template, edit or use the theme editor, check, install, share) and a "Themes" section in `CONTRIBUTING.md` on how a theme becomes a bundled theme (ADR-0010) | M | Owner |
| R-DOC-9 | The user guide and the context help meet the accessibility target of R-UI-24 for their form: the guide read as HTML as web content, the context help as part of the app, a PDF edition as a document (O-36); they have structure, text alternatives for images and are readable without colour, and they have a chapter "Accessibility" on the app's accessibility features and settings, how to use them and how to get support for them (EN 301 549 V4.1.1 clause 12.3) (ADR-0012). Amended 2026-12-08 with @greluc's approval (O-36) | M | Owner |

### 4.21 Modularity and extensibility (R-EXT)

| ID | Requirement | P | Source |
|---|---|---|---|
| R-EXT-1 | Every kind of pluggable function has one extension point, listed with its port and contract suite in 07 §3.1 (hardware backends, connections, importers, exporters, plan-check rules, assistants, event-rule conditions and actions, simulation models, client protocols, Depot inventory exchange, storage, platform services, UI contributions and data kinds). The binary composes implementations explicitly so that adding or removing one touches no other implementation (ADR-0007, 07 §3). Added 2026-12-17 (O-86). The Depot port is internal and closed to extensions (R-COL-11 to R-COL-13). | M | Owner |
| R-EXT-2 | Every extension point has a contract test suite that every implementation, built in or extension, passes | M | Own |
| R-EXT-3 | Optional components can be left out of a build (feature sets `full`, `headless`, `minimal`) and switched on and off in the settings, which takes effect at once; a component being switched off takes no new call and goes off once its running calls end, each of which the user can cancel; a component that is off starts no thread, opens no connection and shows no UI; the safety core is never optional (07 §2.4, ADR-0007); part of 1.0 (O-32). Amended 2026-12-20 (ADR-0007): switching takes effect at once and waits for running calls | M | Owner |
| R-EXT-4 | A component list shows every built-in component, package and extension with version, licence, origin, capabilities and state; part of 1.0 (O-32) | M | Own |
| R-EXT-5 | Packages: one envelope with a manifest (ID, version, kinds, licence, requirements, dependencies) for all content distributed outside a release; installed, updated with the previous version kept, and removed by the user from a file or an index (R-LIB-8); format ADR-0024 (O-29); part of 1.0 (O-32) (ADR-0008) | M | Owner |
| R-EXT-6 | Sandboxed extensions in code that can extend every activity (planning, Catalogue, checks, electrical design, simulation, building, 3D, Collection, decoders, control, automation, operations, interchange, user interface; 08 §3), written in any language that compiles for the sandbox and installed by the user; protocol drivers only after an ADR of their own; sandbox technology O-10; stage 1 is R-EXT-6a, the further kinds come after 1.0 (O-32, ADR-0008) | C | Owner, JMRI |
| R-EXT-6a | Stage 1 of R-EXT-6 (08 §15): sandboxed extensions for plan-check rules, importers, exporters, assistants and lists, installed by the user from a file or an index (O-30, O-32) | M | Owner |
| R-EXT-7 | Once extensions exist, each declares its capabilities from a fixed list; the user grants them at install in plain language, marked by risk, and can revoke them; an update that needs more asks again (08 §7) | M | Own |
| R-EXT-8 | Once extensions exist, they never draw: they declare views, canvas tools and contributions that the app renders with its own widgets, keyboard and screen-reader support; emergency stop and track power are reserved, and every extension element carries an origin mark; texts are Fluent messages under the package ID with fallback to the extension's source language (08 §8) | M | Own |
| R-EXT-9 | Once extensions exist, their edits are command batches with undo and redo, checked by the domain and applied whole or not at all; their calls never run on the UI or runtime thread, and a trap, hang or limit ends the call, never the app (08 §5.3, §9.1) | M | Own |
| R-EXT-10 | Once extensions exist, an extension's Project data is its own part with its own schema version; a Project opens without the extension or with a damaged part, keeps that part unchanged and shows what is missing; a Project never contains code (08 §9.2) | M | Own |
| R-EXT-11 | Once extensions exist, the extension interface is versioned `MAJOR.MINOR`; minor versions only add, the previous major version stays supported for one release after a new one, and an extension for an unsupported major version is refused at install with a clear message (08 §5.7) | M | Own |
| R-EXT-12 | Once extensions exist, they are deterministic: time only from the `Clock`, randomness only from a seeded source of the app, so simulation and replay stay exact (R-SIM-9) | M | Own |
| R-EXT-13 | Once extensions exist, a development kit: interface description with generated bindings (Rust first), a template per kind, sample extensions, a local harness with the contract suites and the virtual layout, a developer mode that loads from a folder and records calls for replay (08 §13) | M | Own |
| R-EXT-14 | Extensions can attach their own typed facets to any object of a Project by its stable ID, and define new object kinds placed in the layout (including electrical component models with terminals and per-state connections as data) that take part in selection, undo, the inspector, printing and the 3D view like built-in objects (08 §4); facets come in 1.0 as R-EXT-14a (O-32) | C | Owner |
| R-EXT-14a | Stage 1 of R-EXT-14: extensions attach their own typed facets to any object of a Project by its stable ID, stored in their own part, edited through commands with undo and redo, removed with their object and shown in the inspector through declared forms (08 §4, O-32) | M | Owner |
| R-EXT-15 | Extensions can offer versioned services to extensions that declare them as dependencies; a call between extensions runs with the capabilities both hold, and dependency cycles are refused (08 §5.4) | C | Owner |
| R-EXT-16 | Script languages are extensions: an interpreter that compiles for the sandbox runs user scripts, each with its own capability grant, so R-AUT-9 is not tied to one language; the script language shipped with the app is one such extension (08 §5.5, O-32) | M | Owner |
| R-EXT-17 | Once extensions exist, a safe mode starts the app with every extension switched off, on request and offered after an unclean shutdown; an extension that fails repeatedly is quarantined until the user switches it on again (08 §9.4) | M | Own |
| R-EXT-18 | Once extensions exist, their output is validated before use, their data parts are checked against their declared schema on every write, a migration of a part runs on a copy, and installed packages are checked against their hashes when an extension is activated (08 §9.1, §9.2) | M | Own |
| R-EXT-19 | Once an index distributes extensions (O-30), versions the index revokes are switched off with the reason when the user refreshes the index; there is no background check and no automatic update (08 §10.2) | M | Own |
| R-EXT-20 | An integration API for companion programs in any language: a versioned protocol served by `server`, off by default, bound to loopback, pairing per program, capabilities and rate limits per program, the LAN only by explicit choice with TLS (ADR-0009, O-33) | C | Owner, JMRI |
| R-EXT-21 | Once extensions exist, their contributions, schemas and capabilities are declared in the manifest and shown before any of their code runs; an extension is activated only when one of its contributions is used or an event it subscribed to occurs (08 §5.1, §5.2) | M | Own |

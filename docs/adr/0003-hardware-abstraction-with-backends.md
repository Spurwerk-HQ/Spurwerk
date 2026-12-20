# ADR-0003 — Hardware only behind a hardware abstraction, with JMRI as one backend

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-20.

- **Status:** Accepted on 2026-12-20 by @greluc, with its rules aligned on acceptance with
  [04](../plan/04-architecture.md) §3.3 and §3.5, ADR-0011, ADR-0025, ADR-0031 and ADR-0032
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-17, O-19, O-21, O-26 · [01](../plan/01-review.md) F8, F9, F17 ·
  ADR-0025 · ADR-0026 · ADR-0031 · ADR-0032 ·
  [04](../plan/04-architecture.md) §3.3, §3.5, §5 · [05](../plan/05-roadmap.md) §5 ·
  [08](../plan/08-extension-system.md) §9.3 · R-HW-* · ADR-0004 · ADR-0007 · ADR-0011 · ADR-0021

## Context

The initial plan connects to real hardware only through JMRI's JSON/WebSocket API, so as not to
re-implement twenty years of hardware drivers. That keeps the first step small, but makes every
user install and run JMRI (a separate Java application) next to the tool, limits the tool to what
JMRI's JSON protocol exposes, and adds a hop to every command that the automation's stopping
accuracy depends on. Several widespread systems publish their protocols (Roco Z21 LAN protocol,
DCC-EX, BiDiB, LCC/OpenLCB; others are documented by their makers or the community). The
simulation must also look exactly like hardware to the operation runtime. @greluc defined the
goal as full native parity in hardware (O-19): every system JMRI supports gets a native backend.

By its acceptance, later decisions had changed six points that the first wording of this record
did not state:

- `hal` had gained vehicles identified per section, shown signal aspects and lamp faults, the
  protocol monitor, the command station's connection watchdog and the stops the hardware holds and
  reports (04 §3.3, ADR-0011 rule 7, ADR-0032).
- The priority lane is a thread of its own that takes the connection at the next frame boundary
  (ADR-0011 rule 4).
- Before M4, development and tests run against peers emulated in `testkit` (ADR-0031).
- The backends after 1.0 include the generic backend and the systems JMRI does not list (R-HW-16,
  R-HW-19), and all of them are optional (ADR-0025).
- M0c connects one backend at a time; several at once follow in M5 (05).
- Native parity is a goal after 1.0, so before 1.0 only the Z21 and Spurwerk Link devices are
  driven natively (O-19, O-26, ADR-0031).

Decided by @greluc on 2026-12-20: the rules below state these points and keep open the way for
protocol drivers as extensions that 08 §9.3 plans; the abstraction and its backends are unchanged.

## Decision

We will define hardware ports in a `hal` crate: typed commands, events and capability descriptors
for track power, emergency stop, locomotive control, accessories, feedback (occupancy, RailCom,
transponders, vehicles identified per section, shown signal aspects and lamp faults), booster
state, programming (service mode and programming on the main), fast clock, the command station's
connection watchdog and the protocol monitor. `hal` names vehicles and decoders by ID, uses kernel
newtypes only and does no I/O ([04](../plan/04-architecture.md) §3.3). Every connection to
hardware is a backend crate behind these ports; a protocol driver delivered as an extension comes
only after 1.0 and an ADR of its own ([08](../plan/08-extension-system.md) §9.3). The backends
are:

1. in M0c, the **Z21** direct backend (R-HW-4) and **JMRI** (JSON over WebSocket, R-HW-3), which
   reaches every system JMRI supports until its native backend exists, and stays available
   afterwards for users who run JMRI ([ADR-0031](0031-z21-and-jmri-backends-before-1-0.md)); until
   M4, development and tests run against their peers emulated in `testkit` from recorded traffic;
2. the **Virtual layout** (simulation) in M4, against which development and tests run from then
   on;
3. **Spurwerk Link** ([ADR-0026](0026-spurwerk-link-for-our-own-devices.md)), the protocol of the
   devices built for Spurwerk, with its specification and device emulator in M4 and its backend in
   M5;
4. after 1.0 and optional, **direct backends** for the other systems JMRI supports (R-HW-5 to
   R-HW-10, R-HW-18) in the order of O-17, the generic backend for self-built nodes (R-HW-16) and,
   by demand, systems JMRI does not list (R-HW-19); a third-party protocol only once the terms of
   its specification are cleared (ADR-0021,
   [ADR-0025](0025-no-third-party-programs-or-command-stations-before-1-0.md)).

From M5 several backends can be active at once, mapped per object (R-HW-12): for example a command
station and a separate feedback bus, or real hardware next to simulated sections (R-SIM-8); M0c
connects one at a time. Backends are chosen at run time in the composition root. A backend
translates between its wire protocol and the ports and nothing else.

An emergency stop reaches every active backend through its priority lane, a thread of its own that
takes the connection from the queue writer at the next frame boundary, with at most 20 ms of frames
below the app; after a stop each backend drops queued drive and track-power commands and refuses
new ones until the release (ADR-0011 rule 4). A stop that the hardware holds and reports is
recognised where the backend reads the connection and goes to the latch on a channel of its own
(ADR-0032 rule 3).

## Consequences

- Before 1.0, users without JMRI drive a Z21 and Spurwerk Link devices natively; the further
  systems follow after 1.0 in the order of O-17, toward every system JMRI supports (O-19, O-26).
  JMRI users reach everything JMRI supports from M0c.
- Native parity means more than forty systems, many of them niche; the ports, the
  `transport` crate and the shared contract tests must keep a single backend small.
- The automation, the interlocking and the UI are written once against the ports and tested
  against the virtual layout, and before M4 against the emulated peers.
- Each direct backend is real work and needs contract tests against recorded traffic or a
  protocol simulator; the ports must stay stable and capability-driven so a backend can say what
  it cannot do.
- No backend drives real hardware before its priority lane and its reading of reported stops pass
  the `hal` contract suite and the fault-injection suite (ADR-0011, ADR-0031 rule 3, ADR-0032).
- Third-party protocols without authentication need the "trusted LAN segment" precondition
  ([04](../plan/04-architecture.md) §9.1); Spurwerk Link authenticates over IP (ADR-0026).
- A protocol driver would put the emergency stop and the safe state of its hardware into code from
  outside the project; its ADR sets at least the conditions that 08 §9.3 names.

## Alternatives considered

- **JMRI only** (initial plan) — smallest start, but a hard runtime dependency on a second
  application and its protocol limits.
- **Direct backends only** — no JMRI dependency, but users of a system without a native backend
  yet would have no path at all.
- **Embedding JMRI or Rocrail code** — JMRI is GPL-2.0-only and cannot be combined with our
  GPL-3.0-or-later code (ADR-0004). Rocrail's current licence could not be read at its own source
  on 2026-12-08 (its wiki refuses automated access); secondary sources call it proprietary since
  2015 (02 §3). Both would add a second language.
- **Built-in backend crates only, without protocol drivers** — closes the long tail of R-HW-18 and
  R-HW-19 to releases of the project; not chosen by @greluc, who keeps the way open under an ADR of
  its own.

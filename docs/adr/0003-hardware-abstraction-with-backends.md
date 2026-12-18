# ADR-0003 — Hardware only behind a hardware abstraction, with JMRI as one backend

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-18.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** O-17, O-19, O-21, O-26 · [01](../plan/01-review.md) F8, F9, F17 ·
  ADR-0025 · ADR-0026 · ADR-0031 ·
  [04](../plan/04-architecture.md) §3.3, §3.5, §5 · R-HW-* · ADR-0004 · ADR-0007 · ADR-0011 ·
  ADR-0021

## Context

The initial plan connects to real hardware only through JMRI's JSON/WebSocket API, so as not to
re-implement twenty years of hardware drivers. That keeps the first step small, but makes every
user install and run JMRI (a separate Java application) next to the tool, limits the tool to what
JMRI's JSON protocol exposes, and adds a hop to every command that the automation's stopping
accuracy depends on. Several widespread systems publish their protocols (Roco Z21 LAN protocol,
DCC-EX, BiDiB, LCC/OpenLCB; others are documented by their makers or the community). The
simulation must also look exactly like hardware to the operation runtime. @greluc defined the
goal as full native parity in hardware (O-19): every system JMRI supports gets a native backend.

## Decision

We will define hardware ports in a `hal` crate: typed commands, events and capability descriptors
for track power, emergency stop, locomotive control, accessories, feedback (occupancy, RailCom,
transponders), booster state, programming and fast clock. Every connection to hardware is a
backend crate behind these ports:

1. in M0c, the **Z21** direct backend (R-HW-4) and **JMRI** (JSON over WebSocket, R-HW-3), which
   reaches every system JMRI supports until its native backend exists, and stays available
   afterwards for users who run JMRI ([ADR-0031](0031-z21-and-jmri-backends-before-1-0.md));
2. the **Virtual layout** (simulation) in M4, against which development and tests run from then
   on;
3. **Spurwerk Link** ([ADR-0026](0026-spurwerk-link-for-our-own-devices.md)), the protocol of the
   devices built for Spurwerk, in M5;
4. after 1.0, **direct backends** for the other systems JMRI supports (R-HW-5 to R-HW-10,
   R-HW-18), in the order of O-17, each after the terms of its specification are cleared
   (ADR-0021, [ADR-0025](0025-no-third-party-programs-or-command-stations-before-1-0.md)).

Several backends can be active at once (for example a command station and a separate feedback
bus, or real hardware next to simulated sections). Backends are chosen at run time in the
composition root. A backend translates between its wire protocol and the ports and nothing else.
An emergency stop reaches every active backend through its priority lane, a writer of its own
ahead of the command queue, and after a stop each backend drops queued drive and track-power
commands until the release (ADR-0011 rule 4).

## Consequences

- Users without JMRI get native support, first for the common systems and in the end for every
  system JMRI supports; JMRI users keep everything JMRI supports from the start.
- Native parity means more than forty systems, many of them niche; the ports, the
  `transport` crate and the shared contract tests must keep a single backend small.
- The automation, the interlocking and the UI are written once against the ports and tested
  against the virtual layout.
- Each direct backend is real work and needs contract tests against recorded traffic or a
  protocol simulator; the ports must stay stable and capability-driven so a backend can say what
  it cannot do.
- Third-party protocols without authentication need the "trusted LAN segment" precondition
  ([04](../plan/04-architecture.md) §9.1); Spurwerk Link authenticates over IP (ADR-0026).

## Alternatives considered

- **JMRI only** (initial plan) — smallest start, but a hard runtime dependency on a second
  application and its protocol limits.
- **Direct backends only** — no JMRI dependency, but users of a system without a native backend
  yet would have no path at all.
- **Embedding JMRI or Rocrail code** — JMRI is GPL-2.0-only and cannot be combined with our
  GPL-3.0-or-later code (ADR-0004). Rocrail's current licence could not be read at its own source
  on 2026-12-08 (its wiki refuses automated access); secondary sources call it proprietary since
  2015 (02 §3). Both would add a second language.

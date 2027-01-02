# ADR-0031 — The Z21 and JMRI backends before 1.0, in milestone M0c

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-18.

- **Status:** Accepted on 2026-12-18 by @greluc; supersedes ADR-0025 rules 1 and 4 for the Z21
  and JMRI backends, and the last sentence of ADR-0026 rule 1; the last sentence of its rule 6
  superseded in part by [ADR-0032](0032-a-stop-the-hardware-latches-stops-the-whole-layout.md),
  which replaces ADR-0025 rule 5 for the stops that a Z21 or JMRI reports; rule 2 and the milestone
  of rule 5 superseded by
  [ADR-0067](0067-z21-and-jmri-backends-in-m5-the-foundation-of-operation-in-m4.md)
- **Date:** 2026-12-18
- **Deciders:** @greluc
- **Related:** R-HW-1, R-HW-3, R-HW-4, R-HW-14, R-HW-15, R-HW-20, R-CTL-2, R-SAFE-2, R-SAFE-3,
  R-SAFE-6, R-SAFE-8 to R-SAFE-11, R-SEC-4, R-DOC-4, R-UI-24 · A5 · O-14, O-17, O-19, O-21, O-26,
  O-38, O-45, O-50, O-69 · ADR-0003 · ADR-0007 · ADR-0011 · ADR-0021 · ADR-0025 · ADR-0026 ·
  [05](../plan/05-roadmap.md) M0c, §5 · [06](../plan/06-licence-analysis.md) §5

## Context

Since ADR-0025 (accepted on 2026-12-10) Spurwerk talks to no third-party program or command station
before 1.0, and real hardware is reached only through Spurwerk Link devices in M5, after the
milestones M1a to M4. The first real train would run late on the critical path.

On 2026-12-18 @greluc set a new direction: Spurwerk drives a Roco Z21 command station as early as
possible, and takes JMRI on as a bridge before 1.0, also as early as possible. He uses the Z21 START
newGen of his H0 starter set first and a black Z21 for a Spur Z layout after it. He chose in the
question dialog of the same session where the work goes and what stays out.

Facts the decision rests on, checked on 2026-12-18:

- The Z21 LAN protocol may be implemented; O-21 decided on 2026-12-10 how the backend is built from
  its PDF ([06](../plan/06-licence-analysis.md) §3).
- JMRI's JSON protocol is documented on its website under CC BY-SA 4.0; JMRI itself is
  GPL-2.0-only and stays a separate program ([06](../plan/06-licence-analysis.md) §5, way 1). Its
  hardware pages list connections for, among others, the Z21, the ECoS, the Märklin CS2 over
  Märklin CAN (the CS3 is named, tested is the CS2), LocoNet, XpressNet, DCC-EX and BiDiB
  (jmri.org).
- On z21.eu the Z21 START newGen has a track output of 3 A at 1 V below its input voltage of 18 to
  24 V, and its product page names the Z21 app, the multiMAUS and the WLANMAUS as controllers; it
  does not say whether PC programs may connect over the Z21 LAN protocol. The black Z21 (10820) sets
  its track voltage from 12 to 24 V.
- Driving real hardware needs the emergency-stop path of ADR-0011 and the hard requirements
  R-SAFE-8 to R-SAFE-11, which the roadmap so far builds in M4 together with `hal` and the
  operation runtime.

## Decision

We will drive a Z21 and every system JMRI supports before 1.0:

1. **Two third-party backends in 1.0.** The direct backend for the Z21 LAN protocol (R-HW-4) and
   the JMRI backend over JMRI's JSON protocol (R-HW-3) are part of release 1.0. For everything
   else ADR-0025 rule 1 stands.
2. **Milestone M0c, right after M0b.** A milestone M0c, before M1a, builds what driving real
   hardware needs: the first ports of `hal` with capability descriptors, the core of the operation
   runtime, the whole emergency-stop path of ADR-0011, software throttles and the connection
   dialog; then the Z21 backend, then the JMRI backend. M4 extends these parts for the virtual
   layout instead of building them.
3. **The stop first.** No backend drives real hardware before the emergency-stop path, its
   fault-injection suite and the backend's contract suite pass (R-SAFE-8 to R-SAFE-11). Each
   backend writes the stop through a priority lane of its own (ADR-0003, ADR-0011).
4. **Built as ADR-0021 says.** The Z21 backend is built from the protocol PDF under the decision of
   O-21: neither the PDF nor a protocol description of our own enters the repository, and code
   cites the PDF by section. The JMRI backend is built from JMRI's protocol documentation and
   observed messages, never from JMRI's source or schema files.
5. **Equipment.** The opt-in hardware tests and the recorded traffic of M0c use the Z21 START
   newGen first, then the black Z21 once @greluc has it, and a JMRI instance connected to a Z21
   (O-69); every run with his yes.
6. **What stays after 1.0.** The WiThrottle-compatible and the Z21-compatible servers (R-CTL-3,
   R-CTL-4), the direct backends for DCC-EX, BiDiB, LocoNet, the Märklin CS2 and CS3, the ECoS and
   the systems of R-HW-18 and R-HW-19, the generic backend (R-HW-16) and the LocoNet tunnel of the
   Z21 (R-HW-6). ADR-0025 rules 2, 3 and 5 stand.
7. **Spurwerk Link stays.** Spurwerk Link (ADR-0026) stays part of 1.0 in M4 and M5, but is no
   longer the only hardware protocol before 1.0.

## Consequences

- The critical path runs M0a, M0b, M0c, M1a: the first real train comes before the planning
  functions, which start later by the time M0c takes.
- R-HW-3 and R-HW-4 become **M**; `hal`, the operation runtime and the emergency-stop path move
  from M4 to M0c, and R-SAFE-8 to R-SAFE-11 bind for real hardware from M0c; the latency budget of
  O-45 is confirmed on the reference hardware in M0c. The coverage table of 05 gains a column.
- O-17 orders the backends anew: the Z21 and JMRI in M0c, Spurwerk Link in M5, the others after 1.0
  in the order of O-17. Until their direct backends exist, LocoNet, the Märklin CS2 and CS3, the
  ECoS and the further systems of R-HW-18 are reached through the JMRI backend, as O-26 first had
  it.
- The protocols of the Z21 and of JMRI have no authentication: the trusted LAN segment of A5
  applies from M0c (R-HW-15). Their hosts are destinations the data-flow inventory already holds
  (04 §9.3 D1), as hosts the user configures. The JMRI backend
  connects without TLS until the crypto provider of O-14 is decided, at the latest in M2, and then
  uses TLS where JMRI offers it (R-SEC-4).
- `transport` gains UDP for the Z21 and WebSocket for JMRI in M0c; their crates are verified at
  the source before (04 §10).
- The JMRI backend's latency is measured to the wire to JMRI; what JMRI and its command station
  add after it is outside Spurwerk's control, and the user guide states this limit together with
  the need for a physical stop within reach (R-SAFE-6, R-SAFE-11).
- Whether the Z21 START newGen accepts PC programs over the Z21 LAN protocol is unverified until
  recorded traffic or the manufacturer shows it; if it does not, the Z21 backend is developed
  against the black Z21.
- O-14, O-19, O-26, O-38, O-45, O-50 and O-69 record the change.

## Alternatives considered

- **Keep ADR-0025** — not chosen by @greluc: the Z21 must be driven as soon as possible.
- **The Z21 at the start of M5** — the smallest change, but real hardware only after M1a to M4;
  not chosen by @greluc.
- **M0c as a side branch next to M1a** — would not delay the planning functions, but the Z21 would
  not necessarily come first; not chosen by @greluc.
- **The Z21 only through JMRI** — one backend fewer, but every Z21 user would need JMRI, and every
  stop would pass through a second program.
- **JMRI's source as a template for direct backends** — learning a protocol from JMRI's code is
  free under copyright, but solves neither the terms of the manufacturers' specifications nor
  their other rights, and needs a strict separation of reader and implementer
  ([06](../plan/06-licence-analysis.md) §5); JMRI as a running bridge reaches the same systems
  without that.
- **Handheld apps before 1.0** (R-CTL-3, R-CTL-4) — not chosen by @greluc; the Z21 app and the
  WLANMAUS talk to the Z21 directly.

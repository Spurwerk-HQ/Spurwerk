# ADR-0067 — The Z21 and JMRI backends in M5, the foundation of operation in M4

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-25.

- **Status:** Accepted on 2026-12-25 by @greluc; supersedes ADR-0031 rule 2 and the milestone that
  its rule 5 names
- **Date:** 2026-12-25
- **Deciders:** @greluc
- **Related:** R-HW-1, R-HW-3, R-HW-4, R-HW-14, R-HW-15, R-HW-20, R-CTL-2, R-SAFE-2, R-SAFE-3,
  R-SAFE-6, R-SAFE-8 to R-SAFE-11, R-SAFE-13, R-DOC-4 · O-17, O-38, O-45, O-69 · ADR-0003 ·
  ADR-0011 · ADR-0031 · ADR-0032 · [05](../plan/05-roadmap.md) M4, M5

## Context

ADR-0031 put a milestone M0c between M0b and M1a: the first `hal` ports, the operation runtime, the
emergency-stop path, throttles, and then the Z21 and JMRI backends.

By 2026-12-25 the parts without a wire protocol are built on a fake backend. The backends are not:
they need recorded traffic from a Z21 and from a JMRI instance connected to one, which only @greluc
can capture (O-69). Until then M0c cannot be accepted, and M1a, whose functions need none of it,
waits for it in the order of the roadmap.

M4 builds the virtual layout on the operation runtime and the emergency-stop path, so those parts
cannot come after it.

## Decision

We will dissolve milestone M0c and split its scope:

1. **The foundation of operation belongs to M4.** These are the first `hal` ports with the contract
   suite, the operation runtime, the emergency-stop path of ADR-0011 with its watchdogs and
   fault-injection suite, the end of supervision, throttles, accessories, the feedback list, the
   protocol monitor and the safety statement of the guide.
2. **It is built ahead.** The foundation is finished right after M0b on a fake backend and merged
   without a backend for real hardware. It is accepted with M4.
3. **The two backends come in M5.** The Z21 backend, then the JMRI backend, their connections, the
   connection dialog and its settings, the recorded traffic, the hardware tests and the
   compatibility list are built together with Spurwerk Link. Both stay part of release 1.0.
4. **M1a follows M0b.** No planning function waits for hardware.
5. **The rest of ADR-0031 stands**, above all its rule 3: no backend drives real hardware before the
   emergency-stop path, its fault-injection suite and the backend's contract suite pass.

Where an accepted ADR names M0c, it means M4 for the parts of rule 1 and M5 for those of rule 3.

## Consequences

- The first real train comes after the planning functions and the virtual layout. This gives up the
  aim of ADR-0031 to drive a Z21 as early as possible.
- The planning functions can be accepted without hardware.
- The app has the controls of operation before anything can be connected. Without a connection they
  say so and offer nothing to switch.
- The emergency-stop path is proven only against a fake backend until M4 and M5. What a real
  protocol does to its timing is learnt later, and the reviews of the path are repeated with each
  backend's priority lane.
- The fault-injection suite runs on every change from the merge of the foundation, so later work
  cannot break the path unnoticed.

## Alternatives considered

- **All of M0c in M5, with M5 before M4** — would bring the first real train before the virtual
  layout, but Spurwerk Link's specification and its device emulator come from M4.
- **All of M0c in M5, after M4** — M4 would lack the runtime and the emergency-stop path that it
  builds on.
- **M0c stays before M1a** — the planning functions would go on waiting for recordings that they do
  not need.

# ADR-0032 — A stop the hardware latches stops the whole layout

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-18.

- **Status:** Accepted on 2026-12-18 by @greluc; supersedes ADR-0025 rule 5 in part, for the stops
  that a Z21 or the command station behind JMRI reports
- **Date:** 2026-12-18
- **Deciders:** @greluc
- **Related:** R-SAFE-3, R-SAFE-6, R-SAFE-8 to R-SAFE-12, R-HW-3, R-HW-4, R-HW-13, R-HW-22,
  R-CTL-24 · O-38, O-45, O-69 · ADR-0003 · ADR-0011 · ADR-0014 · ADR-0025 · ADR-0026 · ADR-0031 ·
  [04](../plan/04-architecture.md) §5.2 · [05](../plan/05-roadmap.md) M0c, M5

## Context

The emergency stop of ADR-0011 starts at Spurwerk's inputs and reaches every connected command
station and booster. The hardware also stops on its own:

- A Spurwerk Link device reports every stop it makes itself, with its cause: its stop loop, a
  button, a short circuit (ADR-0026 rule 8). A handheld throttle's stop key acts through the device
  it is plugged into (R-CTL-24).
- A Z21 stops on its own stop key and on a handheld throttle plugged into it; the command station
  behind JMRI stops on its own keys, and another JMRI client can switch track power off. Since
  ADR-0031 both are driven before 1.0, and their backends learn of such a stop (R-HW-3, R-HW-4).
- A short circuit cuts a device's output; a device may retry before it gives up.

The plan did not say what Spurwerk does with a stop it did not send; the other devices kept
running. ADR-0025 rule 5 limits stop inputs away from the screen before 1.0 to Spurwerk Link
devices and input devices at the computer, so a stop key of a Z21 is none. R-SAFE-10's lasting
notice and ADR-0014 rule 7 depend on whether a stop input outside the UI thread is enabled, yet a
Spurwerk Link device's stop loop may hold a button or only a bridge plug, and not every command
station behind JMRI has a stop key.

@greluc decided these points on 2026-12-18 in the question dialog of the O-69 ticket.

## Decision

We will let a stop that the hardware latches stop the whole layout:

1. **A latched stop goes everywhere.** When a connected device or command station reports a stop
   that Spurwerk did not send and that it holds until a release, Spurwerk triggers its emergency
   stop on every connected device. Such a stop is an opened stop loop, a stop key or button, a
   throttle's stop key, overvoltage, a lost heartbeat, or a short circuit still present after the
   device's own retries. This holds for Spurwerk Link devices, a Z21 and JMRI alike.
2. **A cleared short stays local.** A short circuit that the device clears by its own retries,
   without holding a stop, is reported with its power district and stops nothing else (R-HW-13).
3. **Read on a channel of its own.** Each backend recognises such a report where it reads the
   connection, before any queue of the shared I/O runtime, and puts it on a channel of its own to
   the latch (ADR-0011 rule 3). A stop that Spurwerk sent and the hardware confirms is no new
   trigger; a trigger is idempotent, so a report a backend cannot attribute only records the wrong
   cause.
4. **Released by the user.** The release stays an explicit action of the user (ADR-0011 rule 5).
   While the hardware still holds its own stop, for example a stop button still pressed, the device
   reports it, and track power stays off there.
5. **Stop inputs before 1.0.** The stops that a Z21 or the command station behind JMRI holds and
   reports count as stop inputs away from the screen before 1.0. This replaces ADR-0025 rule 5 for
   them; for throttles rule 5 stands.
6. **What counts as an enabled stop input.** For the notice of R-SAFE-10 and the track-power rule
   of ADR-0014 rule 7:
   - a Spurwerk Link device counts when it states in its features a stop input that a person
     operates, such as a button in its stop loop, a throttle's stop key or a stop box; Spurwerk
     Link 0.1 defines that feature in M4;
   - a Z21, or a command station behind JMRI, counts once the user confirms in its connection
     settings that a stop key of it is within reach.

## Consequences

- A short circuit that a device cannot clear stops every train on the layout, not only its power
  district, and the operating session waits for the user's release. A stop pressed anywhere stops
  everything.
- Every backend gains a reader that recognises its hardware's stop reports outside the shared I/O
  runtime, next to its priority lane. Its contract suite and the fault-injection suite prove that a
  reported stop reaches the wire of every other backend within the budget of O-45, a full queue
  included.
- The Spurwerk Link specification gains the feature for a person-operated stop input and a cause
  for each reported stop (M4); the Z21 and JMRI backends map their stop reports in M0c.
- The connection settings of the Z21 and JMRI backends gain the confirmation that a stop key is
  within reach.
- The JMRI backend learns of a stop only as fast as JMRI reports it; the user guide states this
  with the limits of R-SAFE-11.

## Alternatives considered

- **Only stops a person causes go everywhere; a short circuit and overvoltage stay with their
  device or power district** — proposed in the dialog, not chosen by @greluc.
- **Every cut-off goes everywhere, with no retries of the device's own** — not chosen by
  @greluc; a brief short at a frog would stop the whole layout.
- **Hardware stops stay with their device** — the other devices keep running until the user acts;
  not chosen by @greluc.
- **Stops of the Z21 and JMRI stay on that command station** — ADR-0025 rule 5 would stand; not
  chosen by @greluc.
- **Every connected Spurwerk Link device counts as an enabled stop input** — its stop loop may
  hold only a bridge plug; not chosen by @greluc.
- **A Z21 or JMRI counts always while connected, or never** — not chosen by @greluc; the first
  counts command stations without a stop key in reach, the second ignores a stop key that is.

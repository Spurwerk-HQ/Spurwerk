# ADR-0025 — No third-party programs or command stations before 1.0

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-18.

- **Status:** Accepted on 2026-12-10 by @greluc; rules 1 and 4 superseded for the Z21 and JMRI
  backends by [ADR-0031](0031-z21-and-jmri-backends-before-1-0.md) on 2026-12-18; rule 5
  superseded in part, for the stops that a Z21 or JMRI reports, by
  [ADR-0032](0032-a-stop-the-hardware-latches-stops-the-whole-layout.md) on 2026-12-18
- **Date:** 2026-12-11
- **Deciders:** @greluc
- **Related:** O-14, O-17, O-19, O-20, O-21, O-26, O-50, O-53 · R-HW-3, R-HW-4, R-HW-5, R-HW-7,
  R-HW-16, R-CTL-3, R-CTL-4, R-SEC-5 · ADR-0003 · ADR-0020 · ADR-0021 · ADR-0026

## Context

Until 2026-12-10 the plan drove real layouts from M5 through backends for JMRI, DCC-EX and the Z21
(R-HW-3 to R-HW-5), added a BiDiB backend and a generic backend for self-built nodes over MQTT and
a serial text protocol in M8b (R-HW-7, R-HW-16), and served handheld apps through a
WiThrottle-compatible server in M5 and a Z21-compatible server in M8b (R-CTL-3, R-CTL-4). Every
one of them connects Spurwerk to a program, an app, a command station or a firmware that the
project does not write.

On 2026-12-10 @greluc set a new direction: Spurwerk drives real layouts through devices built for
it, over a protocol of its own and extensible
([ADR-0026](0026-spurwerk-link-for-our-own-devices.md)), with full DCC and RailCom, and no
third-party software or command station before 1.0. He decided in the same session what that
excludes.

## Decision

We will keep third-party programs and command stations out of release 1.0:

1. **Nothing third-party in operation before 1.0.** Spurwerk talks to no third-party program, app,
   command station or firmware, and offers no compatibility mode for one. Real layouts run on
   devices that speak Spurwerk Link (ADR-0026).
2. **Third-party data stays allowed.** Track libraries, decoder definitions, signal systems,
   rosters and vehicle lists that the user imports keep their requirements and ADR-0020; data does
   not run and drives nothing.
3. **Libraries and tools are not third-party programs here.** Crates built into our code, and the
   tools of development and manufacturing (compilers, CI, test equipment), are not covered by
   rule 1.
4. **After 1.0, optional.** The JMRI backend (R-HW-3), the direct backends for DCC-EX, the Z21 and
   BiDiB (R-HW-5, R-HW-4, R-HW-7), the generic backend for self-built nodes over MQTT and a serial
   text protocol (R-HW-16), the WiThrottle-compatible server (R-CTL-3) and the Z21-compatible
   server (R-CTL-4) come after 1.0, in the order of O-17, each under ADR-0021.
5. **Throttles and stop inputs away from the screen** are, before 1.0, devices that speak Spurwerk
   Link or input devices at the computer (R-CTL-20, R-SAFE-10). Self-built nodes of other people
   speak Spurwerk Link, whose specification is open (ADR-0026).

## Consequences

- Release 1.0 drives real layouts only through Spurwerk Link devices. Users with a command station
  of another maker plan, check, build and simulate with 1.0, and drive their real layout with a
  later release.
- M5 builds the Spurwerk Link backend instead of the JMRI, DCC-EX and Z21 backends and the
  WiThrottle server; M8b keeps booster management and automatic registration and loses the BiDiB
  backend, the generic backend and the Z21-compatible server; M6 no longer prepares the BiDiB
  notice ([05](../plan/05-roadmap.md) §3, §5).
- R-HW-3, R-HW-4, R-HW-5, R-HW-7, R-HW-16, R-CTL-3 and R-CTL-4 become **C**. R-SEC-5 keeps its
  priority and binds from the first network service, after 1.0.
- ADR-0003 orders its backends anew: the virtual layout, then Spurwerk Link, the others after 1.0.
  ADR-0021 keeps its rules for the backends after 1.0; its first consequence, the Z21 and BiDiB
  backends before 1.0, no longer holds.
- Before 1.0 the app opens no TLS connection to hardware, so the crypto provider of `rustls` (O-14)
  and the certificate verifier (O-54) come with the first download or update check instead of M5.
- Fewer protocols before 1.0: no third-party terms to clear before the release, one contract suite
  for real hardware, and one emergency-stop lane designed together with the device that obeys it.
- O-17, O-19, O-20, O-21, O-26, O-50 and O-53 record the change.

## Alternatives considered

- **No third-party data before 1.0 either** — not chosen by @greluc; every track library, decoder
  definition and signal system would have to be our own before 1.0.
- **Handheld apps through the WiThrottle-compatible server before 1.0** — not chosen by @greluc;
  third-party apps would take part in operation and act as stop inputs.
- **The JMRI backend as a bridge before 1.0** — keeps JMRI as a runtime dependency, which the
  direction excludes.

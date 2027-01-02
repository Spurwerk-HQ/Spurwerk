# ADR-0066 — The end of the session stops the layout, on Windows through session-end-guard

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-25.

- **Status:** Accepted on 2026-12-25 by @greluc
- **Date:** 2026-12-25
- **Deciders:** @greluc
- **Related:** O-100 · R-SAFE-13 · O-45 · O-74 · ADR-0011 · ADR-0036 · ADR-0056 ·
  [04](../plan/04-architecture.md) §5.2, §5.4, §10, §11

## Context

ADR-0011 rule 11 asks that a logoff or shutdown of the operating system triggers the emergency stop
without asking, while track power is on or unknown.

Windows announces the end of a session only to windows, with `WM_QUERYENDSESSION` and
`WM_ENDSESSION`. winit 0.30.13 neither handles nor passes them on (its source, read on 2026-12-25).
Taking them in needs `unsafe`, which the workspace forbids. Linux and macOS end a program with a
signal, which ends it at once unless the program handles it.

## Decision

1. On Windows the crate [session-end-guard](https://github.com/greluc/session-end-guard) 0.1.0
   takes the messages in. It lies in @greluc's personal account, as ADR-0036 does it for
   msi-path-guard, under `MIT OR Apache-2.0`. Spurwerk stays without `unsafe` of its own. The crate
   has a row in the native-code register (04 §11).
2. On Linux and macOS `SIGTERM`, `SIGHUP` and `SIGINT` count as such an end. `tokio`, already chosen
   in 04 §10, takes them in with its feature `signal`. The program ends afterwards with 128 and the
   number of the signal, as shells report it.
3. `platform-native` offers both as one function. Its thread is named in 04 §5.4.
4. The thread triggers the stop when a track has power or may have it. It then waits until every
   command station has confirmed the stop or counts as lost, for 4 s at most: a command station
   counts as lost after 3 s, and Windows ends a program after about 5 s.
5. What the thread knows of the track power is a value that the runtime leaves behind. It says "off"
   only while the runtime has nothing to do, so that a runtime that hangs counts as "unknown".

## Consequences

- The stop does not depend on the windows or on the runtime, and the fault-injection suite covers it.
- A sign-out that another program cancels does not stop the layout, because the crate calls only once
  the end is certain.
- `SIGKILL`, a power failure and a graphical session that ends the program without a signal remain.
  There the command station's own connection watchdog is the only protection.
- On macOS the end of a session may come through winit's exit event instead, which ADR-0056 rule 6
  covers. Nobody has checked it on a Mac (O-74).

## Alternatives considered

- **A crate in this workspace with `unsafe`**, after ADR-0058 rule 3 — a second exception from
  `forbid`.
- **Leaving the gap** — trains would run on after a sign-out.
- **A signal crate of its own on Linux and macOS** — a further dependency for what `tokio` does.

# ADR-0011 — Emergency stop on an independent path that nothing can impede

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted on 2026-12-20 by @greluc, with its rules aligned on acceptance with O-33,
  O-48, ADR-0033, R-SAFE-12 and the design system, and rule 11 added for the end of supervision;
  on macOS its rules 1 and 6 superseded while a menu of the menu bar is open, and the question of
  its rule 11 for a quit from the Dock, by [ADR-0056](0056-native-menu-bar-on-macos-and-its-limits-for-the-emergency-stop.md)
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-SAFE-2 to R-SAFE-13 · R-NF-2 · R-EXT-3 · R-UI-16 · R-CTL-20 · R-CTL-24 ·
  R-CTL-25 · O-33 · O-38 · O-45 · O-48 · O-52 · O-69 · ADR-0003 · ADR-0007 · ADR-0008 ·
  ADR-0009 · ADR-0010 · ADR-0014 · ADR-0031 · ADR-0032 · ADR-0033 ·
  [04](../plan/04-architecture.md) §3.4, §5.2, §5.4, §8, §9.2 ·
  [07](../plan/07-modularity-and-extensibility.md) §2.3, §2.4 ·
  [08](../plan/08-extension-system.md) §9.3 ·
  [design system 16](../design/system/16-safety-controls.md)

## Context

A model railway is a physical system: a train that cannot be stopped crashes, derails or falls off
the layout, and people stand next to it. The plan already asked for an emergency stop that is
always reachable, with a priority path to every backend (ADR-0003). @greluc made it a hard
requirement on 2026-12-07: the emergency stop must work under all circumstances and must never be
impeded by any other part of the app, by extensions or by anything similar.

The app has many parts that could stand in the way: the UI thread, which egui also uses for
keyboard and mouse input; the operation runtime and its automation; the interlocking; command
queues and rate limits in the backends; the extension host, companion programs and network
clients (ADR-0008, ADR-0009); settings, themes and language packs. Any of them can hang, flood a
queue or fail. Beyond the app, no software can act when the computer, its power supply or the
connection to the command station fails; the command station's and booster's own stop and the
Booster's short-circuit shutdown stay the last line (R-SAFE-6).

The app can also end its own supervision of the layout: the user quits it, disconnects a command
station, or the connection to one is lost. A command station then keeps driving its trains at
their last speed, with no part of Spurwerk watching them.

## Decision

We will treat the emergency stop as a hard requirement (R-SAFE-8 to R-SAFE-11) and give it a path
of its own:

1. **Invariant.** In every workspace, mode and state of the app, the emergency stop is triggered
   from any of its inputs and reaches every connected command station and booster. Nothing may
   block, delay, suppress, override, hide or release it. A conflict with any other requirement,
   decision or setting is decided in its favour. A command station or booster that connects while
   the emergency stop is triggered receives it before any other frame.
2. **Latch crate.** A layer-2 crate `emergency-stop` holds the emergency-stop latch (idle,
   triggered, then per backend sent, confirmed or lost, finally released) and the watchdog's
   decision logic, without I/O and exhaustively tested. The latch records which input triggered
   it, which the UI shows and R-SAFE-12 needs. It belongs to the safety core and is never optional
   (ADR-0007, R-EXT-3).
3. **Thread of its own.**
   - `app` runs the latch on a thread that does nothing else.
   - Every input has its own channel into it, and a trigger is idempotent, so no input can crowd
     out another.
   - A stop message from a network client, an extension or a companion program is recognised
     where it is read, before any queue or rate limit of `server` or the extension host, and goes
     straight into its channel. `server` and companion programs come after 1.0 (O-48, O-33).
   - The path shares no thread, lock, queue or rate limit with other work, waits for nothing but
     the write of the stop itself, and logs and updates the UI without waiting for either.
   - The latch thread and every lane thread run above normal priority, as far as the platform
     allows it without privileges (on Windows `THREAD_PRIORITY_HIGHEST`). The crate that sets it is
     chosen and verified at source in M0c, which also checks the way on Linux and macOS.
   - The latch waits for its deadlines (the watchdogs and the connection-watchdog heartbeat) on a
     high-resolution timer, so a watchdog's stop starts within about a millisecond of its deadline,
     not at the next tick of the system timer (15.6 ms on Windows).
4. **Priority lane in every backend.**
   - `hal` gives every backend an emergency-stop entry apart from its command queue.
   - The latch hands the stop to every backend without waiting on any one of them, so a slow or
     hung backend delays no other.
   - Each backend writes the stop through a lane thread of its own. The backend's queue writer
     marks every frame while it writes it and never waits while it holds the mark; the lane thread
     takes the connection from it at the next frame boundary, ahead of every queued frame, and
     keeps it from the stop until the release. The two hand over through atomic flags and share
     no lock. The lane repeats the stop until feedback confirms it or the connection counts as
     lost, and reports the outcome to the latch.
   - Every backend keeps at most as many frames below the app (handed to the operating system and
     not yet processed by the peer) as its peer processes in 20 ms: a window from the peer's
     acknowledgements, or on a serial line the time the line takes to send them. A stop cannot
     overtake frames that are already below the app, so this bound keeps it within the budget of
     rule 9.
   - Until the release every backend drops its queued drive and track-power commands and refuses
     new ones.
   - The latch publishes its state; the UI shows for each backend whether the stop is confirmed.
   - The `hal` contract suite proves this for every backend, the virtual layout and any later
     protocol driver (08 §9.3).
5. **Effect.** An emergency stop stops every locomotive and switches track power off on every
   connected command station and booster where the hardware offers both (O-38). A backend that
   sends the two as separate commands sends the stop to the locomotives first and then switches
   track power off, because a decoder with an energy store keeps its last speed while the track
   carries no signal. Automation and extensions in operation stop with it. Releasing it is an
   explicit user action; track power and driving return only by further explicit actions, never
   on their own. In the server variant, after 1.0, R-SAFE-12 narrows which operating position may
   release it.
6. **Inputs.**
   - An on-screen control in a reserved place in every window that shows or controls operation,
     the floating panel windows of ADR-0033 and the throttle windows among them, drawn above every
     dialog, menu and view, with a symbol no theme replaces (ADR-0010, design system 16 §2).
   - A keyboard shortcut read at the start of every frame before any widget: Shift+Escape on every
     platform and Pause where the keyboard has the key, both bound from the start; it can be
     changed but never unassigned (design system 16 §5).
   - The stop key of a Spurwerk Link handheld throttle, through the device it is plugged into
     (R-CTL-24); after 1.0 the stop control on every page of the web interface through `server`
     (R-CTL-13, R-CTL-25, O-48) and throttle apps (R-CTL-3, R-CTL-4).
   - Dedicated stop devices read on a thread of their own (O-69): USB push buttons and foot
     switches at the computer from M5, whose crate is chosen and verified at source in M5, and
     buttons of game controllers assigned as a stop from M8b, with R-CTL-20. A device that types a
     key counts as a stop device only where Spurwerk reads it on that thread; elsewhere it only
     works as the keyboard shortcut. Losing an enabled stop device triggers the emergency stop.
   - The stops that a Spurwerk Link device, a Z21 or JMRI holds and reports, its stop loop among
     them, each recognised by its backend and put on a channel of its own (ADR-0032).
   - Stop requests of extensions and, after 1.0, of companion programs (O-33), which trigger the
     stop but never release it (ADR-0008, ADR-0009).
   - Every input except the on-screen control and the shortcut keeps working when the UI thread
     hangs. While track power is on and no such input is enabled, the desktop shows a lasting
     notice; ADR-0032 rule 6 says when a device or a command station counts. The server variant
     switches track power on only while a stop input that a person operates is enabled (ADR-0014
     rule 7).
   - The end of supervision triggers it too (rule 11).
7. **Watchdogs.** During operation the UI thread and the runtime send heartbeats to the latch
   thread; a heartbeat missed for longer than its limit, 1 s for the runtime and 3 s for the UI
   thread (O-45), triggers the emergency stop and is reported. Where a command station offers a
   connection watchdog that stops the layout when its client is lost, the backend switches it on
   (a `hal` capability), and the app shows whether it is active. Where Spurwerk sets that
   watchdog's limit, the latch thread drives its heartbeat, every 200 ms with a stop after 1 s
   without one (O-45), so the command station also stops the layout when the latch thread hangs.
8. **No way around it.** No extension, script, companion program, network client, package or
   setting has an API or capability that releases, delays or suppresses an emergency stop or
   hides its control (ADR-0008, ADR-0009). Settings can only make it stricter (R-SAFE-5).
9. **Proof.**
   - The M0a spike ([Emergency-stop path spike (O-45)](https://github.com/Spurwerk-HQ/Spurwerk/issues/37),
     throwaway code on the branch
     [`spike/emergency-stop`](https://github.com/Spurwerk-HQ/Spurwerk/tree/spike/emergency-stop/spike))
     built the latch thread and lanes to fake UDP, TCP and serial peers and measured on the
     reference hardware on 2026-12-19, with the UI thread blocked and every command queue full. In
     the design of rules 3 and 4 a stop by input reached the UDP and TCP peers within 0.8 ms,
     within 1.9 ms with 16 busy threads on the same processors and within 11 ms behind a peer
     slower than the commands sent to it, and a peer at 115,200 baud within 9.5 ms. A watchdog's
     stop started within 0.8 ms of its deadline and reached every peer within 15.7 ms. No drive
     frame followed a stop, and every locomotive stop came before its track-power-off. The
     [reference profile](../runbook/reference-profile.md) §7 states the conditions.
   - A fault-injection suite runs in CI against the virtual layout and in every backend's contract
     suite: blocked UI thread, hung runtime, full command queues, a flooding or hanging network
     client and, once they exist, extension, high load, and the end of supervision of rule 11
     (quitting, disconnecting, a lost connection). It measures the time from input to the stop's
     arrival at the virtual layout or the emulated peer.
   - The latency budget is an upper bound of 50 ms, set by @greluc (O-45), from a stop input to the
     stop's arrival at the command station, or at JMRI for the JMRI backend; for a watchdog it
     counts from the moment the heartbeat is overdue, and for the end of supervision from its
     trigger (rule 11). M0c confirms it on the reference hardware (O-52, ADR-0031). CI checks
     every change against a CI-specific bound with repeated runs; the reference hardware checks
     the budget before every release.
   - Every change to the path, its crates or a backend's priority lane passes this suite and is
     reviewed by @greluc.
10. **Limits stated.** The user guide states what no software can do and that a physical stop on
    the command station or booster within reach stays necessary (R-SAFE-6, R-SAFE-11).
11. **End of supervision** (R-SAFE-3, R-SAFE-13). When Spurwerk stops controlling a backend whose
    layout runs on without it, every backend but the virtual layout, while that backend's track
    power is on or in an unknown state, it triggers the emergency stop for the whole layout:
    - Quitting the desktop app while this holds for any connected backend asks once ("Stop and
      quit" or "Cancel") and triggers the stop at once on confirmation. A logoff or shutdown of the
      operating system triggers it without asking, and so does an ordered shutdown of the server
      variant. Only then do the running calls end and the components shut down as ADR-0007 rule 7
      says; the latch and the lanes end last, once every backend has confirmed the stop or counts
      as lost. Cancelling the quit while the calls end leaves the stop triggered.
    - Disconnecting a backend while this holds for it asks once ("Stop and disconnect" or
      "Cancel") and triggers the stop on confirmation; the connection closes once that backend has
      confirmed the stop or counts as lost.
    - A lost connection triggers it when the backend's last reported track-power state was on or
      unknown. A connection counts as lost when its peer has not answered for 3 s (O-45), a limit
      that settings can only shorten; a backend whose protocol has no heartbeat of its own polls
      its peer often enough to notice it, at a rate that M0c fixes per backend. Each backend's
      stop-report reader recognises the loss and puts it on a channel of its own. The lost backend
      receives the stop as soon as its link returns, also when the emergency stop was released in
      between, and nothing drives again on its own.
    - While the emergency stop is already triggered, quitting and disconnecting ask nothing more.
      Without track power on such a backend, the app quits or disconnects without a stop.
    - A crash of the app ends supervision without this rule: then only a command station's
      connection watchdog (rule 7) and the layout's own protection act (rule 10).

## Consequences

- No single failure inside the app stops the emergency stop: a hung UI leaves the handheld and
  device inputs and the watchdog, a hung runtime leaves the path itself, and a flooded queue is
  overtaken.
- Every backend needs a priority lane and passes a larger contract suite; every new backend
  costs more.
- From M0c a Z21 or JMRI counts as a stop input outside the UI thread once the user confirms its
  stop key (ADR-0032); without that, the desktop shows its notice while track power is on until
  M5 brings Spurwerk Link stop inputs and USB stop devices. M5 needs a crate for stop devices.
- A stop device that is unplugged or loses its battery stops the layout, which is the safe
  failure.
- Every backend writes from two places on one connection, so its lane and its queue writer must
  hand over at frame boundaries, which the contract suite checks.
- A backend sends to a slow peer no faster than the peer processes, with at most 20 ms of frames
  ahead; the contract suite checks the bound with a slow emulated peer.
- The way to raise a thread's priority without privileges differs per platform, and where the
  system timer waits in ticks the latch needs a timer of its own; both are part of the path and its
  review.
- A program in a higher priority class can still delay the latch and lane threads: in the M0a
  spike the latch was late once by 43 ms next to a program in Windows' High priority class.
- A watchdog limit that is too tight stops a layout on a slow machine; it is measured, not
  guessed, and a false stop is the safe failure.
- A hung latch thread stops the layout through the command station's connection watchdog even
  when nothing else fails; that too is the safe failure.
- Releasing takes more than one action, which slows down the restart of an operating session.
- Spurwerk cannot be quit, or a command station disconnected, while the layout runs without
  stopping it, trains driven by other throttles on the same command station included; driving on
  without Spurwerk means releasing the stop and switching track power on at the command station.
- A connection that stays silent for 3 s stops the whole layout, also after a short drop-out of a
  wireless network, which is the safe failure; until then the trains of a silently lost command
  station drive on, unless its own connection watchdog stops them after 1 s (rule 7).
- Quitting with a lost peer waits up to 3 s for it to count as lost.
- Each backend needs a way to notice a silent peer within 3 s, through the protocol's heartbeat or
  its own polling, which M0c checks for the Z21 and JMRI.

## Alternatives considered

- **Emergency stop as a runtime command with the highest priority** — simple, but a hung or busy
  runtime would hold it back.
- **Emergency stop through the UI only** — a hung UI thread would make it unreachable.
- **A separate watchdog process with its own connection** — survives a crash of the app, but many
  command stations accept one client only or share its session state, and it doubles the
  connection logic; reconsidered if the fault-injection results ask for it.
- **Relying on the hardware's own stop buttons** — they stay the last line, but they do not stop
  what the app's automation does, and not every user keeps them within reach.
- **One writer thread per connection that checks the stop before every frame** — the simplest
  lane and within the budget in the M0a spike, but the stop shares its thread with the drive
  frames, against rule 3, and waits out the writer's pacing pause.
- **Lane and queue writer sharing the connection behind a lock** — as fast in the spike, but in
  three of its runs a drive frame followed the stop, and the lock is shared with other work,
  against rule 3.
- **Normal thread priority** — under load in the spike the latch thread waited up to 49 ms, and
  one stop arrived after 52.7 ms.
- **`THREAD_PRIORITY_TIME_CRITICAL` on Windows** — above the normal threads of programs in the
  High priority class too, but no better than `THREAD_PRIORITY_HIGHEST` under load in the spike.
- **Waiting for deadlines in ticks of the system timer** — a watchdog's stop started up to 20.6 ms
  after its deadline in the spike.
- **Leaving the frames below the app to the operating system's buffers** — in the spike a stop
  behind a slow peer's buffered frames arrived after a median of 0.22 to 1.1 s and at worst 5 s,
  and on TCP one stop in 50 was not confirmed within 5 s.
- **Quitting or disconnecting without a stop** — the trains of the automation drive on at their
  last speed with nothing watching them.
- **Stopping only the trains Spurwerk drives, with track power left on** — other throttles could
  drive on, but a running layout would be left without any of Spurwerk's safety functions.
- **Stopping only the backend that is disconnected or lost** — the rest of the layout drives on;
  @greluc chose the stop for the whole layout.
- **A configured safe state on connection loss with a default** (R-SAFE-3 until 2026-12-20) —
  nothing is stricter than the emergency stop for the whole layout, so under R-SAFE-5 no setting
  is left.
- **1 s without an answer as the loss limit**, like the command station's connection watchdog —
  shorter without supervision, but more false stops on short network drop-outs; @greluc chose
  3 s.
- **Triggering the stop on quitting only after the running calls end** — the trains would drive
  on for as long as the calls take.

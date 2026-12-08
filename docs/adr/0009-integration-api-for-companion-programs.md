# ADR-0009 — A local integration API for companion programs

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-08.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-EXT-20 · R-SEC-4 · R-SEC-5 · R-SAFE-7 · R-SAFE-9 · R-CTL-3 · R-DOC-7 · O-33 ·
  ADR-0008 · ADR-0011 ·
  [04](../plan/04-architecture.md) §3.5, §9 · [08](../plan/08-extension-system.md) §12

## Context

The sandbox of ADR-0008 cannot serve every need: a club's online service, a manufacturer's native
SDK, a large computation, or an existing tool written for another environment. @greluc asked on
2026-12-07 for extensibility in every conceivable direction. JMRI shows that an external protocol
lets other programs build on a model railway application, and our own `server` crate already
serves WiThrottle and the Z21 app to other programs (R-CTL-3, R-CTL-4), off by default and bound to
loopback (R-SEC-5). A new kind of client of `server` is a new data flow under the privacy gate and
needs @greluc's approval.

## Decision

We will offer an **integration API** for **companion programs** after 1.0 (O-33). The design
below stays a proposal that @greluc decides again before the API is built:

1. A versioned message protocol, JSON over WebSocket, served by `server`, with the read, write,
   event and capability model of extensions (08 §5.3, §7), without `connection` and
   `simulation.model`. Writes are command batches the domain checks; operation goes through the
   runtime's public commands and the interlocking.
2. Off by default and bound to loopback. A program pairs once with a token the user confirms and
   receives only the capabilities the user grants it; rate limits per program. The LAN only by the
   user's explicit choice and with TLS (R-SEC-4, R-SEC-5).
3. Connected programs appear in the component list and can be disconnected. `runtime.command`
   needs the user's switch for the operating session; when a companion is lost, fails or is
   switched off, the runtime stops the trains it directed (R-SAFE-7).
4. The pairing dialog states that a companion program is a separate program outside Spurwerk's
   protection: Spurwerk guards its own memory, files, hardware and the interlocking, not the rest of
   the computer.
5. The data-flow inventory (04 §9.3, D4) lists what the API exposes; the protocol has a published
   reference (R-DOC-7).
6. A companion program's stop request is recognised on the listener's own thread, before any
   parsing queue or rate limit, and goes on a channel of its own to the emergency-stop latch: it
   can trigger a stop, never release one (ADR-0011, R-SAFE-9, 04 §5.2).

## Consequences

- Developers can connect anything, in any language, without the sandbox's limits, and Spurwerk
  still protects its data, its hardware and the interlocking.
- The protocol is a second compatibility promise next to the extension interface, and a network
  service with its own attack surface, fuzz target and security review (05 M9).
- Companion programs can do what the sandbox forbids on the user's computer; the user decides
  whom to pair with, and the documentation says so plainly.

## Alternatives considered

- **No external API** — safest, but needs that the sandbox cannot serve would require forks or
  changes to the app.
- **Native plug-ins** — rejected in ADR-0008.
- **A general remote-control API without capabilities** (as in many control programs) — simpler,
  but any local program could drive trains or read the Collection.

# ADR-0008 — Packages for data, sandboxed extensions for code

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted by @greluc on 2026-12-23 with version 1 of the extension interface (ADR-0059),
  after rules 3, 7 and 13 were brought in line with it
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-EXT-5 to R-EXT-19, R-EXT-21 · R-LIB-8 · R-AUT-8 · R-AUT-9 · R-SEC-7 · R-SEC-9 ·
  R-SEC-10 · R-SAFE-7 · R-SAFE-8 · R-DOC-7 · O-10 · O-29 to O-32 · O-60 · ADR-0004 · ADR-0005 ·
  ADR-0006 · ADR-0007 · ADR-0009 · ADR-0011 · ADR-0020 · ADR-0024 · ADR-0057 · ADR-0059 ·
  [07](../plan/07-modularity-and-extensibility.md) §4 · [08](../plan/08-extension-system.md)

## Context

Users, clubs and developers want to add what the project will never ship itself: their own track
libraries, signal systems of small railways, the module standard of their club as a check, an
import from a niche program, a new electrical component, rules for their exhibition layout.
@greluc asked on 2026-12-07 for a plug-in or add-on system for authors and developers that is as
flexible as possible, extensible in every conceivable direction, while IT security, privacy and
protection against failure and data corruption stay guaranteed. Language packs (ADR-0006) already
show the way for texts. The initial plan asks that user scripts run only in a WebAssembly sandbox
without file system or network access; R-AUT-9 and R-SEC-7 make that a requirement, and ADR-0057
chooses the sandbox technology (O-10). Code from outside the project must not bypass
the interlocking or the emergency stop (R-SAFE-*), open connections (privacy gate) or make a
Project unreadable (R-NF-6). `AGENTS.md` rules out automatic download of code. The FSF reads an
interpreted program that uses bindings to GPL facilities as linked to them (GPL FAQ, checked on
2026-12-07).

## Decision

We will extend the app from outside in tiers ([08](../plan/08-extension-system.md) §2), the lowest
tier that serves a need first, and distribute data and code as **packages**:

1. **Package envelope.** One ZIP file with the extension `.spwkpkg` and a manifest `manifest.json`
   (ID, version, kinds, SPDX licence with its text, authors, requirements, dependencies; for an
   extension also its contributions, capabilities and languages). Format, file extension, signature
   scheme and index format: ADR-0024 (O-29), with an index signed with minisign that pins every
   package by its hash. Packages are installed, updated (with the previous version kept) and removed
   only on the user's action, from a file or an index the user added (R-LIB-8).
2. **Data packages** hold no code: language packs, theme packs (ADR-0010), track libraries,
   accessory libraries (R-LIB-11), structures, vehicle types, signal systems, rule tables, own
   decoder definitions, Project templates, article database releases, and later operator styles,
   sound profiles and asset packs. An operator style only selects among the operating-rule sets
   built into `interlocking` and adds none. Each kind has a parser with limits and a fuzz target.
   Packages the app builds, Project templates and submissions to the article database leave out
   Catalogue entries imported from a third-party installation, and the app lists what it left out
   (ADR-0020, O-60).
3. **Extensions** are code that can extend every activity (08 §3): they implement the extension
   points of ADR-0007 that are open to them, attach facets to any object and define new object kinds
   (08 §4), offer versioned services to other extensions (08 §5.4), and include script languages as
   extensions (08 §5.5). Version 1.0 of the interface opens stage 1 of 08 §15 and user scripts; the
   other kinds follow in minor versions (ADR-0059 rule 1). Closed to them: the emergency-stop path
   (ADR-0011), the interlocking's conflict and locking logic, track power and safety limits, the
   Project format, the sandbox and the capability checks. An extension may trigger the emergency
   stop through a channel of its own, never rate-limited, but never release it (ADR-0011 rule 6).
   Protocol drivers need an ADR of their own and @greluc's approval.
4. **Declared before run.** An extension's contributions, schemas and capabilities are in its
   manifest; the app shows them before any of its code runs, and activates the extension only when
   a contribution is used (08 §5.1, §5.2).
5. **Sandbox.** Extensions run in a sandbox (ADR-0057, 08 §6), each in a process of its own,
   without file system, network, processes, threads or wall-clock time, deterministic, with limits
   per call and instance, through a language-neutral interface description so that any language
   compiling for the sandbox can be used. How they run in a browser version is decided with that
   version (ADR-0057 rule 11).
6. **Capabilities.** An extension declares what it needs from a fixed list (08 §7); the user grants
   each at install, marked by risk, and an update that needs more asks again. Calls between
   extensions run with the capabilities both hold. No capability gives file paths, network access,
   the clipboard or screen, other settings or other extensions' data, UI drawing, track power on, a
   loosened safety limit, or a delayed or released emergency stop.
7. **Integrity and failure.** Extensions read immutable snapshots and propose edits, which the user
   sees as a preview and the app applies as command batches the domain checks, whole as one undo
   step. Their data is their own part of the Project file with its own schema version, checked on
   every write; a damaged or orphaned part never stops a Project from opening, and a Project never
   contains code. Calls never run on the UI or runtime thread; a trap, hang or limit ends the call,
   not the app. Safe mode, quarantine and the kept previous version allow recovery (08 §9).
8. **Operation.** Extensions act only through the runtime's public commands and the interlocking,
   rate-limited, outside the runtime thread, and only while the user has switched them on for the
   operating session; when one fails or is switched off, the runtime stops the trains it directed.
9. **UI and texts.** Extensions declare views, canvas tools from interaction primitives and
   contributions; the app renders them. Emergency stop and track power are reserved, and every
   extension element carries an origin mark. Texts are Fluent messages under the package ID.
10. **Versioning.** The extension interface is versioned `MAJOR.MINOR`; minor versions only add,
    including newly opened extension points, and the app offers each extension the minor version it
    was built against (ADR-0057 rule 8); the previous major version stays supported for one
    release after a new one.
11. **Distribution of code.** Extensions install on the user's action from a file the user chose
    or from an index the user added (O-30). The project runs one index (ADR-0016 rule 5) under the
    policy of 08 §10.2; an index of a third party may offer extensions too, and the app says that
    the project does not review it. Revocations of an index take effect when the user refreshes
    it, never in the background.
12. **Licence.** An extension conveyed to others carries a licence compatible with
    GPL-3.0-or-later, and the project's index accepts only such extensions; there is no
    additional permission under GPL-3.0 §7. The development kit and the bindings it generates
    are GPL-3.0-or-later; the interface description is a specification under
    `MIT OR Apache-2.0` (ADR-0004 rule 12). Decided by @greluc on 2026-12-09 (O-31).
13. **Timing.** Data packages in M8b (language packs from M0); version 1 of the extension interface
    designed as a draft before M7 (ADR-0059), so the event rules of M7 use its extension point, and
    frozen with release 1.0; stage 1 of 08 §15 and user scripts, with one script language shipped
    with the app, in M8c as part of 1.0 (O-32); the further stages after 1.0.

## Consequences

- Authors extend every activity and the model itself without a release and without a Rust
  toolchain: with data and a text editor for most needs, with code in any language that compiles
  for the sandbox for the rest, and with companion programs (ADR-0009) beyond that.
- A Project stays readable and opening one runs nothing, whatever packages its author had.
- The sandbox, the capability checks, the declarative UI, facets and object kinds, services and the
  versioned interface are a large piece of work, and the interface becomes a compatibility promise
  for every release.
- Release 1.0 waits for the sandbox, stage 1 and user scripts (O-32), and the project's index
  reviews and rebuilds from source every extension it lists (O-30).
- Extensions are slower than built-in code and cannot draw their own UI; demanding features stay
  built-in components.
- Protocol drivers as extensions, the community path to the long tail of hardware, wait for their
  own safety ADR.
- A signed index shows who published a package but does not make it trustworthy; the limits and the
  sandbox apply to the packages it lists too.

## Alternatives considered

- **Native plug-ins as dynamic libraries** — full speed, but no stable Rust ABI, no sandbox, native
  code outside the register, no browser build.
- **Plug-ins as separate native programs without a sandbox** — any language and full speed, but a
  process alone keeps no plug-in from the user's files and network, and there is no browser build;
  kept as the tier of companion programs (ADR-0009) for what the sandbox cannot do.
- **One script language only (for example Rhai)** — simple, but ties every author to one language;
  kept possible as a script-language extension.
- **Scripts only, no extension kinds** — enough for automation rules, but checks, importers, object
  kinds and assistants would need releases.
- **Data packages only** — safest, but every format importer and every club's check rule would
  have to be built into the app.

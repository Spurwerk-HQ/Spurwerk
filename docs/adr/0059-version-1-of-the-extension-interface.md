# ADR-0059 — Version 1 of the extension interface

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted. Decided and accepted by @greluc on 2026-12-23 together with ADR-0008, whose
  rules 3, 6, 7 and 8 it refines. Settles the script subset that ADR-0057 rule 9 left open, and the
  starting values of the limits of ADR-0058 rule 8
- **Date:** 2026-12-23
- **Deciders:** @greluc
- **Related:** R-AUT-2 · R-AUT-3 · R-AUT-8 · R-AUT-9 · R-EXT-6a · R-EXT-7 · R-EXT-9 to R-EXT-12 ·
  R-EXT-14a · R-EXT-16 · R-IO-13 · R-SAFE-3 · R-SAFE-4 · R-SAFE-7 · R-SEC-7 · R-SEC-9 · R-SEC-10 ·
  O-10 · O-32 · O-95 · ADR-0008 · ADR-0011 · ADR-0016 · ADR-0020 · ADR-0057 · ADR-0058 ·
  [08](../plan/08-extension-system.md) ·
  [specification](../spec/extension/1.0.0-draft.1/README.md) ·
  [ticket](https://github.com/Spurwerk-HQ/Spurwerk/issues/229)

## Context

ADR-0057 and ADR-0058 decided how code from outside runs: as a WebAssembly component in a process of
its own, behind an interface written in WIT with one frozen package per minor version. What the
interface contains was open, and M7 builds its event rules on it. Extensions rely on it for years:
what version 1.0 gets wrong stays until version 2.

The questions were how much of 08 belongs in the first version, how an extension reads and changes a
Project, what a script may do on the layout and who has the last word over a train, what happens to
data whose extension is gone, how a later version stays compatible, and which Python a user writes.

The draft was tried on 2026-12-23. `wit-parser` 0.254.2 reads it, `wit-bindgen` 0.64.1 makes Rust
bindings for every world, and a sample extension with a check rule and a list, built through a world
that includes two of ours, became a component whose imports are only the functions it calls. Of an
interface from which it uses only types, no function appears. In Monty 1.8.0-beta.4 and CPython
3.13.14 two sample scripts and 305 short tests, one for each listed name and construct of the Python
subset, gave the same output.

## Decision

**Scope and freeze**

1. **Version 1.0 holds stage 1 only:** check rules, importers, exporters for files, lists and other
   documents, assistants, facets, and script languages with their user scripts. Everything else in
   08 §3 comes in later minor versions with the milestone that needs it, and its extension point is
   designed then, not before M7.
2. **A complete draft now, frozen with 1.0.** The WIT files, the rules beside them and the Python
   subset are in [`docs/spec/extension/`](../spec/extension/1.0.0-draft.1/README.md). They may change
   until release 1.0; pre-releases of the app promise no compatibility.

**Reading and editing**

3. **A typed view of its own.** Extensions read the Project through types of the interface (track
   pieces with ends and paths, curves, layers, drawings, blocks, signals, routes, addresses), not
   through the JSON of the Project format, so either can change without the other. They read the
   Catalogue, and with their own capability the Collection without its photos. Version 1.0 writes to
   neither.
4. **Extensions propose edits.** An extension returns a list of edits; the app checks it, shows a
   preview and applies all of it as one undo step once the user agrees, or none. Edits cover the
   track plan, heights, layers, drawings, labels, names, the extension's own facets and the control
   configuration.
5. **The control configuration has a capability of its own,** `project.edit.control`, with a high
   risk: a wrong block or address makes trains collide although every edit was undoable.
6. **Facets are declared as a list of fields** in the manifest: numbers, lengths, angles, choices,
   texts, dates, references to objects, and lists of these. The app checks every write against it and
   builds the form in the inspector from it. Without the extension the data stays unchanged; the
   inspector names the missing extension and says that data exists; a copied object takes its facets
   along; and an undoable command removes all data of one extension from the Project.
7. **An exporter returns a document or bytes.** A document consists of headings, texts, tables and
   figures, which the app shows, prints and writes as accessible PDF or as CSV. Bytes are for formats
   of the extension's own; the app refuses PDF among them, because it could not vouch for its
   conformance (R-IO-13).

**Operation**

8. **What a script may command:** drive trains and switch their functions, set turnouts and
   accessories, request and release routes, send a train to a destination, switch track power off,
   and trigger the emergency stop. It cannot set a signal's aspect, switch power on or program a
   decoder.
9. **A script takes a train over and gives it back.** The train then has the control mode **script**,
   which always includes the protection of "manual with protection". The user can take the train back
   at any time; a stop works at once, the hand-over follows R-AUT-3, and the script's further commands
   for it are refused. When a script ends, fails or is switched off, the runtime stops its trains. A
   triggered emergency stop ends every script.
10. **A script is a procedure** that runs from top to bottom and waits in calls. The user or an event
    rule starts it.
11. **A script can also be a condition of an event rule.** Each answer is a fresh run without
    memory, without commands and without waiting, within a deadline. The runtime never waits for it:
    the answer arrives as an event, and the runtime checks the built-in conditions again before the
    rule acts. Without an answer in time the rule does not act, also where the condition is negated,
    and the app reports it.
12. **Script languages by others are possible from 1.0.** Such an interpreter is an extension like any
    other: compiled at every start, which takes seconds, and its scripts run with what both grants
    allow.

**The Python subset**

13. **Language and modules are listed** in the
    [specification](../spec/extension/1.0.0-draft.1/python/README.md), with the points where the two
    interpreters differ. Beside the modules for calculation and data structures it includes `re`,
    `datetime` and `decimal`. Time, waiting, random numbers and everything of the layout come from the
    app's own module, **`spurwerk`**.
14. **The check of a script runs in the sandbox** too, as a function of the script language, because it
    parses a text from someone else.

**Compatibility**

15. **Fallbacks and defaults are lines of a fixed form** in the comments of the WIT files, and so are
    the capability and the first version of an item. CI reads them with `wit-parser` and compares each
    minor version with the one before.
16. **Every enum the app sends that may grow has a neutral case** as its fallback. Any other growth
    comes as a new function.
17. **An extension cannot ask whether a function exists,** because the app always offers it exactly
    the version it was built against (ADR-0057 rule 8).
18. **Limits:** the starting values are in 08 §6. The measurements of O-95 may change them until
    release 1.0. After that a minor version may loosen a limit, never tighten it. The number of
    counted computing steps is not promised.

## Consequences

- An extension keeps working when the Project format changes, but every new kind of object needs its
  types in the interface before an extension can see it.
- Data flows through the app's own types twice, in and out of the sandbox. The spike measured 23 to
  30 ms for a check over 5,000 pieces.
- An extension cannot change anything without the user seeing it first. Nor can it work unattended on
  a Project, such as over a folder of files.
- Whoever grants `project.edit.control` lets an extension propose what decides where trains stop; the
  preview is the last check, and it is only as good as the user's look at it.
- The runtime gets a fifth control mode and asynchronous conditions, both before M8c and tested on the
  virtual layout.
- A rule with a script as its condition reacts later than one without, and may not act when the
  computer is busy. The user guide says so and advises built-in conditions for anything that must not
  be missed.
- The app needs a form builder from declarations, a preview for any list of edits and a layout of
  documents, all of which it needs for its own assistants and lists as well.
- Exception classes, `enum` and `async` are missing from the Python that ships, so many scripts from
  elsewhere need changes.
- `re`, `datetime` and `decimal` differ between the interpreters in small points. Each is written down
  and tested, which makes the conformance suite larger and a change of the interpreter harder.
- The lists of the subset rest on a beta of Monty and are checked again on the first stable 1.8.

## Alternatives considered

- **Designing every extension kind now** — one interface from the start, but its types would be
  guesses about parts of the app that do not exist.
- **Freezing version 1.0 before M7** — a promise two milestones before the first real extension uses
  it.
- **The Project format's JSON as the view** — nothing to design, but every change of the format would
  break extensions, and each would parse the whole Project.
- **Edits applied while the extension runs** — simpler for authors, but the Project would change
  without a preview, and a failure halfway would need a rollback.
- **Editing the control configuration under `project.edit`** — one capability less, but the user could
  not grant the harmless edits alone.
- **Any JSON Schema for facets** — more freedom, but no form the app could build and no limit on what
  it must check.
- **PDF from extensions** — would allow any layout, without a way to guarantee accessibility.
- **Scripts that react to events with functions** — common elsewhere, but harder to read for a
  sequence such as a shuttle train, and each function would need rules for overlapping.
- **Scripts as actions only** — no asynchronous conditions in the runtime; rejected by @greluc, because
  conditions that need a calculation could then not be written at all.
- **A question whether a function exists** — contradicts the frozen version per extension.
- **The modules `time`, `random` and `asyncio`** — familiar, but they would hide that time and chance
  come from the app.

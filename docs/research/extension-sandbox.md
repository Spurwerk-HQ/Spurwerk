# Sandbox technology and script language for extensions at source

> **Doc type:** Historical record — research findings for
> [Sandbox technology and script language for extensions at source (O-10)](https://github.com/Spurwerk-HQ/Spurwerk/issues/226).
> Last reviewed: 2026-12-23.

## Question

Which technology runs extensions and user scripts in the sandbox, in which interface description is
the extension interface written, and which one script language ships with release 1.0 (O-10)? The
sandbox must meet 08 §6.

## Method

Six read-only studies on 2026-12-23, over the network only: crates.io, the projects' repositories at
their release tags, their documentation, their GitHub security advisories and the RustSec database.
Nothing was downloaded, built, run or measured. Every speed and size is somebody else's figure, and
every statement about behaviour comes from documentation or source code. Key facts
were read a second time in a separate pass.

The first three studies compared the options. @greluc then chose `wasmtime` LTS with Pulley, so
three more studies looked at the consequences of that choice. **Where a follow-up differs from a
first study, the follow-up applies.**

| Part | First study | Follow-up on `wasmtime` 48 LTS |
|---|---|---|
| Engine | [comparison](extension-sandbox-engine-comparison.md) | [wasmtime LTS with Pulley](extension-sandbox-engine-wasmtime-lts.md) |
| Interface description | [comparison](extension-sandbox-interface-comparison.md) | [components on wasmtime](extension-sandbox-interface-wasmtime.md) |
| Script language | [comparison](extension-sandbox-script-comparison.md) | [Python interpreters on wasmtime](extension-sandbox-script-wasmtime.md) |

## Answer

The decisions @greluc made on these findings are in ADR-0057 and in the resolution of the ticket.

| Point | Recommended by the studies | Decided by @greluc on 2026-12-23 |
|---|---|---|
| Engine | `wasmi` 2.0.6 with `auto-dispatch` | `wasmtime` 48 LTS with the Pulley interpreter |
| Interface description | WIT; on `wasmtime` real components, one frozen package per minor version | As recommended |
| Script language | Python, run by Monty | A documented subset of Python 3 that both Monty and CPython run |
| Where extensions run | Open; a separate process raised as the one structural alternative | A process of its own for each extension |
| Operating-system restriction of that process | A goal to be checked per platform | None |
| Browser version (R-NF-11) | An ADR of its own with that version | As recommended |

## What the studies could not settle

- Speed, compile time, start-up and memory on Pulley, above all of the Python interpreter, which
  each script's process compiles again.
- What a call costs across the process boundary. The studies assumed the app's own process.
- The size of a Monty component without the type checker, and whether it builds as assumed.
- Whether `wasmtime` 48 runs in a browser.
- How far an operating system could restrict the extension's process without `unsafe` of our own; no
  study read this.

## Corrections to the first studies

- wasmi issue [#2047](https://github.com/wasmi-labs/wasmi/issues/2047), described as an open defect in
  the engine comparison, was closed on 2026-12-18; the fix is on `main` and in no release.
- 04 §10 said that `wasmi` limits the module size through `EnforcedLimits`. It does not: the only cap
  on the module size is a fixed one of 1 GiB.

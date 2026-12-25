# ADR-0057 — Extensions as WebAssembly components on `wasmtime` LTS, each in a process of its own

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted. Decided and accepted by @greluc on 2026-12-23 on findings read at the
  sources, before anything was built; the sandbox spike measures what rule 10 lists. Measured on
  2026-12-23: ADR-0058 settles rule 10 except the values of the limits (O-95), completes rules 3
  and 4, and makes an exception to rule 2 for the script interpreter the app ships
- **Date:** 2026-12-23
- **Deciders:** @greluc
- **Related:** R-AUT-9 · R-EXT-6 · R-EXT-9 · R-EXT-11 to R-EXT-13 · R-EXT-15 · R-EXT-16 · R-NF-11 ·
  R-SAFE-7 · R-SEC-2 · R-SEC-7 · R-SEC-9 · R-SEC-10 · O-10 · O-32 · ADR-0004 · ADR-0007 · ADR-0008 ·
  ADR-0011 · [04](../plan/04-architecture.md) §3.5, §5.4, §10, §11 ·
  [08](../plan/08-extension-system.md) §5, §6, §9 ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/extension-sandbox-o10/docs/research/extension-sandbox.md)

## Context

Extensions and user scripts run in a sandbox that ships in 1.0 (O-32), and 08 §6 says what it must
do: isolation, limits, determinism and extensions in more than one programming language. O-10 left
open which technology runs it, in which description the extension interface is written and which one
script language ships with the app.

The research on branch `research/extension-sandbox-o10` (never merged, every source read on
2026-12-23, nothing built, run or measured) found:

- **Engines.** `wasmi` 2.0.6 is a pure-Rust interpreter without a Component Model; its 2.x executor
  is new, its first three releases were yanked, and in effect one person maintains it. `wasmtime`
  48.0.12 (2026-12-17) is a long-term release: every twelfth major version gets security fixes for
  24 months. With its Pulley interpreter it makes no executable memory. It is the only engine read
  with a Component Model its project counts as Tier 1.
- **What Pulley does not do.** Cranelift compiles the extension to bytecode and emits the bounds
  checks that Pulley relies on, so a compiler bug can still break out of the sandbox:
  GHSA-grwg-pjfq-cww7 (critical, 2026-12-04, fixed in 48.0.11) names Pulley. Pulley is Tier 2, and
  the project's security policy covers Tier 1 only, although it did fix Pulley bugs in the 48 line.
- **What the limits do not cover.** Compiling runs outside every limit of the engine and cannot be
  cancelled, and a fault of the engine ends the process it runs in. Loading bytecode compiled
  earlier needs `unsafe`, which our lints forbid, so an extension is compiled again at every start.
- **Growing interfaces.** The Component Model compares types by structure. An extension built
  against an enum with three cases does not link to a host whose enum has four, so the rule of 08
  §5.7, that a minor version may add cases with a fallback, needs work on the app's side.
- **Script languages.** No JMRI script runs unchanged in any candidate, because those scripts call
  JMRI's Java classes. Python and Lua have an engine that suits the sandbox. Monty (MIT,
  pure Rust) runs a growing subset of Python; CPython 3.15 runs as a component built with
  `componentize-py`. RustPython 0.6.0 needs a library under LGPL-3.0-only.
- **Browser.** `wasmtime` has no supported build for a browser. Another project compiles
  version 49 for it; whether 48 can do it is unknown.

## Decision

1. **Engine.** Extensions run on `wasmtime`, always on a long-term release and first on 48.0.x, with
   the Pulley interpreter on every platform. It is built without default features, with `std`,
   `runtime`, `cranelift`, `pulley` and `component-model`, so it compiles no C on Windows and the
   small file `helpers.c` on Linux and macOS (04 §11, approved by @greluc). `extension-host` keeps
   the engine behind an interface of its own; no other crate names it.
2. **A process of its own for each extension.** Every active extension, and every user script with
   its interpreter, runs in a separate process that `extension-host` starts on demand and ends when
   the extension is idle, disabled or too slow to answer. Only that process parses and compiles the
   extension's code. A crash, a hang or a compilation that takes too long ends that one process,
   never the app.
3. **The app trusts nothing from that process.** Capabilities, the validation of results, the rate
   limits and the interlocking stay in the app. The app reads the process's messages as
   untrusted input, with limits and a fuzz target (R-SEC-2). The process is given the code and the
   data its capabilities cover, never a path, a secret or the environment of the app. It ends when
   its connection to the app closes.
4. **Emergency stop.** A stop request of an extension leaves its process on a channel of its own,
   and the app recognises it where it reads it, before any queue or rate limit, on a thread that
   does nothing else (ADR-0011 rule 3). When the process of an extension in operation ends, the
   runtime stops the trains it was directing (R-SAFE-7).
5. **No restriction by the operating system.** The process keeps the rights of the user's account.
   It contains crashes and hangs, not an escape: code that breaks out of the WebAssembly sandbox can
   reach the user's files and the network. 08 §10.1 and the user guide say so.
6. **Limits.** Every call has a fuel budget, which is deterministic, and a deadline in real time;
   ending the process is the last resort behind both. Memory, tables, handles and the bytes passed
   per call have limits, and a size limit applies before a file is parsed. Garbage collection,
   64-bit memories, threads and SIMD are switched off, and NaN values are made canonical.
7. **Interface.** The extension interface is written in WIT, and an extension is a WebAssembly
   component that calls and is called synchronously. The install check reads its imports and refuses
   any that is neither part of the extension interface nor a declared service, `wasi:` imports among
   them.
8. **Minor versions.** Each released minor version is a frozen WIT package. The app offers an
   extension exactly the version it was built against and converts at the edge: a case the extension
   does not know becomes its declared fallback, a new field its declared default. The rules are in
   08 §5.7. This replaces "enum variants with a defined fallback" as a rule for the extension.
9. **Script language.** The app ships **a documented subset of Python 3**, the part that both Monty
   and CPython run. The subset, not an interpreter, is the promise: a checker of ours refuses
   anything outside it before a script runs, and a conformance suite runs on both. Monty is the
   first choice, from its first stable release that covers the subset, and CPython takes its place
   if the spike says so. Native code inside an interpreter that the project ships needs a row in 04
   §11, even though it runs only in the sandbox; the code of other people's extensions needs none.
10. **What the spike settles.** These points stay open for the sandbox spike, and none changes a
    rule above: the interpreter that ships; the values of the limits; how the app and the process
    exchange messages and whether the process is the app's own program in another role; what a
    process costs in start-up, memory and time per call.
11. **Browser version.** How extensions run in a browser version (R-NF-11, after 1.0) is decided
    with that version in an ADR of its own.
12. **Updates.** A release of `wasmtime` that fixes a security flaw in a part we build triggers a
    security release of Spurwerk. The move to the next long-term release is planned within the
    year in which both are supported.

## Consequences

- Authors get ready tools for components in Rust, JavaScript, Python and MoonBit, and the app gets
  typed bindings from `wasmtime` instead of a generator and type checks of our own.
- A faulty extension costs the user that extension and nothing else, and safe mode and quarantine
  see a process that ended rather than an app that did.
- Every active extension and every running script costs a process: its memory, its start and a new
  compilation, which for a script includes the interpreter. Nobody has measured how much. If the
  spike shows that this is too much, a new ADR changes rule 2.
- Every call crosses a process boundary. That matters most for simulation models with a deadline per
  time step (08 §15 stage 3, after 1.0).
- Services between extensions (08 §5.4) pass through the app from one process to another.
- Against malicious code, the walls are the WebAssembly sandbox, the user's choice of what to
  install, the review of the project's index and quick security releases. Expect the last often:
  48.0.x had twelve patch releases in its first four months.
- One small module per supported minor version converts types, until its major version is dropped.
- Changing the engine later means that published extensions are built again, though the WIT files
  stay valid. The Component Model is a proposal in phase 1 of the WebAssembly standard.
- Python here is not Python everywhere: scripts cannot define exception classes of their own, the
  standard library is mostly missing, and scripts from JMRI need rewriting. The user guide says so.
- `cargo-deny` covers the engine, because RustSec lists the advisories of `wasmtime`.

## Alternatives considered

- **`wasmi`** — pure Rust, no native code and the same engine in a browser, recommended by the
  research; rejected by @greluc. It has no Component Model, so the bindings, the type checks and the
  tools for other languages would be ours, and it has one maintainer in effect.
- **`wasmtime` with native code generation** — much faster, but it needs executable memory and adds
  the bugs of a code generator per processor.
- **Core modules with WIT as the description** — a smaller attack surface and any engine, but the
  calling convention, the generator and the type checks would be security code with a single user.
- **Messages in Protobuf or CBOR** — formats that grow by design, but type errors would show only
  while the extension runs, and the glue for every language would be ours.
- **Extensions in the app's process** — simplest and fastest, but a fault of the engine would end
  the app with the operation runtime, and a compilation that hangs could not be ended.
- **One process for all extensions** — one compilation of the interpreter and less memory, but one
  crash would end every extension and script; rejected by @greluc.
- **A process restricted by the operating system** — the strongest wall against an escape, with a
  mechanism of its own on every platform that nobody has read yet; rejected by @greluc.
- **Lua, JavaScript, Rhai or another script language** — Lua's engine is a young port by one person,
  JavaScript's mature engine is written in C and a forgotten `await` fails silently there, and few
  people know Rhai. Users of JMRI's scripts already know Python.
- **RustPython** — the most complete Python in Rust, but its release needs a library under
  LGPL-3.0-only.
- **Supporting MicroPython as well** — a very small third interpreter, but the subset would lose
  `match`, dataclasses and the order of dictionaries, and MicroPython has no released build for
  WASI.

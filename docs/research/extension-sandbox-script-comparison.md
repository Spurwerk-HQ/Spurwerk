# Script language for release 1.0 (O-10, part "script language")

> **Doc type:** Historical record — research findings for
> [Sandbox technology and script language for extensions at source (O-10)](https://github.com/Spurwerk-HQ/Spurwerk/issues/226).
> Last reviewed: 2026-12-23. Overview: [extension-sandbox.md](extension-sandbox.md).

Read on 2026-12-23, over the network only. Nothing was built, run or installed, so every statement about behaviour
is what a project documents or what its source says at the pinned tag. **[R]** = read at the source,
**[I]** = my inference, **unverified** = no primary source found.

## 1. Result

**Ship Python, run by `monty`** (pydantic, MIT, pure Rust), **from 1.8 on, subject to a spike.** Keep
`rustpython-vm` as the second Python engine, so the language choice does not hang on one project.

- **Runner-up language: Lua 5.4**, run by `omnilua`. It is technically the best fit for the sandbox today, but it is a
  one-person, AI-assisted port that is seven months old.
- **Strongest alternative on engine maturity: JavaScript** (`quickjs-ng` through `rquickjs`), which is C.
- **Rhai**, the candidate named in 04 §10, has the best limits and an official raw-wasm CI build, but no way to suspend
  a script by itself, and it is a language hardly any hobbyist knows.

Three findings drive this:

1. **`wasmi` 2.0.6 has no WebAssembly exception handling** (marked "planned" in its feature table). Engines built on
   C `setjmp`/`longjmp` or C++ exceptions therefore do not run in it as their usual wasm builds: **PUC Lua, Luau and
   MicroPython** drop out for now. Interpreters in Rust and QuickJS, whose core does not use `setjmp`, are not affected.
2. **A blocking wait is possible in every language through `wasmi`'s resumable calls**, but `wasmi` itself warns that
   this is a non-standard API and a lock-in. A browser's own engine (08 §6, R-NF-11) would not offer it. An interpreter
   that suspends by itself is therefore worth much more. Monty, Lua, Python in general and JavaScript can do that;
   Rhai cannot.
3. **RustPython 0.6.0 needs `malachite`, which is LGPL-3.0-only.** That clashes with the aim of ADR-0004 (nothing that
   ties the product to GPL-3.0). Its main branch can use `num-bigint` instead, but that is not released yet.

## 2. How a script waits for an event

The typical script is "wait until block 5 is free, then drive".

| Way | How | Languages | Runs on a browser's own engine? |
|---|---|---|---|
| **A. The engine suspends the whole instance** | The host function returns a host error. `Func::call_resumable` gives back `ResumableCall::HostTrap`, and `resume` continues later with the host function's result. One wasm instance per script [I] | all, Rhai included | No. `wasmi` documents it as "a non-standard WebAssembly API" that "might mean a lock-in" [R] |
| **B. The interpreter suspends** | The interpreter returns to its caller with the script's state kept in its own heap; the host calls again when the event arrives | Monty (every host call), Lua (coroutine), RustPython (generator with `yield`), JS (`await`) | Yes [I] |
| **C. Callbacks only** | The script registers functions and ends; the host calls them | all | Yes |

`wasmi` sources, tag `v2.0.6` [R]:

- `call_resumable` with the lock-in note: `crates/wasmi/src/func/mod.rs` lines 459–482
  (<https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/func/mod.rs#L459-L482>)
- `ResumableCall` (finished, host trap, out of fuel) and `ResumableCallHostTrap::resume`:
  `crates/wasmi/src/engine/resumable.rs` lines 118–126 and 337–352. The host error "is guaranteed to never be a Wasm
  trap" (lines 295–298). Out-of-fuel calls resume the same way (lines 368–433), so a long script can be sliced.
- Exception handling "planned": `README.md` line 70; the open issue is
  <https://github.com/wasmi-labs/wasmi/issues/1137>.
- Translation is lazy by default (`engine/config.rs` lines 448–456), which softens the cost of a large module [I].

Consequences:

- With A, a suspended script keeps a whole interpreter instance alive. With B, many scripts can share one instance, at
  the price of one trap ending all of them. One instance per script stays the better isolation (08 §9.1) either way [I].
- With A, a host function that calls back into the guest and suspends inside that inner call is a trap for the outer
  one. The interface should avoid nested calls [I; not found in the documentation].
- With JS and with RustPython generators the author must write `await` or `yield`; a forgotten one is a silent bug.
  In Monty and Lua the wait looks like an ordinary call.

## 3. Comparison

| | **Monty** (Python) | **RustPython** (Python) | **omniLua** (Lua) | **Rhai** | **QuickJS-ng / rquickjs** (JS) | **Boa** (JS) | **MicroPython** | **PUC Lua / Luau** |
|---|---|---|---|---|---|---|---|---|
| Newest stable | 1.7.0, 2026-11-24 (1.8.0-beta.4, 2026-12-18) | 0.6.0, 2026-10-02 | 0.7.6, 2026-11-28 | 1.27.0, 2026-10-21 | 0.18.0, 2026-11-01 / 0.15.0, 2026-11-27 | 0.22.0, 2026-08-28 | 1.29.0, 2026-08-24 | 5.5.1, 2026-08-05 / 0.751, 2026-12-18 |
| Licence | MIT; crate `MIT AND Python-2.0.1` | MIT, **but needs LGPL-3.0-only `malachite`** | MIT | MIT OR Apache-2.0 | MIT / MIT | Unlicense OR MIT | MIT (core) | MIT / MIT |
| Language of the engine | Rust | Rust | Rust | Rust | **C** | Rust | **C** | **C / C++** |
| Raw wasm without WASI or JS | Code supports it; clock and entropy need replacing; upstream CI uses `wasm32-wasip1` | **Official example, tested in CI, fixed hash seed** | **CI package gate**; imports are its own host functions | **In CI** without default features | **Documented**, one import (clock) | Documented only with the JS bindings | No: Emscripten | No: Emscripten or exceptions |
| Runs in `wasmi` 2.0.6 | Expected [I] | Expected [I] | Expected [I] | Expected [I] | Expected [I] | Expected [I] | Not as shipped | Not as usually built |
| Published wasm size | 28.3 MB **with** type checker and time zones | 56.5 MB WASI program with the standard library; 5.6 MB old browser build | **1.27 MB** | "less than 400KB" | 0.53 MB (quickjs-emscripten), 1.56 MB (WASI reactor) | 21.3 MB browser build | 0.45 MB | Luau.Web.js 4.4 MB |
| Script suspends by itself | **Yes, at every host call**, also `async` | `yield`, `async` | **Yes, coroutines** | **No** | `await` | `await` | `yield`, `async` | coroutines |
| Own limits | memory, time, recursion, number of suspensions; **no operation count** | recursion only | instructions, memory (sampled) | operations, call levels, sizes, variables; no total memory | memory, stack, interrupt callback | loop iterations, recursion, stack; no memory | heap size | hooks / interrupt |
| Known by developers (Stack Overflow 2025) | Python 57.9 % | same | Lua 9.2 % | not listed | JavaScript 66 % | same | 2.3 % | 9.2 % |

Sources for dates and licences: crates.io API and GitHub releases API, both 2026-12-23. Survey:
<https://survey.stackoverflow.co/2025/technology>. Sizes: §4 to §9, all project-published, uncompressed.

`wasmi`'s fuel and `StoreLimits` cap operations and memory for **all** of them from outside. Inner limits only make the
error message better (a line number instead of "stopped") [I].

**Pinned sources.** A path without a link below belongs to the repository and ref in this table.

| Project | Ref read |
|---|---|
| wasmi | <https://github.com/wasmi-labs/wasmi/tree/v2.0.6> |
| Monty | <https://github.com/pydantic/monty/tree/v1.7.0>, beta: <https://github.com/pydantic/monty/tree/v1.8.0-beta.4> |
| RustPython | <https://github.com/RustPython/RustPython/tree/2026-12-21-main-113> (no Git tag exists for 0.6.0) |
| omniLua | <https://github.com/ianm199/omnilua/tree/v0.7.6> |
| Rhai | <https://github.com/rhaiscript/rhai/tree/v1.27.0> |
| Lua, Luau | <https://github.com/lua/lua/tree/v5.5.1>, <https://github.com/luau-lang/luau/tree/0.751> |
| MicroPython | <https://github.com/micropython/micropython/tree/v1.29.0> |
| QuickJS-ng, rquickjs | <https://github.com/quickjs-ng/quickjs/tree/v0.18.0>, <https://github.com/DelSkayn/rquickjs/tree/v0.15.0> |
| Boa | <https://github.com/boa-dev/boa/tree/337a3668a0dc86dd401ea20906e782249a64a228> (tag `v0.22`) |
| Starlark | <https://github.com/facebook/starlark-rust/tree/v0.14.2> |
| psm | <https://github.com/rust-lang/stacker/blob/master/psm/build.rs> (branch, not pinned) |
| JMRI | <https://github.com/JMRI/JMRI/tree/v5.19.2> |
| RustSec | <https://github.com/rustsec/advisory-db/tree/main/crates> (branch, read 2026-12-23) |

## 4. Monty (Python) — recommended

<https://github.com/pydantic/monty>, tag `v1.7.0` unless stated otherwise.

**1. Version, licence, upkeep.**

- 1.0.0 came out on 2026-09-25, and there have been seven minor releases since. 449 commits in the last 90 days, 9,623
  stars; several authors (samuelcolvin 542 commits, davidhewitt 233, rewitt94 120). It is backed by a company, Pydantic.
- `LICENSE` is MIT. The crate adds `Python-2.0.1` for three CPython modules it embeds (`colorsys`, `keyword`, `stat`;
  `crates/monty/stdlib/NOTICE`, `vendor.toml`). Python's own table marks 2.0.1 and "2.2 and above" as GPL-compatible
  (<https://docs.python.org/3/license.html>).
- **Purpose:** "a secure Python sandbox … for code written by AI". Pull requests from outside are accepted selectively
  (`CONTRIBUTING.md`).
- The internal crates are pinned exactly, "because the crates' APIs change between minor releases" (`Cargo.toml`).
- `rust-version` is 1.98, below our 1.101.

**2. WebAssembly.**

- CI builds a component for `wasm32-wasip1` and tests it in Node and a browser (`.github/workflows/ci.yml`, `build-wasm`,
  `test-browser`).
- `wasm32-unknown-unknown` is supported in code: `crates/monty-types/Cargo.toml` swaps in `web-time`, because
  "`std::time::Instant` panics" there. An outside embedder contributed that
  (<https://github.com/pydantic/monty/pull/554>). Upstream does not test it in CI.
- **To replace for our sandbox:**
  - **Clock.** `web-time` calls JavaScript's `performance.now()`, which `wasmi` does not have, and the clock is read each
    time the VM starts, even without a time limit (`crates/monty-types/src/resource.rs` lines 739–753, `resource/execution_clock.rs` line 35). Options: a
    `[patch]` of `web-time`, a small change upstream, or a `wasm32-wasip1` build whose few WASI imports the app answers.
  - **Entropy.** `getrandom` in `boundary_uuid.rs` line 18 and `types/random.rs` line 445 needs a custom backend.
  - **Policy for scripts.** `OsPolicy` can fix or hand to the host the date, sleep and the random seed
    (`docs/quickstart/rust.md`). This fits "time only from the `Clock`, seeded randomness" (08 §5.3).

**3. Size.** The npm module `monty.component.core.wasm` is 28,318,693 bytes (unpkg listing of `@pydantic/monty@1.7.0`).
It includes the `ty` type checker, the wire protocol and the time-zone database. **The bare interpreter needs a spike.**

**4. Limits and waiting.**

- `MontyRun::start` returns `RunProgress::FunctionCall` whenever the script calls a host function; `resume(value)`
  continues. So `wait_until_free(block)` is an ordinary call in the script, with no `await`, no thread and no engine
  feature. Each suspension carries its source position.
- Waiting for several things: `asyncio.gather`, `asyncio.create_task`, `asyncio.wait(..., FIRST_COMPLETED)`.
- `abort` ends a suspended script with an exception that it cannot catch (`crates/monty/src/run_progress.rs` lines 208–211). That suits "switching it off makes the
  runtime stop the trains" (08 §9.3) [I].
- A suspended script can be serialised (`monty::dump`). Loading is safe only for trusted bytes.
- Limits: memory (needs the `monty-alloc` global allocator), execution time, recursion (1,000 by default), suspensions
  (the direct host must count them itself). **There is no operation count**, and a time limit is not deterministic, so
  we would use `wasmi` fuel instead.

**5. Determinism.** Dictionaries follow Python's insertion order, and **sets keep insertion order too**, unlike CPython
(`docs/limitations/builtins.md` line 61). `ahash` is used inside; whether any iteration over it can reach a script is
unverified. Integers are unlimited, floats are `f64`; `random` with a seed gives CPython's sequence (documented example).

**6. Suitability.** Tracebacks "matching what CPython would produce", with line numbers.

- 1.7.0 lacks generator functions, `del` and decorators on methods (`@property`). **1.8.0-beta.4 adds all three**
  (`docs/limitations/index.md` at that tag, lines 25, 42 and 44).
- Still missing in the beta: user-defined exception classes, `async with`/`async for`, third-party packages.
- The optional type checker takes host stubs, so our interface could be described as a `.pyi` file. That file also gives
  completion in ordinary Python editors [I].

**7. Security.** No RustSec or GitHub advisory for the crate. Two fuzz targets run in CI for 60 seconds each, and Miri
runs too. The project has a bounty programme. 45 `unsafe` lines (rough count) in `monty`, `monty-types` and
`monty-macros`; the workspace sets `unsafe_code = "deny"`.
**Native code:** no C. `ruff_python_parser` is taken with `stacker`, which pulls `psm`. For wasm32, `psm`'s `build.rs`
links a **prebuilt object file** (`src/arch/wasm32.o`, `psm/build.rs` lines 54 and 110–124). See §12.

**8. Binding.** Very generic: an unknown name becomes `NameLookup`, a call becomes `FunctionCall` with name and
arguments, host objects forward attributes and methods by ID, and an unknown `import` is asked of the host. One
dispatcher can serve the whole interface; no binding by hand per function [I].

**What this is not:** JMRI's Jython scripts will not run. They subclass Java classes (`AbstractAutomaton`) and call JMRI
objects. The language carries over, the scripts do not. The user guide must say "a subset of Python".

## 5. RustPython (Python) — fallback engine

<https://github.com/RustPython/RustPython>, tag `2026-12-21-main-113`; crates.io 0.6.0.

- **Upkeep:** 1,446 commits in 90 days, 22,571 stars. The README says it "is not totally production-ready".
- **WebAssembly: the best-documented case of all.** `example_projects/wasm32_without_js` has "no JavaScript or WASI
  dependency", imports three host functions, sets `hash_seed = Some(0)`, supplies a failing `getrandom` backend and is
  tested in CI against a Wasmer host (`.github/workflows/ci.yaml` lines 1021–1033).
- **Licence problem.** `rustpython-vm` 0.6.0 depends on `malachite-bigint` 0.12, licence **LGPL-3.0-only** (crates.io;
  `malachite-base/Cargo.toml` upstream), not optional. Our `cargo-deny` rule would have to answer for it, and it would
  tie the shipped extension to version 3 [I]. On main, `crates/bigint` makes `num-bigint` or `malachite` a choice.
- **Size:** the WASI program with frozen standard library is 56,513,427 bytes. The old npm build is 5,627,254 bytes. The
  bare VM needs a spike.
- **Limits:** a recursion limit; no operation, memory or time limit found in `crates/vm`. All of that would come from
  `wasmi`.
- **Waiting:** generators (`yield wait_free(5)`), or way A of §2.
- **Advisories:** RUSTSEC-2026-0394, build environment (including secrets) compiled into the library, 0.3.0 to 0.5.0,
  fixed in 0.6.0. About 1,865 `unsafe` lines in `vm`, `common` and `stdlib`. `paste`, a direct dependency, has
  RUSTSEC-2024-0436. `psm` is a direct dependency, as in §4.

## 6. omniLua (Lua 5.1 to 5.5) — runner-up

<https://github.com/ianm199/omnilua>, tag `v0.7.6`.

- **What it is:** by its own `NOTICE`, "an AI-assisted port (a derivative work)" of PUC Lua 5.4.7 from C to Rust, MIT.
  It passes the official test suites of 5.4 and 5.5 with the portable settings.
- **Upkeep is the weak point:** the repository was created on 2026-05-22; one person made 1,683 commits; 49 stars.
  0.7.2 closed a use-after-free in the public API (`CHANGELOG.md`). Large performance rewrites follow each other in
  close order.
- **WebAssembly:** made for `wasm32-unknown-unknown`, with a package gate in CI. The hash seed is **fixed** on wasm
  (`crates/lua-vm/src/state.rs` lines 5733–5737), and there is no built-in clock there. Its ready module imports
  `lua_rs_host` functions (output, time, files); our own wrapper would leave out most of them [I].
- **Size:** 1,274,688 bytes for all five language versions, small enough to instantiate once per script [I].
- **Waiting:** coroutines; host functions can yield through the `async` feature, built "over the existing, tested
  coroutine machinery" (`async_impl.rs`). If the app starts every script as a coroutine, `wait_until_free(5)` looks
  like an ordinary call.
- **Limits:** instructions and memory, "can't be caught with `pcall`". Memory is sampled, so one large allocation can
  pass the ceiling briefly (`lib.rs` lines 4847–4852).
- **Determinism:** `pairs` order depends on hashes; with the fixed seed and the same allocation order it should repeat
  [I]. 64-bit integers and `f64` in 5.4.
- **Suitability:** a small language with a complete manual, and `lua-language-server` is active. It has traps for
  beginners: indexing from 1, globals by default, `~=`, tables for everything. In the hobby it is established:
  Traintastic, EEP and 3D-Modellbahn Studio use it (02 of our plan, lines 497, 498 and 551).
- **Security:** no advisories, no fuzzing found in its CI. 11 `unsafe` in the collector, 1 in the types and 5 in the
  runtime crate.

`piccolo` 0.3.3 (2024-06-16) is the cleaner Rust design (stackless, `fuel` per step), but it calls itself "very
experimental" (`README.md` line 29), lacks much of the standard library, and had its last commit on 2025-07-10. Unfit for 1.0.

## 7. PUC Lua 5.5.1 and Luau 0.751 — unfit while `wasmi` lacks exceptions

- Lua reports errors with `longjmp`, or C++ `throw` when built as C++ (`ldo.c` lines 71–105, tag `v5.5.1`). Luau uses
  C++ exceptions or `longjmp` (`VM/src/ldo.cpp` lines 12–68 and 161–163, `VM/include/luaconf.h` lines 64–66).
- wasi-sdk's `setjmp` "is built on top of the exception-handling WebAssembly proposal"
  (<https://github.com/WebAssembly/wasi-sdk/blob/main/SetjmpLongjmp.md>). Emscripten's other mode "emulates
  setjmp-longjmp using JavaScript".
- A host could imitate Emscripten's JavaScript helpers, or `LUAI_THROW` could be rewritten. Both are special work on
  the error path of a foreign interpreter [I]. Not recommended.
- `mlua` binds native Lua and does not count here.

## 8. MicroPython 1.29.0 — attractive, blocked for the same reason

- Smallest real Python: `micropython.wasm` is 449,553 bytes (npm 1.29.0-6). MIT core, C, 439 commits in 90 days.
- The official port needs Emscripten and is linked with `SUPPORT_LONGJMP=emscripten` (`ports/webassembly/Makefile`
  line 94). Its error handling is `setjmp`, except on processors with their own assembler (`py/nlr.h` lines 112–183).
- **Worth another look when `wasmi` gains exception handling.** It would then be a third Python engine.

## 9. JavaScript

**QuickJS-ng 0.18.0 / `rquickjs` 0.15.0**

- `rquickjs` documents `wasm32-unknown-unknown` "out of the box", with **one** import, the clock
  (`env.__rquickjs_host_now_us`; `README.md` of `v0.15.0`, lines 111–119). It links a **prebuilt `libc.a`** from
  wasi-sdk 24 (lines 134–136). An explicit stack limit is mandatory (lines 123–130).
- Sizes: 528,551 bytes (npm `@jitl/quickjs-ng-wasmfile-release-sync` 0.32.0) and 1,560,132 bytes (release asset
  `qjs-wasi-reactor.wasm`). Javy gives "at least 869 KB" for a static module.
- Limits: `JS_SetMemoryLimit`, `JS_SetMaxStackSize`, `JS_SetInterruptHandler`.
- `Math.random` is seeded from the clock (`quickjs.c` line 2881), so a clock given by the app also fixes the seed [I].
- **Memory safety is poor:** ten GitHub advisories in 2026, one critical. RUSTSEC-2026-0709 (2026-12-21) reports
  use-after-free bugs in `rquickjs-sys` before 0.15.0 and attacks in the wild, and says that **no tagged quickjs-ng
  release, 0.18.0 included, has the fixes**. Inside `wasmi` such a bug would stay in the instance [I].
- Language: known best of all, with `await` for waiting. Against it for this audience: `await` is easily forgotten,
  loose equality, one number type.

**Boa 0.22.0:** Rust, "experimental" by its README, over 90 % of the specification. Raw wasm is documented only with the
`js` feature. The npm module is 21,296,176 bytes. No memory limit. One old advisory, patched. Weaker than QuickJS on
every point except the implementation language.

**Nova** (1.0.0 on crates.io, 13 commits in 90 days, MPL-2.0) and **Brimstone** ("Not ready for use in production"; the
crate of that name belongs to someone else): unfit.

## 10. Rhai 1.27.0 — the earlier reading confirmed and corrected

- **Confirmed:** version, licence, limits (`src/api/limits.rs`), no total memory cap, 4 `unsafe`, no native code.
- **Upkeep:** active (226 commits in 90 days), but essentially one maintainer (schungx, 4,542 commits; the next has 84).
- **Added:** the raw wasm build is in CI: `--target wasm32-unknown-unknown --no-default-features --features std`
  (`.github/workflows/build.yml` line 135). The book states "less than 400KB".
- **Corrected:** without default features the hash seed is still random, drawn at **compile time** (`Cargo.toml` lines 23
  and 51–53), so `RHAI_HASHING_SEED` stays necessary for reproducible builds. For **scripts** this does not matter:
  object maps are `BTreeMap`s (`src/lib.rs` line 328) and iterate in key order.
- **Added:** `web-time` is an unconditional dependency on wasm (lines 195–196). `no_time` should remove its use [I].
- **Added:** RUSTSEC lists nothing for `rhai`; GitHub has one advisory (GHSA-67fv-9r7g-432h, stack overflow, up to 1.18.0).
  The "unmaintained" notice for its dependency `smartstring` was **withdrawn** on 2026-12-03.
- **New since 1.26/1.27:** "Grain", a bytecode compiler and VM, "no longer experimental" (`CHANGELOG.md` line 25). I found
  no way to suspend and resume a run in it.
- **No waiting:** `yield`, `async`, `await`, `spawn` and `thread` are only reserved words
  (<https://rhai.rs/book/appendix/keywords.html>). Only ways A and C of §2 remain.
- **Suitability:** good book, errors with positions, but hardly known; its language server has been untouched since
  2023-03-17.

## 11. Others in one line each

- **Starlark** (`starlark` 0.14.3, Apache-2.0): Python-like and deterministic, but the specification rules out `while`,
  recursion and exceptions ("Execution is finite"). Made for configuration; it cannot express "wait, then drive,
  repeat".
- **CPython / Pyodide** (314.0.8, MPL-2.0): `pyodide.asm.wasm` is 9,597,892 bytes and needs Emscripten and JavaScript;
  CPython's WASI build unpacks to about 54 MB according to Monty's comparison page. Too heavy.
- **Koto** 0.16.1 (MIT): pleasant, but at most one commit in 90 days, and unknown to users.
- **Rune** 0.14.2 (MIT OR Apache-2.0): async and generators, active; Rust-like syntax, unknown to users.
- **Steel** 0.8.3 (MIT OR Apache-2.0): Scheme; unsuitable for beginners.
- **Roto** 0.14.0 (BSD-3-Clause): statically typed and compiled to machine code; wrong model for this sandbox [I].
- **Gluon** 0.18.4 (MIT): functional with type inference; unsuitable for beginners.

## 12. Question to @greluc (not decided here): native code inside the sandbox

04 §11 registers native code that goes into the app. Two cases are not covered by its wording:

1. **C compiled to WebAssembly** (QuickJS, MicroPython, Lua). It cannot touch the host's memory, but building it needs a C
   compiler, and `rquickjs` ships a prebuilt `libc.a`.
2. **The prebuilt `wasm32.o` of `psm`**, pulled in by Monty (through `stacker`) and by RustPython. It is a small file, but a
   binary object nobody compiles here.

Does the register, with its approval, apply to code that only runs inside the sandbox?

## 13. What other programs offer

| Program | Scripting, from public documentation |
|---|---|
| **JMRI** 5.19.2 | Jython 2.7.4 bundled (`lib/README.md`), a separate GraalPy module, 198 `.py` files directly in `jython/`. "Only Python (Jython) is directly supported in the default installation." Scripts block in a thread of their own: `waitMsec`, `waitSensorActive`, `waitSensorState`, `waitSignalMastState`, `waitChange` (`AbstractAutomaton.java`). The how-to page prefers `waitChange` over polling loops. |
| **Rocrail** | XMLScript: XML files with `if`, `foreach`, `call`; needs a Support Key. Seen only in search extracts, as the wiki refused the page: unverified. |
| **Traintastic** | Lua with event handlers (`on_changed()`, `on_train_entered()`), manual `appendix/lua/events.md`. |
| **TrainController** | Macros and lists of operations, configured in dialogs (table of contents of the user guides). No script language found. |
| **iTrain** | The feature page names no scripting. |
| **LiveRail** | No scripting found on its site; our 02 lines 57–58 say sensor scripts are stored for other programs and not executed. |

The JMRI pattern, a blocking wait inside a straight-line script, is exactly what Monty and Lua can offer without threads.

Sources: <https://www.jmri.org/help/en/html/tools/scripting/index.shtml>,
<https://www.jmri.org/help/en/html/tools/scripting/HowTo.shtml>, <http://berros.eu/en/itrain/features.php>.

## 14. Recommendation

**Python on Monty ≥ 1.8.0 stable.**

- JMRI scripters already know the language. In the survey only JavaScript is better known, and there a forgotten `await`
  is a silent bug [I].
- The wait is an ordinary function call that suspends inside the interpreter. It works with `wasmi`, with a browser's
  engine and without threads.
- Pure Rust, MIT, no advisory, Miri and fuzzing in CI; a generic host interface.
- M8c is still far off; 1.8 is in beta now.

**Strongest counter-argument.** Monty is three months past its 1.0, is driven by one company for running AI-written code,
changes its API between minor releases, and does not test the target we need. Its published module is 28 MB, and nobody
has shown that the bare interpreter is small and fast enough inside another interpreter. If Pydantic loses interest, we
hold a large Python implementation we cannot maintain. Lua is a finished language, and its module is 22 times smaller.

**Why I still recommend it.** The risk sits in the engine, not in the language. ADR and documentation should fix
"a documented subset of Python 3", so that the engine can change behind it: RustPython once a release drops `malachite`,
MicroPython once `wasmi` has exceptions. With Lua the reverse holds: the language is settled, but the only Rust engine
that is complete enough rests on one person.

**Switch to Lua if** the spike shows any of these: the bare Monty module is too large or too slow to start, the clock
cannot be replaced without a lasting fork, or memory per waiting script is too high. Thresholds are for @greluc to set.

## 15. Needs a spike

1. Monty core without type checker for `wasm32-unknown-unknown`: size, start time in `wasmi`, memory per idle script.
2. Replacing its clock and entropy: patch, upstream change, or WASI imports answered by the app.
3. Speed of an interpreter inside an interpreter: a loop with 100 events per second and 20 waiting scripts, for Monty,
   omniLua and, for comparison, Rhai.
4. The module's import list: only our interface may be left.
5. Same script, same seed, same event order on x86-64, arm64 and in a browser: identical command sequence.
6. Fuel per call for typical scripts, and what the user sees when fuel or memory runs out.
7. `wasmi` resumable calls across a real interpreter, as a reserve for Rhai or RustPython.
8. The same measurements for RustPython with `num-bigint`.

## 16. Not verified

- That any of these modules actually runs in `wasmi` 2.0.6. It is inferred from the feature table and the sources.
- Licences of all transitive dependencies of Monty, omniLua and RustPython; only the ones named here were read.
- Whether hash-map order can become visible to scripts in Monty.
- Whether float formatting is identical on all platforms, for every candidate.
- Rocrail's, TrainController's and iTrain's current scripting functions beyond §13.
- The `unsafe` counts are a text search (`unsafe {`, `unsafe fn`, `unsafe impl`), not an audit.
- When `wasmi` will support exception handling: the issue is open without a date.
- Release date of Monty 1.8.0 stable.

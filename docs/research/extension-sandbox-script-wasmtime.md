# Python in wasmtime: which interpreter (O-10, part "script language", follow-up)

> **Doc type:** Historical record — research findings for
> [Sandbox technology and script language for extensions at source (O-10)](https://github.com/Spurwerk-HQ/Spurwerk/issues/226).
> Last reviewed: 2026-12-23. Overview: [extension-sandbox.md](extension-sandbox.md).

Follow-up to `extension-sandbox-script-comparison.md`, after two decisions by @greluc: the script language is a documented subset
of Python 3, and the engine is wasmtime LTS (48.0.x) with the Pulley interpreter. Where the two files differ, this one
applies; `extension-sandbox-script-comparison.md` §1 finding 1 and §2 (wasmi) no longer do.

Read on 2026-12-23, over the network only. Nothing was built, run or installed. **[R]** = read at the source,
**[I]** = my inference, **unverified** = no primary source found. Sources are pinned in §9.

## 1. Result

**Monty stays first, and CPython becomes the second engine** (built with `componentize-py`), in place of RustPython.
The spike should compare these two directly; the gap between them is smaller than it was with wasmi.

1. **CPython is now a real option.** The Bytecode Alliance ships an example of exactly our shape: a component that runs
   user Python through `exec`, with all WASI imports stubbed out, a time limit and a memory limit [R].
2. **Monty's published WebAssembly build cannot be used**, because the type checker is a fixed part of it. Its recipe
   can. We would write a small wrapper component of our own around the `monty` crate [R/I].
3. **MicroPython's technical obstacle is gone, its practical one is not.** wasmtime 48 runs the final exception
   handling on Pulley, but MicroPython has no released WASI port, and it would shrink the subset the most.
4. **No engine pair gives users their own exception classes**, because Monty lacks them even in 1.8.0-beta.4.

**Strongest argument against Monty first:** it exists here mainly for its size, its own suspension and the absence of
C. If a bare Monty component turns out not to be clearly smaller or faster than CPython under Pulley, CPython wins: it
is the complete language, maintained for five years per release, and extension authors never see the difference.

## 2. Which exclusions fall away

| Engine | Reason given in `extension-sandbox-script-comparison.md` | With wasmtime 48 and Pulley |
|---|---|---|
| Monty | Clock and entropy imports had to be patched out or faked | **Falls away.** They are ordinary WASI imports the app answers |
| MicroPython | Needs exception handling | **Falls away technically**, with a build flag. No released WASI port remains the obstacle |
| CPython | Size, WASI, no way to wait | **Falls away**, except size and start-up |
| RustPython | `malachite` is LGPL-3.0-only in 0.6.0 | **Stays.** The licence does not depend on the engine |
| Pyodide | Needs a JavaScript host | **Stays** [I] |

### Exception handling in wasmtime 48

- The **final form (`exnref`)** is on by default, needs the Cargo feature `gc`, and is marked as supported on Pulley
  [R: `config.rs` L1398–1407, L2642–2643; `stability-tiers.md` L320–341].
- The **legacy form is not supported**; the translator rejects it [R: `code_translator.rs` L655].
- LLVM still emits the legacy form by default [R: rustc `wasm32-unknown-unknown.md`, "as of 2025-10-03"]. A C build
  must therefore set `-wasm-use-legacy-eh=false` or convert with `wasm-opt --translate-to-exnref`.

## 3. Comparison

| | **Monty** 1.7.0 / 1.8.0-beta.4 | **CPython** 3.15.2 via componentize-py 0.26.0 | **MicroPython** 1.29.0 | **RustPython** 0.6.0 |
|---|---|---|---|---|
| Size of the wasm | 28.3 MB published, with type checker; bare: **unverified** | About 18.3 MB (user report in issue #247, 0.25.1); older reports of 33–43 MB | 0.45 MB (Emscripten build); WASI: **unverified** | 56.5 MB (WASI program with standard library) |
| Licence | MIT AND Python-2.0.1 | PSF, GPL-compatible; tool Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | MIT | MIT, but **`malachite` LGPL-3.0-only** |
| Upkeep | Pydantic; 449 commits in 90 days; 1.0 on 2026-09-25; API moves fast | CPython: WASI is tier 2; 3.15 security fixes until about October 2031. componentize-py: essentially one maintainer | 439 commits in 90 days; WASI pull request open since February 2024 | Active; fix for the licence unreleased |
| C in the build | None | CPython, zlib, SQLite, expat, libmpdec, HACL* | All of it | None required [I] |
| Prebuilt objects | `psm` `wasm32.o`; Rust's own WASI libc | wasi-libc, libc++, libunwind; by default a prebuilt CPython archive | wasi-libc, libsetjmp | `psm` `wasm32.o` |
| Language | Subset, growing | Complete | Subset, older language level | Nearly complete |
| WASI imports | 0.2: cli, clocks, filesystem, io, random; the host gives empty values | **None** with `--stub-wasi` | Depends on our port | None in the official example without JS |
| How a script waits | **Interpreter returns an event and is called again** | Blocks in an async host function | Blocks in an async host function | Blocks in an async host function |
| Own limits | Time, memory (only with its own allocator, `monty-alloc`), recursion | Recursion only | Fixed heap, VM hook | Recursion only |
| State can be saved | **Yes**, dump and load, trusted bytes only | No | Not found | Not found |
| Seeded `random` equals CPython | Yes, documented | Is CPython | No, different generator | Not checked |

For the engines without own limits, wasmtime supplies fuel, epochs and a memory limit per store [R]. That stops a script
but cannot raise a catchable Python error or name the line [I].

## 4. The engines

### 4.1 Monty

**World.** `crates/monty-wasm-runtime/wit/runtime.wit`: package `pydantic:monty`, no version, world `monty-runtime`,
which only exports `worker`. The host calls `dispatch(request)` and gets events back: `print`, `function-call`,
`os-call`, `name-lookup`, `resolve-futures`, `complete`, `error` and others. **It imports nothing of its own**; a wait
is a returned event, answered later with `resume-call` [R].

**WASI imports** come from the preview1 adapter: `wasi:cli` (environment, exit, stdin, stdout, stderr), `wasi:clocks`,
`wasi:filesystem`, `wasi:io`, `wasi:random` [R: `crates/monty-js/ts/worker/host.ts` L29–51]. Sleep, random start and
clock can be passed to the host or fixed through the OS policy [R].

**Can we use that build?** Not as it is:

- `monty-proto`'s feature `worker` pulls in `monty-type-checking` directly [R: its `Cargo.toml`, `worker.rs` L28–35].
- The crate is `publish = false`, so it is not on crates.io, and git dependencies are forbidden for us [R/I].
- The npm package holds the parts already translated to JavaScript, not a component [I].

**The recipe carries over:** `cargo build --target wasm32-wasip1 --release`, then wrap with the preview1 reactor adapter
[R: `ci.yml` L1327–1361, `build-component.mjs`]. Ours would be a small Rust crate with **our own WIT**, on
`MontyRun::start` and `resume`. Building for `wasm32-wasip2` directly would avoid the separate adapter step [I].

**Limits to know:** stack 1 MiB, and about 950 nested calls can kill the worker [R: `resource_limits.md` L187–197].
A host call cannot suspend inside some callbacks, for example `sorted(key=…)`, `list(map(f, xs))`, `__repr__` or
`__eq__`; Monty raises `NotImplementedError` there [R]. The subset must say so, or a script would work on CPython only.

**Memory limit:** an embedder must install `monty-alloc` as the global allocator and arm it. Without that,
`max_memory` is silently not enforced [R: `resource_limits.md` L36–40]. wasmtime's store limit applies either way.

**1.8.0-beta.4** adds generators, `del`, `property`, method decorators, `super()`, `__len__` and `__bool__` [R].
A stable 1.8 did not exist on 2026-12-23, so 1.8 as the minimum is an expectation, not a fact.

### 4.2 CPython through componentize-py

**What it builds:** a component holding CPython 3.15.2 and its libraries as linked modules, with a memory snapshot taken
after start-up, so imports are already done [R: `build.rs`, README]. Targets are WASI 0.2 and 0.3.

**`--stub-wasi`** replaces all WASI imports with **trapping** stubs [R: `src/command.rs` L200–208]. Two effects:

- Python's `random` returns the same sequence in every run, from a seed baked in at build time [R]. The app must reseed.
- A call to `time.time()`, `os.urandom()` or an unredirected `print()` would then **trap the whole script**, not raise
  an exception [I]. We must replace these with our own modules inside the component.

**The sandbox example** exports `eval` and `exec`, uses `--stub-wasi`, an epoch deadline of 20 s and a store limit of
40 MB [R: `examples/sandbox`]. That 40 MB is the example's setting, not a measured need.

**Weak points [R unless marked]:**

- Imports are resolved at build time only, so every allowed module must be imported when we build.
- The output is not reproducible byte by byte (issue #247, open).
- `sys.exit` traps out of bounds (issue #178, open 2026-12-09).
- Its build script downloads WASI-SDK and a prebuilt CPython from **the maintainer's personal fork**.
  `CPYTHON_BUILD_FROM_SOURCE=1` builds from the python.org source instead.
- Upstream CPython 3.15 supports WASI 0.1 with WASI-SDK 33; componentize-py uses WASI-SDK 34 and WASI 0.2/0.3, so its
  combination is not the one upstream tests [I].

**Start-up.** The only figures found are from Monty's documentation (a competitor): CPython 3.14.7 on wasmtime 48.0.0
with **native** code, 16 ms for a new precompiled sandbox, 340 ms when compiled from scratch [R]. wasmtime gives about
10 times slower for Pulley [R], so start-up on Pulley is **unverified** and a spike item.

Compiling the module to Pulley bytecode takes about as long as to native code [R]. We should ship or cache the compiled
form; it is tied to the wasmtime version [R].

### 4.3 MicroPython

- **No WASI port in 1.29.0.** Pull request #13676 ("Exprimental WASI support for ports/unix") has been open since
  February 2024 and was last updated on 2026-12-07 [R]. It builds **without Emscripten's JavaScript**, with WASI-SDK 25
  and `wasm-opt --translate-to-exnref`, and was tested with toywasm, not wasmtime.
- **Garbage collection is the risk.** The collector scans the C stack, but cannot see values held in wasm locals. The
  pull request uses `--spill-pointers` and only "hopefully" works around it. A mistake here is a rare memory error.
- **`ports/embed`** produces C sources for embedding and would be the base of an own component [I].
- **The language is the larger cost:** no `match`, no dataclasses, no guaranteed dict order, an unstable `list.sort`
  (§6).

### 4.4 RustPython

Unchanged. 0.6.0 needs `malachite` (LGPL-3.0-only); the main branch has a `num-bigint` alternative, unreleased. Its CI
links a `wasm32-wasip2` build and runs tests of the `wasm32-wasip1` build under wasmer [R]. It is the most complete Python
without C here, so it is worth another look when a release drops `malachite`.

## 5. Waiting: what wasmtime 48.0.x documents

A host function defined with `func_wrap_async` looks like a blocking call to the guest, while the host is not blocked
[R: `component/linker.rs` L514–559]. **So any interpreter can wait at a host call without support of its own** [I].

| Topic | Documented behaviour [R] | Consequence for us [I] |
|---|---|---|
| Stack | Each `call_async` runs on its own native stack, `async_stack_size`, 2 MiB by default; `max_wasm_stack` 512 KiB | Pulley also allocates its own stack of `max_wasm_stack` per interpreter. Memory per waiting script is this plus the wasm memory |
| Stack overflow in a host function | Aborts the process | Host functions stay shallow and do no work on the fibre |
| Store | The running future borrows the store; no other fibre may resume in it | **One store per script** |
| Store lifetime | Instances are freed only when the store is dropped | New store for each start of a script |
| Cancelling | Dropping the future resumes the fibre with an error, which unwinds as a trap | Discard the store afterwards. Python `finally` blocks do **not** run |
| Epochs and fuel | Neither helps while the guest is blocked in the host | Every wait needs its own time limit or cancel signal on the host side |
| Slicing long code | Epoch yield (cheap, not deterministic) or fuel yield (deterministic, "significantly more expensive") | Fuel, if replay is to be exact |
| Threads | wasmtime runs no thread pool | Runs on the app's extension thread, never on UI or runtime thread |
| API | Once async is used, all calls must use the `*_async` form | A property of the whole host layer |

Three consequences:

- **"Stop" must not depend on `finally`.** With a dropped future nothing in Python runs. To let a script tidy up, the
  host call returns a "cancelled" error first, and the future is dropped only after a grace period. This works with
  all engines.
- **Monty waits without a parked stack**, because it returns to the host. That also works in a wasm engine without
  async support, such as a browser's. wasmtime itself does not run in a browser (see `extension-sandbox-engine-comparison.md`), and the other
  three engines would need a replacement for the blocking call there.
- **Slicing still needs async or one thread per running script**, with Monty too.

## 6. "A documented subset of Python 3"

### 6.1 Gaps at the pinned versions

"yes" means no gap is documented. CPython has every row except threads, processes and sockets.

| Feature | Monty 1.7.0 | Monty 1.8.0-beta.4 | MicroPython 1.29.0 |
|---|---|---|---|
| Functions, closures, comprehensions, `with`, `try`/`finally` | yes | yes | yes |
| f-strings with `!r`, `!s` and format specs | yes | yes | yes; no `!a`, limits on nesting |
| Walrus `:=` | yes, except new names in lambda defaults | same | yes |
| Generators, `yield` | **no** | yes, no `close()`/`throw()`, pending `finally` never runs | yes |
| `del` | **no** | yes | yes, not for slices with a step |
| `match` | yes | yes | **no** (issue #7847) |
| Simple classes, single inheritance | yes | yes | yes |
| `@property`, `@staticmethod`, `@classmethod` | **no** | yes | yes |
| `super()` | **no** | yes | only with single inheritance |
| Multiple inheritance | not checked | yes | order differs from CPython |
| `__len__`, `__bool__` | **no** | yes | yes |
| `__lt__` and other ordering methods | **no** | **no** (ignored) | yes |
| **Own exception classes** | **no** | **no** | yes |
| `raise … from …` | yes | yes | no chaining |
| `async def`, `await` | yes | yes | yes |
| `async with`, `async for` | **no** | **no** | yes |
| Dict keeps insertion order | no gap documented | no gap documented | **no** |
| `sorted` / `list.sort` stable | no gap documented | no gap documented | **`list.sort` is not** (`py/objlist.c` L324) |
| Positional-only parameters | no gap documented | no gap documented | **no** |
| Type hints | accepted | accepted | parsed and ignored |

| Module | Monty | MicroPython |
|---|---|---|
| `math` | broad | common functions; no `hypot`, `comb` or `prod` documented |
| `random` | same sequence as CPython for a seed | no `shuffle` or `sample` built in; other sequence; `randint` limited to machine words |
| `json` | `loads`, `dumps`; no `cls=`, no `object_hook` | `loads`, `dumps`; does not reject values that JSON lacks |
| `dataclasses` | `eq`, `frozen`, `field()`; no `fields()`, `asdict()` | **no** |
| `asyncio` | `run`, `gather`, `create_task`, `wait`, `sleep` | own, larger set |
| `statistics`, `typing`, `datetime` | yes | not built in |
| `enum`, `contextlib` | **no**, also in the beta | **no** |

### 6.2 What the definition must contain

**Two profiles are possible, and the choice decides whether MicroPython stays an option:**

- **Profile A, all three engines:** without `match`, dataclasses, `typing`, `statistics`, `datetime`, and without
  relying on dict order or stable sorting.
- **Profile B, Monty and CPython (recommended):** adds all of these. Scripts for beginners read better with dict order
  and `match`, and MicroPython is third choice anyway.

**In both profiles** (needs Monty 1.8 for the items marked *):

- `def`, `lambda`, closures, default and keyword arguments, `*args`, `**kwargs`
- `if`, `for`, `while`, `break`, `continue`, `with`, `assert`, `global`, `nonlocal`, `del`*
- `try`/`except`/`else`/`finally` and `raise` with a listed set of built-in exceptions
- comprehensions, unpacking, slices with step 1, generators*
- `int`, `float`, `bool`, `str`, `list`, `tuple`, `dict`, `set`, f-strings with `!r`, `!s` and format specs
- classes with single inheritance, `__init__`, `__repr__`, `__str__`, `__eq__`, `super()`*, `__len__`*, `@property`*
- `math` and `json` with a listed set of functions
- **our own module** for blocks, trains, waiting, time and random numbers

**Expressly excluded, with a clear message:**

- own exception classes, ordering methods, metaclasses, `except*`, `async with`, `async for`
- `enum`, `contextlib`, threads, files, network, `exec`, `eval`, `__import__`
- `time`, `random` and `datetime.now()` from the standard library, as they break replay (use our module)
- host calls inside `sorted(key=…)`, `map`, `filter` and special methods

**Three rules make it hold:**

1. **A checker of ours rejects anything outside the subset before a script runs**, with the line. Otherwise scripts
   would silently rely on whichever engine is shipped. It needs a Python parser in Rust; which one is open.
2. **A conformance suite** in our repository runs on Monty and CPython in CI.
3. **Error texts, `repr` of objects and tracebacks are not part of the promise.**

**For JMRI users:** the syntax is familiar, but no engine runs a JMRI Jython script unchanged, since those call JMRI's
Java classes. "Python subset" must not suggest otherwise.

## 7. What a row in the native-code register would name

By @greluc's ruling of 2026-12-23, wasm built from C and prebuilt objects that we ship need a row in 04 §11.

| Engine | C or assembler compiled | Prebuilt objects | Notes |
|---|---|---|---|
| **Monty** | None | `psm`: `src/arch/wasm32.o`, through `ruff_python_parser` → `stacker`; the preview1 adapter, if used; the WASI libc in Rust's target | **The smallest row.** Rust's own libc is part of the toolchain: does the ruling cover it? |
| **CPython** | CPython 3.15.x, zlib 1.3.1, SQLite 3.51.2, expat, libmpdec, HACL* | wasi-libc and its emulation libraries, libc++, libc++abi, libunwind; the prebuilt CPython archive, unless built from source | Name WASI-SDK 34 and componentize-py as build tools. Without SQLite: **unverified** |
| **MicroPython** | `py/`, `extmod/`, our port | wasi-libc, libsetjmp | Name WASI-SDK and binaryen |
| **RustPython** | None required [I] | `psm`: `wasm32.o` | Licence comes first |

**The engine itself adds one more:** wasmtime's `async` feature compiles `src/windows.c` with `cc` on Windows
[R: `wasmtime-internal-fiber` `build.rs` L21–34]. Its row belongs to the engine decision (`extension-sandbox-engine-wasmtime-lts.md`).

## 8. Spikes

**All thresholds are proposals for @greluc, not facts or measured values.** Spikes 1 to 3 decide between the engines.

| # | Question | Proposed pass criterion |
|---|---|---|
| 1 | How large and fast is a bare Monty component compared with CPython, both on Pulley, precompiled? | Both measured on the same PC: size, start, memory per waiting script. **Monty stays first only if it needs at most half of CPython's start time and memory** |
| 2 | Do both run the example "wait until block 5 is free, then drive"? | Same command sequence from both; no import besides our interface and answered or stubbed WASI |
| 3 | Is the subset real? | The conformance suite passes on both, and the checker rejects every excluded feature with its line |
| 4 | Do many waiting scripts disturb operation? | 20 waiting scripts and 100 events per second; no measurable delay of the runtime or the emergency stop |
| 5 | Can everything be stopped? | `while True`, deep recursion, a huge list and a wait without end each end within 1 s; other scripts keep running; the message names script and, where possible, line |
| 6 | Is a run repeatable? | Same script, seed and event order give identical commands on x86-64 and arm64 |
| 7 | Does stopping during a wait work? | "Cancelled" reaches the script, `finally` runs within the grace period, then the store is dropped without a leak over 1,000 rounds |
| 8 | Can we build it ourselves? | Two builds give the same bytes, or the difference is explained; CPython built from the python.org source |
| 9 | Monty only: does a saved state survive? | Dump during a wait, load in a new store, same continuation |

MicroPython needs a spike only if profile A is chosen: build with `exnref`, then a long garbage-collection stress test.

**Start with spike 1.** It needs the least code and can end the comparison early.

## 9. Not verified

- Size, start-up and memory of a bare Monty component, and of CPython on Pulley. Nothing was run.
- Whether Monty without the type checker builds for `wasm32-wasip2`. Upstream builds `wasm32-wasip1`.
- Whether CPython can be built through componentize-py without SQLite and similar parts.
- The size of a MicroPython WASI build, and whether pull request #13676 works in wasmtime.
- The 18.3 MB for CPython is one user's figure for 0.25.1, not a project statement.
- "No gap documented" in §6 rests on the projects' own lists; the conformance suite must confirm it.
- wasmtime documents no way to save a running instance; I found none, which does not prove there is none.

## 10. Sources

| Source | Pinned at | Used for |
|---|---|---|
| [wasmtime](https://github.com/bytecodealliance/wasmtime/tree/v48.0.12) | v48.0.12, 2026-12-17 | `crates/wasmtime/src/config.rs`, `src/lib.rs` L165–277, `src/runtime/store.rs` L136–146, `src/runtime/fiber.rs`, `src/runtime/component/linker.rs`, `docs/stability-tiers.md`, `docs/examples-pulley.md` |
| [Monty](https://github.com/pydantic/monty/tree/v1.7.0) | v1.7.0, 2026-11-24 | `crates/monty-wasm-runtime`, `crates/monty-proto`, `docs/limitations/`, `docs/alternatives.md` |
| [Monty beta](https://github.com/pydantic/monty/tree/v1.8.0-beta.4/docs/limitations) | v1.8.0-beta.4, 2026-12-18 | `docs/limitations/` |
| [componentize-py](https://github.com/bytecodealliance/componentize-py/tree/v0.26.0) | v0.26.0, 2026-12-09 | `build.rs`, `src/command.rs`, `runtime/src/lib.rs` L1251–1271, `examples/sandbox`; issues [#247](https://github.com/bytecodealliance/componentize-py/issues/247), [#178](https://github.com/bytecodealliance/componentize-py/issues/178), [#98](https://github.com/bytecodealliance/componentize-py/issues/98) |
| [PEP 11](https://peps.python.org/pep-0011/), [PEP 816](https://peps.python.org/pep-0816/), [PEP 790](https://peps.python.org/pep-0790/) | read 2026-12-23 | WASI tier, WASI-SDK versions, release dates |
| [MicroPython](https://github.com/micropython/micropython/tree/v1.29.0) | v1.29.0, 2026-08-24 | `docs/differences/`, `docs/library/`, `tests/cpydiff/`, `py/objlist.c`; [#13676](https://github.com/micropython/micropython/pull/13676), [#7847](https://github.com/micropython/micropython/issues/7847) |
| [RustPython](https://github.com/RustPython/RustPython/tree/2026-12-21-main-113) | 0.6.0 on crates.io; tag 2026-12-21-main-113 | `README.md`, `.github/workflows/ci.yaml`, `example_projects/wasm32_without_js` |
| [psm](https://github.com/rust-lang/stacker/blob/master/psm/build.rs) | master, read 2026-12-23 | Prebuilt `wasm32.o` |
| [rustc platform support](https://github.com/rust-lang/rust/tree/master/src/doc/rustc/src/platform-support) | master, read 2026-12-23 | Legacy exceptions in LLVM; WASI libc shipped with the target |

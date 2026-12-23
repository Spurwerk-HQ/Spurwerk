# wasmtime LTS with Pulley: consequences at the tag (O-10, #226)

> **Doc type:** Historical record — research findings for
> [Sandbox technology and script language for extensions at source (O-10)](https://github.com/Spurwerk-HQ/Spurwerk/issues/226).
> Last reviewed: 2026-12-23. Overview: [extension-sandbox.md](extension-sandbox.md).

Read on 2026-12-23, over the network only. Code and documents at tag **`v48.0.12`** unless another ref is named; "52" means
`v52.0.1`. Nothing was downloaded, built or run, so **no figure here was measured by us**.

Marks: **[read]** = stands in the cited source. **[inferred]** = my conclusion from what I read. **[unverified]** = no
primary source confirms it. Statements with a link and no mark are read.

## Result in short

- **The choice is workable.** The Component Model does not need `async`, no executable memory is made, no signal handlers
  are installed with Pulley, and without `async` no C is compiled on Windows (one small C file on Linux and macOS).
- **Pulley is no protection against compiler bugs.** Cranelift emits the bounds checks and Pulley executes them
  unchecked. The project's own advisory for CVE-2026-147383 (critical, fixed in 48.0.11) names Pulley as affected.
- **Pulley is Tier 2; the vulnerability policy covers Tier 1 only.** In practice Pulley bugs did get advisories and LTS
  backports in 2026. That is practice, not a promise.
- **Expect frequent security releases.** 48.0.0 is four months old and has had 12 patch releases; at least five carry
  fixes that matter to our build. Under 08 §6 each is a security release of ours.
- **Compile time is outside every limit.** No fuel, no cancel, and by policy no vulnerability.
- **Compiled code cannot be cached** while `unsafe_code = forbid` holds: loading it back is an `unsafe fn`.
- **Browser row of 08 §6: not met.** No tested browser build exists; a second engine or a different scope is needed.
- **Windows arm64 is Tier 3**: upstream only runs `cargo check` for it.
- I would not advise against the choice. I would attach the conditions in section 9 to the ADR.

## 1. LTS and security fixes

| Point | Finding | Mark |
|---|---|---|
| Newest LTS line | 48; newest patch [48.0.12, 2026-12-17](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/RELEASES.md#L1-L3), `rust-version` 1.95.0 | [read] |
| First release of the line | 48.0.0 on [2026-08-20](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/RELEASES.md) | [read] |
| Rule | Every release divisible by 12 is LTS and supported for 24 months; others for 2 months; two LTS lines at a time ([stability-release.md](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-release.md)) | [read] |
| Support end of 48 | about 2028-08-20 | [inferred] |
| Next LTS | 60, about 2027-08-20 | [inferred] |

The table with exact dates in `stability-release.md` is filled by JavaScript and is empty in the source, so the last two
rows are computed. The older LTS is 36 (36.0.25, same day). Moving 48 → 60 is a major upgrade with one year of overlap.

**What is promised**

- Security fixes are "guaranteed to be backported to all supported releases"
  ([stability-release.md](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-release.md)). Patch
  releases are for security and for critical correctness of behaviour that is on by default. Pulley on x86-64 and arm64 is
  not the default.
- A bug counts as a vulnerability only if it affects a
  [Tier 1 platform or feature](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/security-what-is-considered-a-security-vulnerability.md).
- [Pulley is Tier 2](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-tiers.md#L93); what is missing is
  more fuzzing and time. CVEs and security releases are listed as a
  [Tier 1 duty](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-tiers.md#L503-L505). At 52 Pulley is
  still [Tier 2](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/stability-tiers.md#L96).
- **So the promise does not cover a bug that exists only in Pulley** [inferred]. The documentation of `shared_memory`
  applies the same reading to another Tier 2 feature
  ([config.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L3315-L3322)).

**What happens in practice**

- [GHSA-grwg-pjfq-cww7](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-grwg-pjfq-cww7) and
  [GHSA-m63x-6p34-q65x](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-m63x-6p34-q65x) name Pulley as
  affected; both were fixed in the 48 line.
- The 48.0.11 security commit also patched the Pulley backend itself
  ([compare](https://github.com/bytecodealliance/wasmtime/compare/v48.0.10...v48.0.11),
  `isa/pulley_shared/inst/mod.rs`).
- Two advisories cover trimmed builds, which are not the default either (section 7).
- Pulley is one of the engines of the
  [differential fuzzer](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/fuzz/fuzz_targets/differential.rs#L41), and the
  configuration generator picks it in about
  [1 of 20 cases](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/fuzzing/src/generators/config.rs#L1009-L1017).

**Can a miscompilation still escape? Yes.**

- A checked access exists as one instruction (`AddrG32`) that compares the address with a bound. The bound and the base
  come from registers that the compiled code filled
  ([interp.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/pulley/src/interp.rs#L1244-L1264)).
- Another addressing mode checks only for null
  ([interp.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/pulley/src/interp.rs#L1228-L1242)).
- A wrong value in such a register is therefore a read or write of host memory [inferred], which is how the grwg advisory
  describes it.
- What Pulley does remove: the bugs of the x64 and aarch64 backends. Three critical or medium advisories of 2026 concern
  only those ([mghf](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-mghf-wjfp-p5xm),
  [jhxm](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-jhxm-h53p-jm7w),
  [qqfj](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-qqfj-4vcm-26hv)) [inferred from their titles
  and summaries]. An escape also has to work without generated machine code.
- A fix reaches us as a new `cranelift-codegen` with a new wasmtime patch release. We must rebuild and release; bytecode
  compiled before the fix must not be reused.

## 2. Cargo features

Source: [crates/wasmtime/Cargo.toml](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/Cargo.toml).

```toml
wasmtime = { version = "=48.0.12", default-features = false, features = [
    "std", "runtime", "cranelift", "pulley", "component-model",
] }
```

- **`async` is not needed for `component-model`.** Only `component-model-async` needs it. Synchronous
  [`Func::call`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/component/func.rs#L236)
  exists without it.
- `async` is needed only if one thread shall run several guests in turns. Section 4 compares both ways.
- `gc` plus one collector is needed only if guests use WebAssembly exceptions (section 5).
- Upstream CI checks many single features and a few pairs, for example `runtime,component-model`, but **not our exact set**
  ([main.yml](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/.github/workflows/main.yml#L345-L385)).

**Default features we drop**

| Feature | What it does | Threads, files or C |
|---|---|---|
| `parallel-compilation` | Compiles functions in parallel | **Starts threads** (rayon) |
| `cache` | Stores compiled code on disk | **Writes files** |
| `profiling` | Hooks for profilers | Starts a sampling thread for Pulley when used; ittapi brings C on x86-64 |
| `debug-builtins` | Helpers for native debuggers | **Compiles C**: `gdbjit.c`, more of `helpers.c` |
| `async` | Fibers, `call_async`, yielding | **Compiles C on Windows**: `windows.c` |
| `component-model-async` | Streams, futures, concurrent calls | Needs `async`; source of most 2026 panics and one critical |
| `gc`, `gc-drc`, `gc-null`, `gc-copying` | GC types, exceptions, collectors | – |
| `threads` | Shared memory and atomics; not supported on Pulley | – |
| `stack-switching` | An unfinished proposal; not supported on Pulley | – |
| `pooling-allocator` | Preallocated instance slots | – |
| `debug`, `coredump`, `addr2line`, `demangle`, `backtrace` | Guest debugging, core dumps, source lines and names in traces | – |
| `wat`, `wit-parser`, `compile-time-builtins`, `anyhow` | Text format, looking up exports by WIT name, built-in modules at compile time, error conversion | – |

**C code and build scripts**

| Target | Without `async` | With `async` |
|---|---|---|
| Windows x86-64 and arm64 | **none** | `crates/fiber/src/windows.c` |
| Linux x86-64 and arm64 | `crates/wasmtime/src/runtime/vm/helpers.c` | the same file, plus inline assembly in Rust |
| macOS arm64 | `helpers.c` | the same file, plus inline assembly in Rust |

- A comment in `Cargo.toml` still calls `component-model` unfinished and for internal tests, while the tier list has it in
  Tier 1. I follow the tier list.
- `component-model` adds no C. `helpers.c` without `debug-builtins` is one function that detects libunwind; on Windows
  [build.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/build.rs#L113-L137) returns before
  compiling it. The fiber
  [build.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/fiber/build.rs) compiles only for Windows.
- `cc` is a build dependency with `runtime` in every case, so it is in `Cargo.lock` on Windows too.
- **No `build.rs` of wasmtime or Cranelift downloads anything**: I searched all ten at the tag.
  [cranelift/codegen/build.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/cranelift/codegen/build.rs) may call
  `git` for a version string. Build scripts of third-party crates were not read.
- With our set, wasmtime starts no thread, writes no file and opens no connection [inferred from a search of the sources].

**At 52:** the same feature names; `pulley` now switches on `wasmtime-cranelift/pulley`; `task-group-hook` is new; `async`
on Linux gains interruption through the MMU; `memory.grow` costs fuel per page.

## 3. Pulley on every host

- [`Config::target("pulley64")`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L404)
  forces it. Pointer width and byte order must match the host
  ([engine.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/engine.rs#L355-L361)); all five
  targets are 64-bit little-endian. [`Engine::is_pulley`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/engine.rs#L666)
  lets a test assert it. Without the call the host's native code generator is used.

| Our target | Tier at 48 | Upstream CI |
|---|---|---|
| Windows x86-64 (MSVC) | 1 | Tests |
| Linux x86-64 (GNU) | 1 | Tests, and the only fuzzed x86-64 target |
| Linux arm64 (GNU) | 2 (no continuous fuzzing) | Tests |
| macOS arm64 | 2 (no continuous fuzzing) | Tests |
| **Windows arm64 (MSVC)** | **3** (no CI tests, no full-time maintainer) | [`cargo check` only](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/.github/workflows/main.yml#L608-L610) |

Tiers: [stability-tiers.md](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-tiers.md#L26-L118); the same
at 52. Pulley is portable Rust, so the Tier 3 gap matters less than for native code [inferred], but our CI must run the suite there.

- **No executable memory.** Pulley code is flagged as not executed, and the loader then skips the step that makes memory
  executable ([code_memory.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/code_memory.rs#L202-L208),
  [L449](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/code_memory.rs#L448-L459)).
- **No signal handlers.** For a Pulley target `signals_based_traps` and the guard size are switched off automatically
  ([tunables.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/environ/src/tunables.rs#L237-L243)), and
  handlers are installed only if that setting is on
  ([engine.rs](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/engine.rs#L111-L118)). So no
  vectored handler on Windows and no Mach-port thread on macOS. Set it to `false` explicitly anyway.
- **Virtual memory.** The default stays at
  [4 GiB reserved per linear memory](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/environ/src/tunables.rs#L314-L343)
  plus 2 GiB after a move. This is address space, not RAM.
- **Do not shrink the reservation to save address space.** Two advisories of April 2026 in the string conversion between
  components ([394w](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-394w-hwhg-8vgm),
  [hx6p](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-hx6p-xpx3-jvvv)) ended the process with the
  default layout, but could reach host data with a small reservation or without guard pages. **Pulley drops the guard pages
  by default.**
- Suggested: keep the 4 GiB reservation and set `memory_guard_size` to 32 MiB explicitly, as defence in depth [inferred;
  that a guard can be set with Pulley follows from the code order, but needs a test].

## 4. Limits

| Limit | Setting | Note |
|---|---|---|
| Operations | [`consume_fuel`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L643), [`Store::set_fuel`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/store.rs#L1039) | Deterministic. Bulk operations [cost 1 per byte or element](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/environ/src/tunables.rs#L597-L618), `memory.grow` nothing per page. At zero the call traps |
| Wall-clock time | `epoch_interruption` with [`epoch_deadline_trap` or `_callback`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/store.rs#L1138-L1175) | Not deterministic; use it as the watchdog of 08 §9.1 beside fuel. Our own thread must advance the epoch |
| Memory and tables | [`ResourceLimiter`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/limits.rs) or `StoreLimits` | Defaults of 10,000 instances, tables and memories are far too high. Does not count all host memory |
| Guest stack | [`max_wasm_stack`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L853), 512 KiB | With Pulley this is [a separate stack of the interpreter](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/vm/interpreter.rs#L61-L65), allocated per store |
| Fiber stack | `async_stack_size`, 2 MiB | Must be at least `max_wasm_stack`; the engine [refuses otherwise](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L2628-L2630), even without `async` |
| Data per host call | [`Store::set_hostcall_fuel`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/component/store.rs#L550-L575) | **128 MiB by default, per call, guest to host only.** Lower it. What we keep between calls is ours to count |
| Component handles | [`Store::set_max_component_handles`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/component/store.rs#L602) | 100,000 per store by default; lower it |
| File size | none in wasmtime | Only the parser's limits: [1 GiB per module, 7,654,321 bytes per function](https://github.com/bytecodealliance/wasm-tools/blob/v1.254.0/crates/wasmparser/src/limits.rs) (read at 1.254.0; 48.0.12 asks for 0.254.1). **We need our own cap before parsing** |

**Compile time**

- `Component::new` runs outside fuel and epochs. I found no way to cancel it or limit its time.
- Denial of service while compiling is [expressly no vulnerability](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/security-what-is-considered-a-security-vulnerability.md).
- What helps: a byte cap, a cap on function count and function size by our own pre-check, one compile thread, compiling at
  install time to find bad packages. [`RegallocAlgorithm::SinglePass`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L1573)
  and `OptLevel::None` make compiling cheaper; by how much is unknown.
- **No reuse between app starts.** [`Component::deserialize`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/component/component.rs#L229)
  is `unsafe`, and our lints forbid `unsafe`. The `cache` feature hides it but writes files where its own configuration
  says. So each start compiles every active extension again, and the script interpreter too.

**Waiting and slicing: two ways**

| | A: no `async`, one thread per extension | B: `async`, many guests per thread |
|---|---|---|
| Fits 08 §9.3 | Yes, it already gives each extension its own operation worker | Yes |
| "Wait until block 5 is free" | The host function blocks its worker until the event, a stop or a deadline | The host function is a future |
| Slicing by fuel | Not possible; at zero the call traps | [`fuel_async_yield_interval`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/runtime/store.rs#L1076) |
| C on Windows | none | `windows.c` |
| Extra attack surface | none | Fiber stacks; for example [gcf4](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-gcf4-4grr-pjg8) (only if `max_wasm_stack` is more than about half the fiber stack) |
| Limit | One blocked thread per waiting script | Cancelling drops the future |

Way A meets the requirements as written [inferred]. B becomes worthwhile if many scripts wait at once.

**Pooling allocator:** not needed; it exists for servers with many short-lived instances [inferred]. It had its own data
leak in 2026 ([6wgr](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-6wgr-89rj-399p)).

## 5. Determinism and proposals

| Topic | At 48 by default | Set |
|---|---|---|
| NaN bits | not canonical | [`cranelift_nan_canonicalization(true)`](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L1585-L1603) |
| SIMD | on | `wasm_simd(false)` and `wasm_relaxed_simd(false)`; the interpreter part can also be compiled out |
| Relaxed SIMD, if ever on | host-dependent | `relaxed_simd_deterministic(true)` |
| Threads, shared memory | off without the feature; Pulley [never supports them](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L2440-L2447) | leave the feature out |
| **GC proposal** | **on, even without the `gc` feature** | **`wasm_gc(false)`** |
| Exceptions | on only with the `gc` feature | see below |
| 64-bit memories | on | `wasm_memory64(false)` |
| Tail calls, several memories, function references | on | off unless a guest language needs them |
| Memory initialised from images | on; Linux may use `memfd_create` | `memory_init_cow(false)`: same path on every platform, not needed for determinism |
| `memory.grow` and `table.grow` | may fail when the host is short of memory ([guide](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/examples-deterministic-wasm-execution.md#L47-L74)) | fixed low limits; treat a failure of the host as a failed call, not as a result |

- **The GC line is a real trap:** [rc4p](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-rc4p-x33f-vpr2)
  let a guest end the process in builds without the `gc` feature, because the proposal stayed on. Fixed in 48.0.9;
  `wasm_gc(false)` was the workaround and stays sensible.
- **Fuel is deterministic within one engine version only** [inferred]: costs changed at 52. Whether a script stops at a
  limit may differ after an engine update.

**Exceptions, for C guests that use `setjmp`**

- Supported at 48, [Tier 1 as a proposal](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-tiers.md#L45), and
  [supported by Cranelift for Pulley](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-tiers.md#L340).
- On by default **only if the `gc` Cargo feature is built in**; without it the engine
  [refuses](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/crates/wasmtime/src/config.rs#L2642-L2644).
- `gc` needs a collector and may reserve another 4 GiB heap per store. It brings its own advisories: at least eight in
  the 48 line.
- The older exception encoding has a separate switch that upstream advises against. A C toolchain must emit the final
  encoding; which one WASI SDK emits is **[unverified]**.
- **Consequence:** pick guests that need no `setjmp`. A Python interpreter in Rust built to abort on panic needs none
  [inferred; not checked for Monty].

## 6. Browser version (R-NF-11, priority C, after 1.0)

- `wasm32-wasip1` is [Tier 3, "Supported but not tested"](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-tiers.md#L118).
  CI [builds the CLI for it with `compile` only](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/.github/workflows/main.yml#L637-L639):
  it can compile there, it does not run guests. I found no CI job for the runtime on `wasm32-unknown-unknown`.
- Upstream says Pulley [should work on any Rust target](https://github.com/bytecodealliance/wasmtime/blob/v48.0.12/docs/stability-platform-support.md),
  and `no_std` builds exist, but Cranelift is not among the `no_std` features. A browser would then need `pulley32`
  bytecode compiled elsewhere [inferred].
- **What remains of 08 §6 "Browser":** the same extension files and the same interface description can remain. "The same
  limits and determinism" cannot be promised today.

| Option | Limits and determinism | Cost |
|---|---|---|
| a. wasmtime and Pulley compiled to WebAssembly | The same in principle | Unsupported upstream, size and speed unknown; ours to maintain |
| b. The browser's engine in a Worker | A Worker can be ended, but there is no fuel; NaN bits and stack depth vary | Components must be converted to core modules plus JavaScript; instrumentation for fuel is ours |
| c. A second interpreter in Rust behind our engine interface | Fuel, but with other costs | wasmi has no Component Model; two engines to test and patch |
| d. Extensions run on the server variant or a desktop host, the browser is a client | The same | No extensions in a browser-only version |
| e. No extensions in the first browser version | – | Changes 08 §6 |

Each option needs an amendment of the browser row in 08 §6 or a dated note that it stays open. The owner decides.

## 7. Dependencies, licences, advisories

**Crates** (from the manifests on crates.io, not from a resolved lock file)

- *wasmtime, all `=48.0.12`:* `wasmtime`, `wasmtime-environ`, `wasmtime-internal-core`, `-cranelift`, `-unwinder`,
  `-jit-icache-coherence`, `-versioned-export-macros`, `-component-macro`, `-component-util`, `-wit-bindgen`,
  `pulley-interpreter`, `pulley-macros`; with `async` also `-fiber`.
- *Cranelift 0.135.12:* `codegen`, `codegen-meta`, `codegen-shared`, `isle`, `frontend`, `entity`, `bforest`, `bitset`,
  `native`, `control`, `srcgen`, `assembler-x64` and its `meta`.
- *Others:* `regalloc2`, `target-lexicon`, `wasmparser`, `wasm-encoder`, `wasmprinter`, `wit-parser`, `object`, `gimli`,
  `postcard`, `serde`, `serde_derive`, `bumpalo`, `hashbrown`, `indexmap`, `smallvec`, `log`, `bitflags`, `anyhow`, `sha2`,
  `libm`, `rustc-hash`, `thiserror`, `itertools`, `semver`, `encoding_rs`, `async-trait`, `once_cell`, `libc`, `rustix`,
  `windows-sys`, `mach2`, `memfd`, `cc`, `syn`, `quote`, `proc-macro2`.
- About 25 crates of the project itself and 35 to 50 others; the exact number needs a lock file **[unverified]**.
- `cranelift-codegen` contains `unsafe` and a large amount of generated Rust; our `unsafe_code = forbid` covers only our crates.

**Rows for 04 §11**

| Crate | Native code | When |
|---|---|---|
| `wasmtime` 48.0.x | `helpers.c`, compiled by `cc` on Linux and macOS | always |
| `wasmtime-internal-fiber` 48.0.x | `windows.c` on Windows; stack-switching inline assembly elsewhere | only with `async` |
| `wasmtime-internal-jit-debug` | `gdbjit.c` | avoided without `debug-builtins` |

System bindings (`rustix`, `windows-sys`, `mach2`) and whether `sha2` brings assembly belong to the same check when pinned.

**Licences**

- wasmtime, Cranelift, Pulley, `regalloc2` and `target-lexicon`: `Apache-2.0 WITH LLVM-exception`.
- The FSF lists [Apache-2.0](https://www.gnu.org/licenses/license-list.html#apache2) as compatible with GPLv3, not GPLv2. The LLVM
  exception only adds permissions, so it fits `GPL-3.0-or-later` [inferred; the part of the FSF page I read does not mention it].
- The others I looked up are MIT or Apache-2.0 alternatives; `encoding_rs` adds BSD-3-Clause. `cargo-deny` must allow the
  LLVM-exception expression.

**RustSec**

- [94 files for `wasmtime`, 71 of them from 2026](https://github.com/rustsec/advisory-db/tree/main/crates/wasmtime). Cranelift
  bugs are filed there too: grwg, wpp4 and rc4p are all present. There are no folders for `pulley-interpreter` or
  `regalloc2`. So `cargo-deny` works for this engine, unlike for wasmi.

**Advisories of 2026 against a Pulley + component build**

GitHub lists 94 for 2026. I left out WASI, Winch, component async, GC-only, pooling and native-backend bugs, and read the
summaries of the rest; the sorting is mine [inferred].

| Group | Count | Which |
|---|---|---|
| A guest could trigger it, in the 48 line | **10** | grwg, wpp4 (critical); pv4f (high); m63x, q554, 6fr9, wjc8, 6gh3 (medium); rc4p, fc7q (low; fc7q needs a list of an empty type in our interface) |
| A guest could trigger it, fixed before 48 | **5** | [897f](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-897f-g5gm-fmxm) (critical); 394w, jxhv, hx6p, p8xm (medium) |
| Only through the dynamic `Val` API | 2 | jqpg, m758: use typed bindings (`bindgen!`) |
| Only if our host code does something unusual | 12 | m52w, 68w3, ww46, 3w86, 6f38, 2674, vcg5, hgjw, hj27, 2hw9, hfr4; gcf4 with `async` |
| Relevance to an interpreter unclear | 1 | [2w65](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-2w65-gj86-pqc2) (high, Spectre) |

- **Worst:** [grwg](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-grwg-pjfq-cww7), CVE-2026-147383: a very
  large function confuses stack slots, possible sandbox escape, Pulley named.
- [wpp4](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-wpp4-fx5c-2pjv), CVE-2026-147386, does not name
  Pulley, but its release patched the same kind of overflow in the Pulley backend. In Pulley only the added offset could
  wrap, near 2 GiB of code [inferred from the diff].
- Both need very large functions or modules. A strict size cap makes them much harder, but the wpp4 advisory warns that
  size limits are not reliable.
- Two bugs broke the fuel limit itself: [pv4f](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-pv4f-cfmc-gph7)
  and [m63x](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-m63x-6p34-q65x). **The epoch watchdog must exist
  beside fuel.**
- Host time spent on a guest's data is not stopped by fuel or epochs
  ([fc7q](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-fc7q-w4mv-833p)).

## 8. What a spike must show

1. The feature set of section 2 builds with `--locked` on all five targets; no C compiler is used on Windows; `Cargo.lock`
   gives the true crate count; size and clean build time of the binary.
2. `Engine::is_pulley()` is true everywhere, with no executable pages and no handler installed; the suite also runs on
   Windows arm64.
3. A component with typed bindings: call, record, list, resource, error. Cost of one call and of one tight loop
   (upstream's guide says roughly ten times slower than native).
4. Every limit ends in an error and never in an abort: fuel, epoch, memory, table, stack, handles, hostcall fuel. Also in
   an unoptimised build.
5. Compile time for a small extension and for the Python interpreter, on the slowest supported machine and with the
   single-pass allocator. This decides whether start-up without a cache is acceptable.
6. Worst-case compile: the largest file we accept, built to be hostile. Time, memory, and what we do when it hangs.
7. Way A: a script that waits for a block, is stopped by the user, by an emergency stop and by a deadline; the thread
   comes back each time.
8. Bit-identical results for a floating-point corpus on all targets; the same fuel use on all targets.
9. A guard of 32 MiB with Pulley is accepted and present.
10. The Python subset runs without `setjmp` and without WebAssembly exceptions; otherwise the cost of adding `gc`.

## 9. Conditions I would write into the ADR

- Pin 48.0.x; watch RustSec and the GitHub advisories; a security patch release of wasmtime triggers ours. Plan the move
  to 60 between August 2027 and August 2028.
- State openly that Pulley is Tier 2 and that the sandbox relies on Cranelift being correct. The other walls stay needed:
  capabilities, install only by the user, safe mode, and an emergency stop that shares nothing with the sandbox.
- **An abort or a memory error in the engine takes the whole app with it**, operation runtime included. Running the
  extension host as a separate process would contain that and would also allow killing a hung compile. 08 does not ask for
  it; it is the one structural alternative worth a decision.
- Own size caps before parsing; hostcall fuel, handles, instances, tables and memories set low; fuel **and** epoch.
- `wasm_gc(false)`, `wasm_memory64(false)`, SIMD off, NaN canonical; everything the guests do not need is off.
- Typed bindings only; no call hooks, no core dumps, no instantiating of modules taken from a backtrace, one engine.
- Keep wasmtime behind a narrow interface of our own, so that a browser engine or another interpreter can replace it.

## 10. Not verified

- Exact support-end and next-LTS dates (computed from the rule).
- Whether every advisory I sorted out is truly irrelevant: for the GC, WASI, Winch and async groups I went by titles.
- The number of crates, the size of the binary, compile times and speed.
- Build scripts and native parts of third-party crates.
- Whether 2w65 can be exploited through an interpreter.
- Which exception encoding WASI SDK emits, and whether Monty avoids exceptions.
- Tools that convert components for the browser (such as jco).
- Tests that upstream runs with Pulley per platform: the test files exist, I did not trace each job.

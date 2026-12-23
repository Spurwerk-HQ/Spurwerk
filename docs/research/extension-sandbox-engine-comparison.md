# WebAssembly engine for the extension sandbox (O-10, #226)

> **Doc type:** Historical record — research findings for
> [Sandbox technology and script language for extensions at source (O-10)](https://github.com/Spurwerk-HQ/Spurwerk/issues/226).
> Last reviewed: 2026-12-23. Overview: [extension-sandbox.md](extension-sandbox.md).

Read on 2026-12-23. All sources were read over the network at the release tags `v2.0.6` (wasmi) and `v52.0.1`
(wasmtime) unless another ref is named. Nothing was downloaded, built or run, so **no figure here was measured by us**.

Marks: **[read]** = stands in the cited source. **[inferred]** = my conclusion from what I read. **[unverified]** = no
primary source confirms it. Statements with a link and no mark are read.

## Result in short

- **Recommendation: keep wasmi 2.0.6**, but change the decided feature set: **add `auto-dispatch`** (without it, builds
  that are not optimised risk a native stack overflow, which ends the process) and **decide on `extra-checks`** (more
  safety for about 20 % speed).
- wasmi alone meets every row of 08 §6 without native code and can be the same engine on the desktop and in the browser.
- The price is assurance: the 2.x executor is new, unaudited, and its first three releases were yanked after
  memory-safety and miscompilation fixes. Effectively one person maintains it.
- wasmtime with Pulley is the serious alternative. It compiles no C on Windows, 68 lines of C on Linux and macOS, and
  needs no executable memory. It fails on the browser row and brings Cranelift into the app.
- `tinywasm` 0.11.0 deserves more than a line: no `unsafe`, fuel and time budgets, resumable. It has no fuzzing and no
  audit that I could find. It is the natural fallback behind a narrow engine interface.

## 1. Currency

Versions, dates, `rust-version` and yanks: crates.io API
([wasmi](https://crates.io/api/v1/crates/wasmi), [wasmtime](https://crates.io/api/v1/crates/wasmtime),
[tinywasm](https://crates.io/api/v1/crates/tinywasm),
[dlr-wasm-interpreter](https://crates.io/api/v1/crates/dlr-wasm-interpreter),
[makepad-stitch](https://crates.io/api/v1/crates/makepad-stitch)).

| Engine | Newest stable | `rust-version` | Licence | Remark |
|---|---|---|---|---|
| wasmi | 2.0.6, 2026-12-11 | 1.86 | MIT/Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | **2.0.0, 2.0.1 and 2.0.2 are yanked**; 2.0.3 to 2.0.6 are not |
| wasmtime | **52.0.1, 2026-12-22** | 1.98.0 | Apache-2.0 WITH LLVM-exception | Also supported: 51.0.2, 50.0.5, 48.0.12 (LTS), 36.0.25 (LTS), all 2026-12-17 |
| tinywasm | 0.11.0, 2026-09-19 (0.12.0-beta.2: 2026-12-13) | 1.98 (beta: 1.100) | MIT OR Apache-2.0 | 0.x, breaking releases every two to three months |
| dlr-wasm-interpreter | 0.2.0, 2026-07-22 | 1.87.0 | MIT OR Apache-2.0 | About 5,700 downloads |
| makepad-stitch | 0.1.0, 2024-05-13 | – | MIT | No release for two and a half years |

All fit the project minimum of 1.101.

**wasmi 3.0 is in preparation on `main`** ([CHANGELOG, "Unreleased"](https://github.com/wasmi-labs/wasmi/blob/main/CHANGELOG.md)):
minimum Rust 1.95, `wasmparser` 0.228 → 0.264, a public `FuelCosts` trait in place of `CustomFuelCosts`,
`MemoryType::new` and `TableType::new` returning `Result`, non-exhaustive error enums. I found no release date.

**Other pure-Rust interpreters**

- **tinywasm** ([README at v0.11.0](https://github.com/explodingcamera/tinywasm/blob/v0.11.0/README.md)): the runner-up.
  `#![forbid(unsafe_code)]` unless `simd-x86` is on
  ([lib.rs#L9-L10](https://github.com/explodingcamera/tinywasm/blob/v0.11.0/crates/tinywasm/src/lib.rs#L9-L10)).
  Resumable calls take a fuel **or wall-clock** budget, checked every 128 instructions
  ([resume.rs#L167-L194](https://github.com/explodingcamera/tinywasm/blob/v0.11.0/crates/tinywasm/src/func/resume.rs#L167-L194)).
  It has a `ResourceLimiter`, stack limits and `canonicalize-nans`, and states that it compiles to WebAssembly. Against
  it: one main author (582 commits, the next has 7), about 32,000 downloads, and no fuzz or Miri job in
  [its test workflow](https://github.com/explodingcamera/tinywasm/blob/v0.11.0/.github/workflows/test.yaml).
- **DLR-FT/wasm-interpreter** ([README](https://github.com/DLR-FT/wasm-interpreter/blob/main/README.md)): aimed at
  avionics, interprets in place, has fuel and resumption; unfit for now because it is young (0.2.0) and its own
  examples call the store API through `unsafe`.
- **makepad/stitch** ([README](https://github.com/makepad/stitch/blob/main/README.md)): unfit. Its author says it does
  not run on 32-bit targets, that its `unsafe` code is unaudited, and that it relies on tail calls without a fallback.

## 2. Stopping on time

### wasmi

- **Fuel is off by default** and switched on with `Config::consume_fuel`
  ([config.rs#L357-L377](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/config.rs#L357-L377)).
- **What a unit costs:** 1 per Wasm operator; 0 for `nop`, `drop`, `block`, `loop`, `else`, `end`, `return` and
  `unreachable` ([costs.rs#L505-L537](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/costs.rs#L505-L537)).
  Each operator's cost can be set.
- **Size-dependent work** ([fuel.rs#L20-L42](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/core/src/fuel.rs#L20-L42)):
  1 unit per 64 bytes copied, 1 per 8 zeroed locals, 7 per byte translated, 2 per byte validated. It covers
  `memory.{grow,copy,fill,init}` and `table.{grow,copy,fill,init}`.
- Fuel is charged per block, and before a bulk operation runs
  ([exec.rs#L59-L80](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/executor/handler/exec.rs#L59-L80),
  [#L525-L531](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/executor/handler/exec.rs#L525-L531)).
  A single bulk operation cannot be interrupted, so the memory cap bounds the longest overrun of a slice. [inferred]
- **Host functions cost nothing by themselves.** The host must charge its own work through the store's fuel.
- **No interruption from another thread.** `Config` has no such option and a search of the issues for epochs or
  interrupts found nothing. Only fuel stops a call.
- **Slicing works.** `call_resumable` returns `ResumableCall::OutOfFuel`, which gives `required_fuel()` and `resume()`
  ([resumable.rs#L118-L126](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/resumable.rs#L118-L126),
  [#L417-L433](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/resumable.rs#L417-L433)).
  `Store` is asserted `Send`
  ([store/mod.rs#L389-L393](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/store/mod.rs#L389-L393)).
  So the host can grant fuel in slices and check wall time, cancellation and each extension's share of the pool in
  between. [inferred] The next slice must be at least `required_fuel()`.
- **Two gaps outside slicing.** The `start` function runs through an ordinary call during instantiation, so it is not
  resumable ([instantiate/mod.rs#L118-L134](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/module/instantiate/mod.rs#L118-L134));
  `Config::allow_start_fn(false)` forbids it. The rest of instantiation (segments, tables) shows no fuel charge in that
  file, so only module limits bound it. [inferred]

### wasmtime

- **Fuel** as above in principle, with a trap or, with `async`, a yield at intervals
  ([config.rs#L626-L662](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/src/config.rs#L626-L662)).
- **Epochs:** another thread calls `Engine::increment_epoch`, and compiled code checks a deadline
  ([config.rs#L700-L807](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/src/config.rs#L700-L807)).
  This is a real advantage over wasmi. The authors say it is not deterministic, and that bulk operations check only once
  at their start.
- **Slicing needs the `async` feature**; without it an epoch can only trap or call back (same place, L735-L738).
- Neither engine can stop a blocked host function.

## 3. Memory and compile time

- **`ResourceLimiter` / `StoreLimits` in wasmi** cover growth of linear memories (bytes) and tables (elements) and the
  number of instances, memories and tables
  ([limiter.rs#L28-L134](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/core/src/limiter.rs#L28-L134)). The
  documentation says they do not cover all memory. wasmtime's trait says the same
  ([limits.rs#L10-L32](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/src/runtime/limits.rs#L10-L32)).
- **Not covered:** the module's bytes, translated code, the engine's bookkeeping and host allocations. The value stack has
  its own limits: 1,000 calls deep and 1,000,000 bytes by default
  ([stack.rs#L6-L16](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/limits/stack.rs#L6-L16)).
- **`EnforcedLimits` does not limit the module's size** (correction, see below). It limits globals, functions, tables,
  memories, segments, parameters, results and the average bytes per function; nothing is enforced by default. `strict()`
  sets for example 10,000 functions and 1 memory
  ([engine.rs#L76-L222](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/limits/engine.rs#L76-L222)).
  wasmi's own cap is 1 GiB
  ([limits.rs#L6](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/limits.rs#L6)), so
  **our loader must check the byte length itself**.
- **Translation outside fuel: yes, possible.** The default `LazyTranslation` validates at once and translates each
  function on first use, charging that fuel to whichever call comes first
  ([config.rs#L39-L60](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/config.rs#L39-L60)).
  `Eager` translates inside `Module::new`, which has no store and therefore no fuel. [inferred] Either way
  validation is unmetered. The bound is module size times a roughly linear cost, so load modules on the worker pool and
  cap their size.
- Such attacks have been found and fixed: translation-time growth (#2134) and a stack overflow in constant expressions
  (#2133) in 2.0.5, memory growth through element segments (#2129, #2130) in 2.0.4
  ([CHANGELOG](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/CHANGELOG.md)).
- **A defect unfixed in any release touches our likely configuration.** With `Eager` and fuel on, a malformed module with an operator
  after its final `end` panics in **debug** builds
  ([#2047](https://github.com/wasmi-labs/wasmi/issues/2047), closed 2026-12-18). It is fixed on `main` (#2161), not in 2.0.6; the separate
  fix [#2095](https://github.com/wasmi-labs/wasmi/pull/2095) was closed unmerged. The reporter saw the correct error in
  release builds and names a workaround: call `Module::validate` before `Module::new`.
- **wasmtime** does not treat denial of service at compile time as a vulnerability
  ([security definition#L37-L39](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/security-what-is-considered-a-security-vulnerability.md#L37-L39)).
  Its fuel had an amplification flaw through loop optimisation until 2026-12-04
  ([GHSA-pv4f-cfmc-gph7](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-pv4f-cfmc-gph7)).

## 4. Determinism

- **NaN bits.** The core specification leaves the sign, and in some cases the payload, of a computed NaN open; the
  deterministic profile requires the positive canonical NaN
  ([numerics](https://webassembly.github.io/spec/core/exec/numerics.html),
  [profiles](https://webassembly.github.io/spec/core/appendix/profiles.html)). wasmi's `deterministic` feature does that
  for arithmetic, rounding, square root, min/max and conversions between float types
  ([value.rs#L374-L486](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/core/src/value.rs#L374-L486),
  [#L599-L664](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/core/src/value.rs#L599-L664)).
- **Across processors.** With `std`, rounding and square root use Rust's standard library; without it, or with feature
  `libm`, the `libm` crate. Wasm has no sine, logarithm or similar operator; a guest carries its own. All float operators
  left are exactly defined, so x86-64, arm64 and wasm32 hosts should agree bit for bit. [inferred, needs a test]
- **relaxed-simd** exists only with the `simd` feature
  ([lib.rs#L69](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/lib.rs#L69)). Keep `simd` off.
- **What stays open even under the deterministic profile:** `memory.grow` and `table.grow` may fail when the host runs
  out. A small fixed cap makes that unlikely, not impossible.
- **Fuel and lazy translation.** The same call costs more fuel the first time
  ([#2132](https://github.com/wasmi-labs/wasmi/pull/2132) measured 1,547 instead of 1,316 units). If a fuel limit may
  decide a result, use `Eager`. A stop by wall time is never deterministic, so such a call must yield a refusal and no
  partial result. [inferred]
- **`deterministic` is thinly tested upstream.** I found it in CI only through `--all-features`, which also turns on
  `libm`, `portable-dispatch` and `extra-checks`
  ([rust.yml#L186-L197](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/.github/workflows/rust.yml#L186-L197)). Our
  combination is not tested there.
- **wasmtime** reaches the same with `cranelift_nan_canonicalization`
  ([config.rs#L1735-L1753](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/src/config.rs#L1735-L1753)),
  deterministic relaxed-simd and fuel instead of epochs
  ([guide](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/examples-deterministic-wasm-execution.md)).

## 5. Browser build

### The engine itself on wasm32

- **wasmi:** CI builds it for `wasm32-unknown-unknown` with `--no-default-features`, but runs no tests there
  ([rust.yml#L94-L103](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/.github/workflows/rust.yml#L94-L103)). Its build
  script treats wasm32 as lacking tail calls unless the `tail-call` target feature is on
  ([build.rs#L91-L108](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/build.rs#L91-L108)), and
  **only `auto-dispatch` or `portable-dispatch` acts on that** (section 10).
- **wasmtime:** CI builds the runtime for `wasm32-wasip1`, a Tier 3 target marked "Supported but not tested"
  ([stability-tiers.md#L122](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/stability-tiers.md#L122)). I found no
  `wasm32-unknown-unknown` build of the runtime. The earlier "does not run inside a browser" is too absolute, but nobody
  supports it.

### The browser's own engine instead

| Need | Can it hold? |
|---|---|
| Operation limit | Only by rewriting the module. The [JS API](https://webassembly.github.io/spec/js-api/) has no fuel or interruption that I could find |
| Time limit | `Worker.terminate()` aborts the running script ([HTML, workers](https://html.spec.whatwg.org/multipage/workers.html)). It ends the whole worker, so one worker per extension, and no resumption [inferred] |
| Memory limit | A maximum on the memory, set by the host or written into the module |
| Same stack depth | No. Stack overflow is implementation-defined; a stack counter would have to be injected |
| Same NaN bits | No. Canonicalisation would have to be injected after each float operator |

- The known rewriting tool, [`wasm-instrument`](https://github.com/paritytech/wasm-instrument), injects gas metering and a
  stack limiter, but no NaN handling. Its last release is 0.4.0 of 2022-11-26 and its last commit on `master` dates from
  2024-04-30. I found no metering of bulk memory operations in
  [gas_metering/mod.rs](https://github.com/paritytech/wasm-instrument/blob/master/src/gas_metering/mod.rs).
- We would have to write and maintain a rewriter of our own, and prove it equal to wasmi's limits. **Running wasmi itself
  in the browser build is the simpler way to equal limits and results.** Its cost is speed, an interpreter inside
  WebAssembly, which only a spike can show. [inferred]

## 6. `unsafe`, fuzzing, audits

| | wasmi 2.0.6 | wasmtime 52.0.1 |
|---|---|---|
| `unsafe {`, `unsafe fn`, `unsafe impl` outside comments (my regex count) | 338 in about 47,000 lines; 168 in the executor | About 1,990 in `runtime`, `pulley/src` and `fiber`; 193 of them in Pulley; Cranelift not counted |
| Miri | Nightly over the whole specification test suite, plus library and documentation tests in CI ([miri.yml](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/.github/workflows/miri.yml)) | In CI, Pulley included ([main.yml](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/.github/workflows/main.yml)) |
| Fuzzing | Three targets: translate, execute, differential against Wasmtime and wasmi 1; [in OSS-Fuzz](https://github.com/google/oss-fuzz/tree/master/projects/wasmi) | [In OSS-Fuzz](https://github.com/google/oss-fuzz/tree/master/projects/wasmtime); Pulley still needs "More time fuzzing/baking" ([tiers#L96](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/stability-tiers.md#L96)) |
| Audits | SRLabs for 0.31.0 (report 2023-12-20), Runtime Verification for 0.36.0 to 0.38.0 (report 2024-11-27) ([README](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/README.md)). **None for 1.x or 2.x** | Not researched |

- wasmi's fuzz crate builds with `std`, `simd` and `memory64`, which is not our feature set
  ([fuzz/Cargo.toml](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/fuzz/Cargo.toml)). An unusual feature combination is
  exactly where GHSA-qrr7-2g7f-r9rg hid.
- **`extra-checks`** adds runtime checks in the executor; its authors expect about 20 % overhead and advise it when the
  focus is safety ([lib.rs#L75](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/lib.rs#L75)). In
  [#2059](https://github.com/wasmi-labs/wasmi/issues/2059) the maintainer calls the slowdown dramatic, so measure it. A broken
  engine invariant then panics instead of being undefined behaviour. The worker must catch that panic, so the release
  profile must not use `panic = "abort"`. [inferred]

## 7. Security handling

**wasmi**

- [SECURITY.md](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/SECURITY.md) offers private reporting. It has no table of
  supported versions and no promise of backports.
- Three published advisories ([list](https://github.com/wasmi-labs/wasmi/security/advisories)):
  - GHSA-75jp-vq8x-h4cq (CVE-2024-28123), critical: out-of-bounds write, 0.15.0 to 0.31.0.
  - GHSA-g4v2-cjqp-rfmq (CVE-2025-66627), high: use after free in linear memory, 0.41.0 to 1.0.0. Fixed in four release
    lines, so backports do happen.
  - GHSA-qrr7-2g7f-r9rg, high: wrong decoding with `simd` but without `memory64`, 2.0.0-beta.4 to 2.0.2.
- **RustSec has no entry for wasmi** ([advisory-db](https://github.com/rustsec/advisory-db/tree/main/crates)). `cargo-deny`
  reads RustSec, so our gate stays silent on wasmi's advisories. The yanked versions would be reported. [inferred]
- **Several memory-safety fixes have no advisory at all** ([CHANGELOG](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/CHANGELOG.md)):
  use after free through an aliased memory (#2051, 2.0.1), resuming on another store (#2103) and modules from another
  engine (#2113) (2.0.2), stack overrun with `v128` host functions (#2137) and a data race in `Debug` (#2138) (2.0.5).
  Someone has to read each changelog.
- Time from report to fix is not public for the advisories. [unverified]

**wasmtime**

- Fixes are backported to every supported release
  ([stability-release.md#L13](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/stability-release.md#L13)). RustSec
  carries its advisories.
- [118 GitHub advisories in total, 94 of them in 2026](https://github.com/bytecodealliance/wasmtime/security/advisories):
  7 critical, 7 high, 51 medium, 29 low. All but one of the critical ones concern Cranelift or Winch. The number shows how
  hard it is examined as much as how many faults it has.
- **Only Tier 1 features count as security vulnerabilities**
  ([definition#L7-L8](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/security-what-is-considered-a-security-vulnerability.md#L7-L8)).
  Pulley is Tier 2, as are arm64 Linux and macOS; Windows on arm64 is Tier 3
  ([tiers#L85-L127](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/stability-tiers.md#L85-L127)). The backport
  guarantee therefore does not formally reach a Pulley build. [inferred]

## 8. Upkeep

- **wasmi:** Robin Freyler (Robbepop) has owned it since Parity handed it over on 2024-02-01
  ([NEWS.md](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/NEWS.md)). The maintainer has 1,244 commits, the next contributor 125. The Stellar
  Development Foundation has sponsored it since October 2024. Six patch releases came between 2026-11-17 and 2026-12-11.
  2.0.0 is under four months old and 3.0 is under way, so expect a breaking upgrade in 2027. [inferred]
- **wasmtime:** the Bytecode Alliance. A new major version on the 20th of each month, supported for two months; every
  twelfth is an LTS for 24 months
  ([stability-release.md](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/stability-release.md)). An LTS line
  would suit us better than the monthly one.

## 9. Component Model

- **wasmi: no.** [#897](https://github.com/wasmi-labs/wasmi/issues/897) has been open since 2024-01-16. The maintainer wrote
  in February 2025 that it is neither planned nor ruled out and would come after function references and GC. Third-party
  crates (`wasm_component_layer` with `wasmi_runtime_layer`) exist; I did not examine them.
- **wasmtime: yes**, Tier 1
  ([tiers#L37-L38](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/stability-tiers.md#L37-L38)), and Cranelift can
  emit it for Pulley (same file, L338-L339).
- Choosing wasmi means describing the interface so that it works over core WebAssembly.

## 10. Native code, build scripts, executable memory

### wasmi

- No C, no assembler. Its build script only sets `cfg` flags
  ([build.rs](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/build.rs)). It is an interpreter and needs no
  executable memory. [inferred]
- **The decided feature set lacks `auto-dispatch`, and that matters.** Without `auto-dispatch` and `portable-dispatch`,
  wasmi always uses the tail-call backend
  ([dispatch/mod.rs#L1-L14](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/src/engine/executor/handler/dispatch/mod.rs#L1-L14)).
  On stable Rust that backend relies on LLVM turning ordinary calls into tail calls. Where LLVM does not, each operator
  leaves a native stack frame behind and a loop overflows the stack
  ([rust.yml#L207-L213](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/.github/workflows/rust.yml#L207-L213)). The build script
  names the cases: opt-level 0 or 1, builds with `debug-assertions`, wasm32 without `tail-call`, and unlisted processors
  ([build.rs#L70-L108](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/crates/wasmi/build.rs#L70-L108)). A native stack
  overflow ends the process and cannot be caught. [inferred]
- `auto-dispatch` picks the portable loop in those cases. It needs Cargo 1.93 or newer to see `debug-assertions`, and does
  not see them when set through `RUSTFLAGS`
  ([CHANGELOG#L185-L187](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/CHANGELOG.md#L185-L187)). `portable-dispatch` is the
  most conservative choice: never tail calls, slower.

### wasmtime

What C or assembler a build **without default features, with `runtime`, `std`, `cranelift`, `pulley`** compiles
([crates/wasmtime/build.rs](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/build.rs)):

| Host | Compiled |
|---|---|
| Windows | Nothing (L165-L172), unless `debug-builtins` is on |
| Linux, macOS on x86-64 and arm64 | [`helpers.c`](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/src/runtime/vm/helpers.c), 68 lines, of which only a small shim for unwinding symbols remains without `debug-builtins` |
| Windows with `async` (needed for slicing) | also [`crates/fiber/src/windows.c`](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/fiber/src/windows.c), 10 lines |
| Not compiled | `ittapi` (only with `profiling`), `gdbjit.c` (only with debugging support) |

- `cc` stays a build dependency of `runtime`. Fiber switching elsewhere is inline assembler in Rust. A row in 04 §11 would
  be needed.
- **Cranelift cannot be left out.** Without a compiler, wasmtime loads only precompiled modules, and `Module::deserialize`
  is `unsafe` because a crafted file can run arbitrary code
  ([module.rs#L385-L400](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/src/runtime/module.rs#L385-L400)).
  Third-party packages would have to arrive as `.wasm` and be compiled to Pulley bytecode in the app.
- **Pulley needs no executable pages**
  ([code_memory.rs#L460-L472](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/src/runtime/code_memory.rs#L460-L472)).
- **Native code** is written first and then switched to read and execute, never both at once
  ([mmap.rs#L139-L191](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/crates/wasmtime/src/runtime/vm/sys/unix/mmap.rs#L139-L191)).
  On macOS it does not use `MAP_JIT` ([#11989](https://github.com/bytecodealliance/wasmtime/issues/11989), open). Apple's
  narrow entitlement [`allow-jit`](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.allow-jit)
  covers only `MAP_JIT`, so a hardened app would probably need the broader
  [`allow-unsigned-executable-memory`](https://developer.apple.com/documentation/bundleresources/entitlements/com.apple.security.cs.allow-unsigned-executable-memory),
  which Apple warns about. [inferred] It applies only under the hardened runtime.

## 11. Speed

**Figures by the engines' own authors, none checked by us:**

| Source | Figure |
|---|---|
| wasmi [CHANGELOG 2.0.0](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/CHANGELOG.md) | 2.0 about 2.2 times as fast as 1.0 (geometric mean) |
| wasmi maintainer in [#2059](https://github.com/wasmi-labs/wasmi/issues/2059), 2026-10-20 | 4 to 8 times slower than Cranelift on Apple Silicon, 8 to 15 times on x86-64, bad cases 20 times |
| wasmi [docs/usage.md#L58](https://github.com/wasmi-labs/wasmi/blob/v2.0.6/docs/usage.md#L58) | A debug build can be 100 times slower than an optimised one; asks for fat LTO and one codegen unit |
| wasmtime [examples-pulley.md#L80-L95](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/examples-pulley.md#L80-L95) | Pulley about 10 times slower than native; compile time similar to native |
| wasmtime [examples-interrupting-wasm.md](https://github.com/bytecodealliance/wasmtime/blob/v52.0.1/docs/examples-interrupting-wasm.md) | Epoch checks cost about 10 % |

By these figures wasmi and Pulley are in the same class. [inferred] Stitch's comparison predates wasmi 2 and says nothing
about it.

## Comparison against 08 §6

| 08 §6 | wasmi 2.0.6 | wasmtime 52.0.1, native | wasmtime 52.0.1, Pulley | tinywasm 0.11.0 |
|---|---|---|---|---|
| Isolation | Yes; nothing is reachable unless the host links it | Yes | Yes | Yes |
| Limits: memory | Memories, tables, counts; not engine memory | Same | Same | Memories, tables, stacks |
| Limits: operations | Fuel, deterministic | Fuel | Fuel | Fuel, overshoots by up to 128 instructions |
| Limits: time, share of pool | Fuel slices with checks between them | Epochs, or slices with `async` | Same | Fuel or time slices |
| Determinism | `deterministic` feature | By configuration | By configuration | `canonicalize-nans`; not examined further |
| Language neutrality | Core Wasm | Core Wasm and components | Core Wasm and components | Core Wasm |
| Browser | Same engine; built in CI, not tested | No | Only `wasm32-wasip1`, untested | Stated by the authors |
| Native code | None | C shim and generated machine code | C shim (none on Windows without `async`) | None |
| Assurance | OSS-Fuzz, Miri; no audit of 2.x; no RustSec entries | Strongest: team, backports, RustSec | Tier 2, outside the vulnerability policy | No `unsafe`; no fuzzing found |

## Recommendation

**wasmi 2.0.6**, default features off, with `std`, `validate`, `deterministic` and **`auto-dispatch`**. `extra-checks` is
@greluc's call: I would switch it on for 1.0, because extensions are untrusted and 2.x is unaudited. Both change the
decision of 2026-12-21 and need the owner's yes.

How to use it, so that 08 §6 holds:

1. Check the module's byte length first, then `Module::validate`, then `Module::new`, all on the worker pool.
2. `EnforcedLimits::strict()` or tighter; `StoreLimits` for memory, tables and counts; `allow_start_fn(false)`; explicit
   stack limits.
3. `CompilationMode::Eager`, so that fuel per call does not depend on earlier calls.
4. Run every call through `call_resumable` in fuel slices; check the clock, cancellation and the share between slices.
   Charge fuel for host functions.
5. Leave `simd`, `memory64` and `wat` off.
6. Keep the engine behind one narrow interface of our own, with our own fuzz target and a conformance suite, so that a
   move to wasmi 3, wasmtime or tinywasm touches one crate.
7. Watch wasmi's GitHub advisories and changelog by hand, because `cargo-deny` will not report them.

**Strongest counter-argument.** The sandbox is the security boundary for code from strangers, and we would rest it on the
younger, thinner option: an executor under four months old, three yanked releases, several memory-safety bugs fixed
without an advisory, no audit, one maintainer, no backport promise. wasmtime has a team, a disclosure process, LTS
releases, interruption from outside and the Component Model, and Pulley removes the JIT objection.

**Why I still recommend wasmi.** Pulley is the part of wasmtime its own policy leaves out, it needs Cranelift in the app,
and it has no supported browser build. Without that, R-NF-11 would need a second engine or a rewriter of our own with
provably equal limits, which is more unaudited code than wasmi. **If @greluc drops "same extensions in the browser" from
1.0, the balance shifts towards wasmtime LTS with Pulley** and should be weighed again.

## Corrections to the reading of 2026-12-21

| It says | Correct |
|---|---|
| `EnforcedLimits` covers module size and locals | It covers neither. Module size has only a fixed 1 GiB cap. 04 §10 repeats the module-size claim and needs the same fix |
| `auto-dispatch` "if wanted" | Needed for debug builds and wasm32, see section 10 |
| "Not yanked" (2.0.6) | True, but 2.0.0 to 2.0.2 are yanked |
| Newest wasmtime is 52.0.0 | 52.0.1 since 2026-12-22 |
| wasmtime compiles C helpers on hosts Cranelift supports | Not on Windows without `debug-builtins` |
| wasmtime does not run inside a browser | No supported or tested build; Pulley makes it possible in principle |
| (missing) | wasmi's advisories are not in RustSec |

Confirmed: version, date, Rust version, licence, no native code, audits, `wasmparser` 0.228, and the `unsafe` count
(338 against 339).

## Not verified

- Whether wasmi's `ResumableCall` is `Send`, which matters if slices of one call may move between threads.
- Whether instantiation is entirely free of fuel; I read one file, not every callee.
- Whether translation cost is linear for every valid module. The authors aim at it; #2134 was an exception until 2.0.5.
- Where wasmi enforces each constant of `limits.rs`; [#1468](https://github.com/wasmi-labs/wasmi/issues/1468) on the JS API
  limits is still open.
- Whether the release build does anything unintended in the case of #2047. The reporter did not check it either.
- Any audit of wasmtime, and any published audit of wasmi 2.x (SRLabs is credited with reports, I found no document).
- tinywasm beyond its README, `engine.rs`, `resume.rs`, manifest and test workflow.
- How a Rust panic inside the engine behaves in our own browser build.

## Needs a spike

1. **Speed** with our own work: a planning check over a large layout, a script on each event; wasmi with and without
   `extra-checks`, against Pulley, at our release profile and in debug builds.
2. **Fuel to time** on the slowest supported machine, and the cost of slicing, to choose the slice size.
3. **Worst cases:** time and memory to validate and translate a module at our size limit; the largest `memory.fill`; the
   memory of an idle instance (a user reports about 1.2 to 1.4 MiB per store in
   [#2058](https://github.com/wasmi-labs/wasmi/issues/2058)).
4. **Bit-identical results** on x86-64, arm64 and wasm32 in a browser, with our exact feature set.
5. **wasmi in the browser:** does it build with our features, how fast is it, and does a loop leave the stack intact?
6. **Failure:** a hostile loop, deep recursion, exhausted memory and an engine panic each end the call, not the app, in
   debug and release builds.

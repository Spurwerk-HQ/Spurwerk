# Interface description on wasmtime 48 LTS with Pulley (O-10)

> **Doc type:** Historical record — research findings for
> [Sandbox technology and script language for extensions at source (O-10)](https://github.com/Spurwerk-HQ/Spurwerk/issues/226).
> Last reviewed: 2026-12-23. Overview: [extension-sandbox.md](extension-sandbox.md).

Checked: 2026-12-23. Follow-up to `extension-sandbox-interface-comparison.md`, which assumed wasmi. Primary sources only, read over the network.
Nothing was downloaded, built or run, so every statement about behaviour comes from documentation or source code, not
from a test.

**[R]** = read at the linked source. **[I]** = inferred from what was read. **unverified** = no primary source opened.
Links are pinned to a tag or commit unless marked *(unpinned)*; issues, pull requests and advisories are live.

| Short name | Version | Commit |
|---|---|---|
| **wasmtime 48** | v48.0.12, 2026-12-17, newest 48.0.x | `41bebab129cd4beef397c702738ac0685c6b63d1` |
| wasmtime 52 | v52.0.1, 2026-12-22 | `f2806c6e85233af950703a0b7df4a804458563ed` |
| CM spec | `component-model` main, 2026-12-22 | `5a1a972d35f3583bc818577cf787ecf21f8bc0a2` |
| wasm-tools | v1.264.0 | `9929c14cfcaf56a0024eb43f7e41495bcda14cbc` |
| componentize-go | main | `b18e4f2de704fd40e53bc73a8cc8aee92d61d30c` |
| jco | main | `ff9e1f8f94f65fbfa50a759c189043bc95c6eb47` |

## Short answer

- **Yes, choose real components described in WIT.** On wasmtime the reasons for core modules or messages are gone,
  except a smaller attack surface and independence from the engine.
- **Types may grow in a minor after all, but by a different rule.** Freeze one WIT package per released minor; the
  app offers each supported minor under its exact version and converts, using a declared fallback. "Only payload-free
  enums grow" is neither enough nor needed on components.
- **Three defaults are not what we need:** component async is compiled in and on; `define_unknown_imports_as_traps`
  can shadow our own implementation; and nothing we can rely on stops an extension from being re-entered.
- `invoke`/`describe` remains, for scripts only.

## 1. Components on wasmtime 48

### Status

| Point | Finding |
|---|---|
| LTS | Every twelfth major, 24 months of support; security fixes are backported, features are not. 48.0.0 is from 2026-08-20, so support ends about August 2028 [I]. [R: [release policy](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/docs/stability-release.md)] |
| Component Model | **Tier 1**, on by default, although it is not a phase 4 proposal. [R: [tiers](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/docs/stability-tiers.md)] |
| Pulley | **Tier 2**; the stated gap is more time fuzzing and baking. It supports components. The same in 52. [R: same page] |
| Fuzzing | Partial: various component shapes, static and dynamic API, but no generator in the style of `wasm-smith`. The general fuzz configuration can pick Pulley as its compiler strategy. The same in 52. [R: [proposals](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/docs/stability-wasm-proposals.md), [`component_api.rs`](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/fuzz/fuzz_targets/component_api.rs), [`config.rs`](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/fuzzing/src/generators/config.rs#L988-L1014)] |
| WASI | `wasmtime-wasi` 48.0.12 carries WASI 0.2.12 and a 0.3 implementation. It is a separate crate; we need not depend on it. [R: [crates/wasi](https://github.com/bytecodealliance/wasmtime/tree/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasi)] |

**Async is on, not off.** `component-model-async` is in the crate's default features, and the feature flag and
`concurrency_support` default to on when it is compiled in.
[R: [Cargo.toml](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/Cargo.toml),
[config.rs L2557](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/config.rs#L2557)]
We should set `default-features = false` and leave it out, for two reasons: §5.3 needs only synchronous calls, and
async is where many defects sit (next paragraph). [I] An extension that uses async types then fails validation, a
clean refusal at install. [I from
[`concurrent_disabled.rs`](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/concurrent_disabled.rs)]

**Advisories.** The repository lists 118 published advisories, 72 of them since 48.0.0 came out.
[R: [advisories](https://github.com/bytecodealliance/wasmtime/security/advisories), counted 2026-12-23; not all affect
48] Many concern component async or the WASI crates, which we would not compile. Some would affect us:

| Advisory | Effect | Lesson for us |
|---|---|---|
| [GHSA-fc7q-w4mv-833p](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-fc7q-w4mv-833p) | lists of zero-sized elements were free of hostcall fuel | no single-case variants or empty records in lists |
| [GHSA-jqpg-j7w6-42pr](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-jqpg-j7w6-42pr) | dynamic `Val` could allocate at least about 100 times the counted memory; `bindgen!` hosts not affected | `Val` only where needed (section 5) |
| [GHSA-q554-3cjc-rx7p](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-q554-3cjc-rx7p) | resource handles counted against no limit; now 100,000 per store by default | set `set_max_component_handles` low |
| [GHSA-m52w-cccm-qw7c](https://github.com/bytecodealliance/wasmtime/security/advisories/GHSA-m52w-cccm-qw7c) | memory corruption when instantiating a component's non-exported module | update promptly |

All are fixed in 48.0.12. [R] The line had twelve patch releases in four months, so a Spurwerk release must be able
to follow a wasmtime patch quickly. [I]

### `bindgen!`: typed host bindings

- It reads WIT and generates, per world, a struct with `add_to_linker`, a `Host` trait per imported interface, Rust
  types, and typed accessors for the exports. Options cover traps per function, error types, extra derives, and
  `with:` to reuse types or modules from another `bindgen!` call.
  [R: [macro docs](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/mod.rs#L177-L540)]
- **Dependency of the generated code:** the `wasmtime` crate only, but through `component::__internal`, which is
  excluded from the API stability promise. Expand it at build time against the locked version; never commit the
  output. [R for the first part, same file; I for the advice]
- **Maturity:** used in production with one frozen module per interface version by Zed
  ([wit.rs](https://github.com/zed-industries/zed/blob/0608a2c2d00fdc5b049faad7978c93bb22b8d0af/crates/extension_host/src/wasm_host/wit.rs)),
  and on **48.0.11 with an optional Pulley feature** by ZeroClaw
  ([Cargo.toml](https://github.com/zeroclaw-labs/zeroclaw/blob/f5e111e889bb8c3f3630003137b2ccab015321a8/crates/zeroclaw-plugins/Cargo.toml)). [R]

### Dynamic API

- `Val` covers every WIT type; `Func::call` takes slices of `Val`; `LinkerInstance::func_new` registers a host
  function without a Rust type. The docs call `Val` flexible but not efficient.
  [R: [values.rs](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/values.rs#L67-L97),
  [linker.rs](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/linker.rs#L731)]
- The `func_new` closure receives the function type *the component declared*, parameters and results. At link time
  only sync or async is checked, so it accepts any signature and errors appear when it is called.
  [R: [host.rs](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/func/host.rs#L696-L702)]
- `Component::component_type()` lists imports and exports with their types **without running the extension**. The
  install check of §5.7 can rest on it. [R for the function, I for the use]

### Limits that components add

`Store::set_hostcall_fuel` bounds the data a guest passes to the host **per call**, 128 MiB by default; data from the
host to the guest is not bounded by it. A trap poisons the whole store, so each extension instance needs its own
store.
[R: [store.rs](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/store.rs)]

## 2. The three options, on wasmtime only

| Criterion | **WIT, real components** | WIT, core modules | Protobuf or CBOR messages |
|---|---|---|---|
| Host bindings | `bindgen!`, maintained upstream | own generator | codec, plus own function glue |
| Guest bindings | Rust, C/C++, C#, Go, MoonBit, JS, Python | Rust, C/C++, MoonBit; no JS or Python tool builds for our convention | codec in many languages, glue by us in each |
| Install check of types | complete, from the binary | names and core signatures only | none; errors at run time |
| New function in a minor | yes | yes | yes |
| Grown enum, variant or record | yes, with one package per minor and an adapter | payload-free enums only, own rule | yes, natively; still needs a declared fallback |
| Values of unknown type | `Val`, plus `invoke` for scripts | `invoke` | natural |
| Limits at the boundary | hostcall fuel, handle limit | own code | own code |
| Code we own at the boundary | import check, adapters | canonical-ABI subset, generator, checks | framing, dispatch, checks |
| Attack surface in the engine | larger: component translator, lifting, handles | **smallest** | **smallest** |
| Change of engine later | needs another component host | **easy** | **easy** |
| Browser | jco, wcmp, perhaps wasmtime itself (section 6) | direct | direct |
| Standardisation | phase 1, tier 1 in wasmtime | subset frozen by us | Protobuf and CBOR are stable |

[R: sections 1, 3, 4 and 6 here, sections 3 to 6 of `extension-sandbox-interface-comparison.md`; the judgements are I.]

**Is there still a reason for anything else?** Two real ones: a smaller trusted base and a free choice of engine.
Neither outweighs writing and maintaining our own ABI, generator and type checker, which would be security code with
one user. Growing types was the best argument for messages; it falls away with section 4. [I]

## 3. Guest languages without WASI

### What each toolchain produces

"Clean" means that the component imports nothing from `wasi:`.

| Language | Route | Clean? |
|---|---|---|
| **Rust** | `wasm32-unknown-unknown`, wit-bindgen, `wasm-tools component new` | **yes**. `wasm32-wasip2` is not: its `std` imports WASI |
| **MoonBit** | core module, then `component new` | yes by the documented steps [I] |
| **C/C++** | wit-bindgen, WASI SDK | depends on the libc parts used. The tutorial's component with the standard adapter imports `wasi:io`, `cli`, `clocks` **and `filesystem`** ([c.md L286](https://github.com/bytecodealliance/component-docs/blob/18fee69de8e16c1e7f4f0167a235b47651272d40/component-model/src/language-support/building-a-simple-component/c.md)) [R] |
| **Go** | componentize-go: `GOOS=wasip1` plus an embedded adapter ([cmd_build.rs](https://github.com/bytecodealliance/componentize-go/blob/b18e4f2de704fd40e53bc73a8cc8aee92d61d30c/src/cmd_build.rs), [utils.rs](https://github.com/bytecodealliance/componentize-go/blob/b18e4f2de704fd40e53bc73a8cc8aee92d61d30c/src/utils.rs)) [R] | no, needs stubs |
| **C#** | componentize-dotnet, NativeAOT-LLVM; under heavy development | no, needs stubs |
| **JavaScript** | ComponentizeJS with all features disabled (`jco componentize --disable=all`); engine about 8 MB | **yes**; random becomes deterministic, timers panic, errors trap without a message |
| **JavaScript** | componentize-qjs `--stub-wasi --sync`; practically one developer | yes |
| **Python** | componentize-py `--stub-wasi` | yes; the random seed is baked in at build time, so every instance repeats one sequence |

[R: [ComponentizeJS](https://github.com/bytecodealliance/ComponentizeJS/blob/26e45b165563a4ea1d3b15256c2f6aa6c20cbfcc/README.md),
[JS guide](https://github.com/bytecodealliance/component-docs/blob/18fee69de8e16c1e7f4f0167a235b47651272d40/component-model/src/language-support/building-a-simple-component/javascript.md),
[componentize-py](https://github.com/bytecodealliance/componentize-py/blob/ba2beb33ed5046257cf4b52eefcacec2d448e18e/README.md),
[componentize-dotnet](https://github.com/bytecodealliance/componentize-dotnet/blob/f6bfc5a9a5a25728aeec959be60c8f737278a183/README.md);
componentize-qjs main `f4cb3a6a98afa2310e62a79af7acd2e1157e1ef8`. No toolchain was run.]

So Rust, JavaScript, Python and MoonBit can deliver clean components today; Go, C# and some C/C++ code cannot without
help.

### What the host does with `wasi:` imports

| Import | Treatment (proposal) [I] |
|---|---|
| `wasi:clocks` | wall and monotonic time from the app's `Clock`, fixed for the length of one call; subscribing traps |
| `wasi:random` (`random`, `insecure`, `insecure-seed`) | one generator seeded by the app per call, with a limit per request |
| `wasi:cli` environment, exit, stdio, terminal | empty environment; exit traps; output to the extension's log with a limit; input at end of file; no terminal |
| `wasi:io` | only what stdio needs; `poll` returns at once or traps |
| `wasi:filesystem` | no preopened directories; every other function traps |
| `wasi:sockets`, `wasi:http`, all of WASI 0.3, anything unknown | **refused at install**, with the name of the import |

### WASI-Virt or our own implementation?

**Our own implementation in the host**, generated with `bindgen!` from the WASI WIT.

- WASI-Virt can only allow or deny clocks and random; it cannot redirect them to our `Clock` or seed. It covers
  WASI 0.2 only and runs at the author's side, where the app cannot rely on it. It is useful for removing imports.
  [R: [WASI-Virt](https://github.com/bytecodealliance/WASI-Virt/blob/ee89fc81d89cf30665c495a3a887ca6ed65b763b/README.md)]
- `wasmtime-wasi` accepts own clocks and random sources and lets us link single interfaces
  ([ctx.rs](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasi/src/ctx.rs#L329-L377)) [R].
  It also brings tokio and file and socket code into the build, and many advisories. [I]
- **Better still for Go and C:** `wasm-tools component new --adapt` accepts a custom adapter for
  `wasi_snapshot_preview1`
  ([component.rs L90](https://github.com/bytecodealliance/wasm-tools/blob/9929c14cfcaf56a0024eb43f7e41495bcda14cbc/src/bin/wasm-tools/component.rs#L90)) [R].
  The development kit could ship one that maps clock and random to our own interface and drops the rest. Those
  components would be clean and the host would need no `wasi:` code at all. [I, spike 5]

Start with "clean components only", and add shims when a second language needs them. [I]

## 4. Versioning against §5.7

### How wasmtime matches versions

- An import `spwk:ext/blocks@1.0.0` first looks for that exact name in the linker, then for the highest registered
  version of the same major (for `0.x`: the same minor). It works in both directions.
  [R: [names.rs L139](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/environ/src/component/names.rs#L139-L203)]
- After the name, **types are compared**. Extra host functions are fine, a missing one is an error. For typed host
  functions the match is exact: cases and fields by number, order and name; there is no subtyping.
  [R: [typed.rs L2209](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/func/typed.rs#L2209)]
- `1.0.0`, `1.2.0` and `2.0.0` may stand side by side in one linker, so **two majors are no problem**.
  [R: names.rs, tests]

### Growing enums: what happens exactly

| Situation | Result in 48.0.12 |
|---|---|
| Typed host at 1.2 with a new enum case; the guest was built against 1.0 and uses that function | **refused at link time**, before any code runs [R] |
| Dynamic host function returns `Val::Enum("new")` to that guest | lowering checks the *guest's* type, reports an invalid case name, and the call traps; the store is dead [R: [values.rs L1250](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/values.rs#L1250-L1255)] |
| The app passes `Val::Enum("new")` as an argument to the guest's export | `Func::call` returns an error [R] |

An unknown case therefore never reaches a guest, and nothing is silently misread. But a grown enum without further
work locks out **every** older extension that uses it.

**Does the host know the guest's minor?** Yes: import and export names carry the package version the guest was built
with, and the app can read them at install. Two exceptions: components built with `--emit-canonical-names` import
only `@1` and keep the rest in a suffix field; that is off by default in wasm-tools and has a setting in wasmtime 52
but none in 48. [R:
[component.rs](https://github.com/bytecodealliance/wasm-tools/blob/9929c14cfcaf56a0024eb43f7e41495bcda14cbc/src/bin/wasm-tools/component.rs),
[config.rs at 52](https://github.com/bytecodealliance/wasmtime/blob/f2806c6e85233af950703a0b7df4a804458563ed/crates/wasmtime/src/config.rs#L1532)]
And a component that imports nothing from us tells us nothing. The manifest should state the version too, and the
install check should compare the two. [I]

### The old rule and the new one

"Only payload-free enums grow" relied on our own generated guest code receiving an unknown number and mapping it.
With components the guest's binding is generated upstream and types are checked structurally, so **that rule cannot
work as a wire rule**. The replacement [I]:

1. Each released minor is a **frozen** WIT package, `spwk:ext@1.0.0`, `@1.1.0` and so on. No patch versions.
2. The app has one `bindgen!` module per supported minor. Unchanged interfaces are shared with `with:`.
3. For each guest the app fills a linker with **exactly the guest's minor**, one linker per minor.
4. The app works internally with the newest types and converts at the edge:
   - *app to guest:* a new case becomes its **declared fallback**, a new record field is left out;
   - *guest to app:* an old case always exists in the new type, a new field takes its **declared default**.

This allows enums, variants **with payload**, flags and records to grow, more than §5.7 asks. Zed runs this pattern.

Costs and limits:

- One module and its conversions per minor, until the major is dropped. The number of minors per major needs a
  bound.
- By WIT's own rules this growth is breaking. `semver_check` in wasm-tools compares types for equality, and ZeroClaw's
  policy also forbids it within a major. Other tools that swap minors on their own (jco, wac, wcmp) will not
  apply our fallbacks. [R:
  [semver_check.rs](https://github.com/bytecodealliance/wasm-tools/blob/9929c14cfcaf56a0024eb43f7e41495bcda14cbc/crates/wit-component/src/semver_check.rs),
  [VERSIONING.md](https://github.com/zeroclaw-labs/zeroclaw/blob/f5e111e889bb8c3f3630003137b2ccab015321a8/wit/VERSIONING.md)]
- It helps **older extensions on a newer app**. A newer extension on an older app links only if no type it uses has
  grown; otherwise it is refused. Authors therefore build against the lowest minor they need.
- **Keep one linker per minor.** wasmtime pull request
  [#14462](https://github.com/bytecodealliance/wasmtime/pull/14462), open and marked breaking, would forbid two
  versions of one major in a single linker. [R]

### Optional functions

**`define_unknown_imports_as_traps` is a trap itself.** If the app registered `blocks@1.2.0` and the guest imports
`blocks@1.0.0`, it creates a new instance under the guest's exact name and fills it with failing stubs. The exact
name then wins, so **working functions are replaced by failing ones**.
[R: [linker.rs L357](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/linker.rs#L357-L453);
confirmed in [issue #14346](https://github.com/bytecodealliance/wasmtime/issues/14346), where a maintainer calls it
arguably a bug, and in [issue #10663](https://github.com/bytecodealliance/wasmtime/issues/10663). Both are open.]
It would also satisfy forbidden `wasi:` imports, turning a refusal at install into a failure in operation. [I]

Instead [I]:

1. Read the imports from `component_type()` at install.
2. Accept only `spwk:ext` of a supported major, declared services, and the short WASI list.
3. Register our functions under the guest's version. Stub **only** functions of a later minor, with `func_new`.
4. Give the guest a query, for example `has-function(interface, name) -> bool`. An extension that calls a missing
   function anyway traps.

Optional imports in the Component Model itself are a proposal
([#775](https://github.com/WebAssembly/component-model/pull/775), open) and cannot be planned on. LTS 48 will not
receive them. [R for the state, I for the LTS]

### What §5.7 should say

Proposed content, for the owner's decision:

> - Each released `MAJOR.MINOR` of the interface description is frozen and stays available.
> - A minor may add extension points, functions an extension may ignore, enum and variant cases with a declared
>   fallback, and record fields with a declared default. It never removes, renames or changes the meaning of anything.
> - The app offers an extension the types of the minor it was built against and applies fallbacks and defaults itself.
>   An extension never sees a case its minor does not know.
> - An extension built against a newer minor than the app's is accepted only if every type it uses is unchanged;
>   otherwise it is refused at install, naming the app version it needs.
> - Fallbacks and defaults are part of the interface description and of the API reference.

A case with no harmless fallback (for example a new signal aspect or a new refusal that matters for safety) needs a
new function, not a new case. [I]

## 5. Services between extensions and scripts

### Services (§5.4)

It can be done without generated code [I, from the APIs in section 1]:

1. **At install:** compare A's import type with B's export type, both from `component_type()`. Refuse mismatches and
   cycles.
2. **At link:** define A's import in A's linker with `func_new`.
3. **At a call:** the closure checks the capabilities both hold, enters B's store, passes the `Val`s to B's
   `Func::call`, and returns the results. `Val` copies the data, so no memory is shared.

Rules this needs:

- **No resources** in service interfaces, only plain values; handles belong to a store. [I, spike 4]
- **Do not compose A and B** with `wac`: the call would then bypass the app and its capability check. [I]
- **Fuel** is counted per store. The app must hand B part of A's remaining budget, subtract what B used, and treat
  B's exhaustion as a refusal to A. Hostcall fuel must be set on both stores. [I]
- **Traps:** a trap in B poisons only B's store. A should receive an error, not a trap. [I]

**Re-entrance.** The specification permits recursive re-entry and asks hosts to do it only where a component's
documentation supports it ([Concurrency.md, "Reentrance"](https://github.com/WebAssembly/component-model/blob/5a1a972d35f3583bc818577cf787ecf21f8bc0a2/design/mvp/Concurrency.md#reentrance)). [R]
In wasmtime:

| Build | Host calls back into a component that is still running |
|---|---|
| 48, async support on | trap `CannotEnterComponent` ([concurrent.rs L1884](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/concurrent.rs#L1884-L1909)) [R] |
| **48, async compiled out (our build)** | **allowed** ([concurrent_disabled.rs L177](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/src/runtime/component/concurrent_disabled.rs#L177)) [R] |
| 52 | allowed; only a poisoned store is refused ([store.rs L407](https://github.com/bytecodealliance/wasmtime/blob/f2806c6e85233af950703a0b7df4a804458563ed/crates/wasmtime/src/runtime/component/store.rs#L407), test `reenter_during_host`) [R] |

So the app must refuse re-entry itself, with a list of running extensions and a depth limit. Refusing cycles at
install prevents the normal case; the guard covers mistakes. [I]

### Scripts (§5.5): is `invoke`/`describe` still needed?

**Yes, but only for the interpreter.** A component's imports are fixed when it is built, so a Python interpreter
shipped once cannot import a service that appears later. [I]

- The **app's own** functions are imported normally and typed, through the interpreter's binding layer.
- **Services of other extensions** go through one generic pair: `describe` lists the functions and types a script may
  use, `invoke(service, function, arguments)` calls one. The app converts to and from `Val`, checks against B's
  declared type, and applies the same rights, fuel and re-entry rules.
- WIT has no recursive types, so arguments travel as `list<u8>` with one self-describing encoding. CBOR with a small
  fixed profile fits; JSON would match the later integration API (§12). This choice is still open.
- Ordinary extensions do not get `invoke`; they declare their dependencies and are checked at install.

Services come after 1.0, so 1.0 needs only the typed part. [I]

## 6. Browser version after 1.0

No browser runs components natively. Choosing components **keeps the road open**; there are three ways:

| Way | Read | Open questions |
|---|---|---|
| **jco** | `transpile` turns a component into JavaScript and core modules, normally at build time; its docs also describe streaming a component at run time without a build step ([transpiling.md](https://github.com/bytecodealliance/jco/blob/ff9e1f8f94f65fbfa50a759c189043bc95c6eb47/docs/src/transpiling.md)) [R] | the app would sit behind a JavaScript layer |
| **wcmp 0.1.4** | Rust, mirrors wasmtime's API, `wasm32-unknown-unknown` with the browser's engine ([README](https://github.com/dialog-db/wasm-component-model-polyfill/blob/v0.1.4/README.md)); MPL-2.0 [R] | three months old, practically one author |
| **wasmtime with Pulley in the browser** | an open-source project compiles wasmtime 49.0.2 with Cranelift, `pulley32` and components for `wasm32` ([lib.rs](https://github.com/pie-project/pie/blob/196805d0ce77c52133059c4ef3afe696a17edcd2/crates/wasmtime-web/src/lib.rs), [Cargo.toml](https://github.com/pie-project/pie/blob/196805d0ce77c52133059c4ef3afe696a17edcd2/crates/wasmtime-web/Cargo.toml)) [R] | speed, download size; whether 48 has everything it needs; wasmtime does not list the browser as a target |

- With jco and wcmp the browser's engine runs the code. It has **no fuel**, so the limits and determinism §6 asks for
  need another solution (a worker that is ended on time-out, or instrumented modules). [I]
- The third way keeps fuel, limits, host code and adapters identical. It is the most attractive and the least proven.
  `extension-sandbox-interface-comparison.md` did not know of it. Without `async`, the fibre support that project replaces should not be needed. [I]
- In jco and wcmp, versions of one major are also interchangeable, so the adapters of section 4 must be carried
  over. [I]

## 7. API reference

**As before, with one simplification.**

- `wit-bindgen markdown` ignores version gates and knows nothing of capabilities. A small own generator reads the WIT
  through `wit-parser` and prints function, text, first minor, capability, limits, fallback and default. [R for the
  first sentence, see `extension-sandbox-interface-comparison.md`; I for the rest]
- It becomes the **only** generator we own: `bindgen!` replaces the host generator the wasmi design needed. [I]
- With one frozen package per minor, "since 1.2" is computed by comparing packages. The same comparison is the CI
  check that a minor only adds, and that every new case and field has a fallback or default. [I]
- WIT has no field for fallbacks or capabilities. They need a fixed form in the doc comments or a small table beside
  the WIT; the table is safer to parse. [I]

## 8. Differences in 52.0.1

| Topic | 48.0.12 | 52.0.1 |
|---|---|---|
| Support | until about August 2028 | two months |
| Tiers, fuzzing | components tier 1, Pulley tier 2 | the same |
| Pulley | must be selected as target on hosts with a native backend | additionally **no longer enabled implicitly**; must be switched on ([RELEASES.md](https://github.com/bytecodealliance/wasmtime/blob/f2806c6e85233af950703a0b7df4a804458563ed/RELEASES.md)) |
| WIT `map` | off by default | on by default; do not use it in our WIT |
| Re-entry from the host | refused with async on, allowed without | allowed |
| Unknown imports | trap stubs | also stubs returning default values, no use to us; the shadowing issue is still open |
| Canonical interface names | no setting | setting exists |
| Fuel | – | bulk operations are charged differently since 49, more `Val` allocations since 50 |

[R, except the support dates, which are I.] Two consequences [I]: fuel amounts are not a stable unit, so limits must
not be promised to authors as numbers; and author tools move on (WASI 0.3, async, `map`) while the app stays at 48.
The development kit must pin versions of the author tools and check that their output loads in 48.

## Needs a spike

1. **Two minors, one app:** `bindgen!` for 1.0 and 1.1 with a grown enum, variant and record; fallback and default;
   an old guest runs on Pulley.
2. **Import check:** own check and stubs against missing functions, foreign `wasi:` imports, async types, canonical
   names; confirm the shadowing by `define_unknown_imports_as_traps`.
3. **Build without defaults:** `component-model`, `cranelift`, `pulley`, `runtime`, `std` only. Does everything work,
   what does the binary weigh, and is C still compiled? (`build.rs` compiles `helpers.c` on hosts with a native
   backend: [build.rs L59](https://github.com/bytecodealliance/wasmtime/blob/41bebab129cd4beef397c702738ac0685c6b63d1/crates/wasmtime/build.rs#L59))
4. **Services:** A to app to B with `Val`, two stores; fuel hand-over, trap in B, re-entry guard, a resource in the
   signature.
5. **Languages:** the same small extension in Rust, JavaScript, Python, Go, C and C#: imports, size, compile time,
   start-up and speed on Pulley; own preview1 adapter for Go and C.
6. **Large snapshots:** typed against `Val` against `list<u8>` for a realistic layout on Pulley.
7. **Determinism:** identical results and fuel on Windows, Linux and macOS, x86-64 and arm64, with NaN
   canonicalisation.
8. **Script interpreter:** the chosen Python subset as a component, with the typed app functions and one `invoke`.
9. **Browser:** the component from spike 1 in jco, wcmp and wasmtime with `pulley32`.

Spikes 1 to 4 decide the interface; the rest can follow.

## Not verified

- Nothing was run. Behaviour is read from code, including the shadowing and re-entry findings.
- Speed, memory use and compile time of components on Pulley; size of Python components.
- That components from each toolchain in section 3 load in 48.0.12 with async compiled out.
- The exact import lists of Go, C# and C components from current tools.
- Whether resources can cross stores through `Val`; assumed impossible.
- How far Pulley and components are fuzzed *together*.
- Whether wasmtime 48 builds for the browser; the example uses 49.0.2. The `custom-fiber` and `custom-virtual-memory` features it relies on exist in 48.0.12 [R: Cargo.toml].
- Which of the 72 advisories affect a build like ours; only the four in section 1 were assessed.

## Recommendation

1. **WIT as the description, extensions as real components**, synchronous only, on wasmtime 48 LTS with Pulley.
2. **`bindgen!`** for the app's side; `Val` only for services and for stubs.
3. **Build without `component-model-async` and without `wasmtime-wasi`.** Accept clean components first.
4. **One frozen WIT package per minor, adapters in the app**, and §5.7 worded as in section 4.
5. **Own import check at install** instead of `define_unknown_imports_as_traps`; own re-entry guard, depth limit and
   fuel hand-over.
6. **`invoke`/`describe` for script interpreters only**, together with services after 1.0.
7. Avoid in our WIT: resources in services, `map`, async, streams, single-case variants.

**Strongest counter-argument.** This ties the interface to one engine and to a phase 1 proposal. The component layer
is only partly fuzzed, is the source of many recent advisories, and runs here on a tier 2 interpreter. Core modules
would use less of that code, run on any engine, and could be frozen by us for good. Against it: we would then write
the type checks and value conversion ourselves, with one user and no outside fuzzing, and lose the ready tools for
JavaScript and Python. The WIT files stay valid either way, so the way back costs the glue, not the interface; but
published extensions would have to be rebuilt.

**What would change the recommendation:** spike 1 or 3 fails; Pulley is too slow for snapshot conversion and
`list<u8>` does not help; or the owner wants the engine to be replaceable without rebuilding extensions.

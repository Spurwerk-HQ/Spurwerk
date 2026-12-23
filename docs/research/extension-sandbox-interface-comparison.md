# Interface description for the extension interface (O-10)

> **Doc type:** Historical record — research findings for
> [Sandbox technology and script language for extensions at source (O-10)](https://github.com/Spurwerk-HQ/Spurwerk/issues/226).
> Last reviewed: 2026-12-23. Overview: [extension-sandbox.md](extension-sandbox.md).

Checked: 2026-12-23. Primary sources only, read over the network. Nothing was downloaded, built or run, so every
statement about behaviour comes from documentation or source code, not from a test.

**[R]** = read at the linked source. **[I]** = inferred from what was read. **unverified** = no primary source
opened. Links are pinned to a tag or commit unless marked *(unpinned)*; issues and crates.io pages are live.

Pinned sources used most:

| Short name | Version | Commit |
|---|---|---|
| CM spec | `component-model` main, 2026-12-22 | `5a1a972d35f3583bc818577cf787ecf21f8bc0a2` |
| wasm-tools (`wit-parser`, `wit-component` 0.264.0) | v1.264.0, 2026-12-02 | `9929c14cfcaf56a0024eb43f7e41495bcda14cbc` |
| wit-bindgen | v0.64.1, 2026-12-11 | `ca4140d3b8d0c4f981be9eb01f620115446cc0bc` |
| wasmi | v2.0.6, 2026-12-11 | `73043945031ca07ab283bcad9d0d45c0c01cb4c7` |
| wasmtime | v52.0.1, 2026-12-22 | `f2806c6e85233af950703a0b7df4a804458563ed` |

## Short answer

The question holds **two decisions that can be taken separately**:

1. the **description language**: what we write by hand and generate bindings and the reference from;
2. the **wire form**: how a value crosses the sandbox boundary.

WIT can be the description with either wire form. Recommended: **WIT as the description, extensions shipped as core
modules, values passed by a small synchronous subset of the canonical ABI that we specify ourselves**, plus one
generic function with self-describing values for services and scripts. No component-capable host is needed, and
wasmi 2.0.6 has the engine functions this takes. The strongest objection: WIT types cannot grow, while §5.7
expects enum variants to be added in a minor. Details: "Recommendation".

## 1. State of the Component Model and WIT

**Standardisation**

- The Component Model is a **phase 1** proposal of the WebAssembly CG.
  [R: [proposals README](https://github.com/WebAssembly/proposals/blob/main/README.md) *(unpinned)*]
- The spec is developed through WASI previews. 0.2.0 covers types, resources and WIT; 0.3.0 adds async, streams and
  futures; 0.3.1 adds `map`; 0.3.3 adds cooperative threads. The formal specification and reference interpreter are
  still to come.
  [R: [CM README](https://github.com/WebAssembly/component-model/blob/5a1a972d35f3583bc818577cf787ecf21f8bc0a2/README.md)]
- WASI releases: 0.2.12 (2026-06-02), 0.3.0 (2026-06-11), 0.3.1 (2026-08-11), 0.3.2 (2026-10-13), 0.3.3
  (2026-12-08). [R: [WASI releases](https://github.com/WebAssembly/WASI/releases)]
- The roadmap plans 0.3.x patches every two months up to 0.3.9 in December 2027. **WASI 1.0 has no date.**
  [R: [roadmap](https://github.com/bytecodealliance/wasi.dev/blob/main/docs/roadmap.md) *(unpinned)*]

**Stability**

- Producer and consumer tools keep the features of a preview stable. That promise covers *components*, not the
  core-module form of section 3. [R for the first sentence; I for the second]
- wasmtime lists `component-model` in tier 1 although it is not phase 4, with partial fuzzing.
  [R: [stability page](https://github.com/bytecodealliance/wasmtime/blob/f2806c6e85233af950703a0b7df4a804458563ed/docs/stability-wasm-proposals.md)]
- wit-bindgen is at 0.x. Its README says most publishes raise X in 0.X.Y and may break, and that the CLI is not
  stable. It went from 0.59 in July to 0.64.1 in December 2026.
  [R: [README](https://github.com/bytecodealliance/wit-bindgen/blob/ca4140d3b8d0c4f981be9eb01f620115446cc0bc/README.md)]

**Licences**

| Item | Licence | Source |
|---|---|---|
| CM spec, WIT.md, CanonicalABI.md | Apache-2.0 only | [LICENSE](https://github.com/WebAssembly/component-model/blob/5a1a972d35f3583bc818577cf787ecf21f8bc0a2/LICENSE) [R] |
| wasm-tools, wit-parser, wit-component, wit-dylib, wasm-wave | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | [Cargo.toml](https://github.com/bytecodealliance/wasm-tools/blob/9929c14cfcaf56a0024eb43f7e41495bcda14cbc/Cargo.toml), three licence files in the root [R] |
| wit-bindgen, -core, -markdown | the same | [Cargo.toml](https://github.com/bytecodealliance/wit-bindgen/blob/ca4140d3b8d0c4f981be9eb01f620115446cc0bc/Cargo.toml), three licence files [R] |

All can be combined with GPL-3.0-or-later. Our own `.wit` files are our own work and can be `MIT OR Apache-2.0`
(ADR-0004 rule 12). Our specification should *refer* to CanonicalABI.md, not copy its text, which is Apache-2.0
only. [I]

## 2. Which hosts run components

| Host | Components? | Licence, upkeep | Judgement |
|---|---|---|---|
| wasmtime 52 | yes, reference host | Apache-2.0 WITH LLVM-exception | works; the engine question is separate |
| **wasmi 2.0.6** | **no** | MIT OR Apache-2.0 | no plan, see below |
| tinywasm 0.11.0 | no | see its repository | wants to wait for Component Model 1.0 |
| wasm_component_layer 0.1.18 | layer over a core engine | Apache-2.0; last release 2024-08, last commit 2025-03 | **effectively unmaintained, no wasmi 2** |
| wasm-bridge 0.4.0 | layer | MIT; last commit 2024-05 | dead |
| **waclay 2.0.1** | layer, with a wasmi `^2.0.0` backend | MIT OR Apache-2.0; 2026-10-26 | works on paper; 7 stars |
| **wcmp 0.1.4** | layer for wasmi `^2`, wasmtime 50 and browsers | **MPL-2.0**; created 2026-09, 0.1.4 on 2026-12-02 | very complete on paper; 3 months old, practically one author |

- **wasmi.** The tracking issue [#897](https://github.com/wasmi-labs/wasmi/issues/897) has been open since
  2024-01-16. The maintainer calls support neither planned nor ruled out, says other proposals come first
  ([2025-02-11](https://github.com/wasmi-labs/wasmi/issues/897#issuecomment-2652194440)), and doubts that an
  interpreter gains from it
  ([2025-09-20](https://github.com/wasmi-labs/wasmi/issues/1665#issuecomment-3315040028)). [R]
- **tinywasm.** The maintainer keeps canonical-ABI helpers out of the tree
  ([#62](https://github.com/explodingcamera/tinywasm/issues/62)). An open issue covers only *parsing* components to
  extract their core modules ([#80](https://github.com/explodingcamera/tinywasm/issues/80)). [R]
- **wasm_component_layer** rests on wit-parser 0.13. Open issues ask whether it is still developed and report
  missing resource trampolines ([issues](https://github.com/DouglasDwyer/wasm_component_layer/issues)). Its core
  sibling is alive: `wasm_runtime_layer` 0.7.0 (2026-03-25) with `wasmi_runtime_layer` 2.0.0 (2026-09-02) on wasmi 2.
  It abstracts *engines*, not components. [R]
- **waclay** has its own canonical ABI, resources, async and `bindgen!`, and states that its core and its wasmi
  backend forbid unsafe code
  ([repository](https://github.com/HemantKArya/waclay/tree/5594fb2a07bd3c13acc8005ffddff120d8ec9176)). Its commit
  history overlaps with that of wasm_component_layer's author. [R]
- **wcmp** mirrors wasmtime's API, including `bindgen!`. Its own notes report 2423 of 2720 conformance directives
  (89.1 %) on wasmi and 91.3 % on wasmtime
  ([conformance](https://github.com/dialog-db/wasm-component-model-polyfill/blob/v0.1.4/notes/conformance.md)). It
  depends on `wasmtime-environ` and tokio, and one contributor wrote 937 of 939 commits. Its notes on wasmi matter
  to us in any case: wasmi does not bound host-to-guest nesting itself, so wcmp caps it at 64
  ([known limits](https://github.com/dialog-db/wasm-component-model-polyfill/blob/v0.1.4/notes/known-limits.md)). [R]

**Consequence.** Shipping real components on wasmi today means depending on waclay or wcmp. Neither has the age or
the number of maintainers a security boundary needs. [I]

## 3. The middle way: WIT description, core modules

**Can a core-only host call such a module directly? Yes.**

- A guest built with wit-bindgen *is* a core module; `wasm-tools component new` only wraps it.
  [R: wit-bindgen README, "Creating a Component"]
- wit-bindgen documents the host half for exactly this case in
  [`crates/guest-rust/NATIVE.md`](https://github.com/bytecodealliance/wit-bindgen/blob/ca4140d3b8d0c4f981be9eb01f620115446cc0bc/crates/guest-rust/NATIVE.md) [R]:
  - imports are named by module and field, for example `("my:pkg/iface@1.0.0", "func")`, with `$root` for the world;
  - for arguments of an export, the host allocates through the guest's `cabi_realloc`, and the guest takes ownership;
  - after reading a result, the host calls `cabi_post_<export>` if it exists;
  - arguments of an import are only borrowed for the call; its results are allocated through `cabi_realloc`.
- The module carries its WIT world in a custom section `component-type…`. `wit_component::metadata::decode`
  recovers it
  ([metadata.rs L229](https://github.com/bytecodealliance/wasm-tools/blob/9929c14cfcaf56a0024eb43f7e41495bcda14cbc/crates/wit-component/src/metadata.rs#L229)) [R].
  The app can therefore check version, functions **and types** at install without running code. It has to: the
  engine compares only flat core signatures, so two different records can look the same to it. [I]
- wasmi 2.0.6 has the engine functions this needs: `Linker::func_new` with run-time signatures
  ([linker.rs L293](https://github.com/wasmi-labs/wasmi/blob/73043945031ca07ab283bcad9d0d45c0c01cb4c7/crates/wasmi/src/linker.rs#L293)),
  `Caller::get_export`, `get_fuel` and `set_fuel`
  ([caller.rs L36–74](https://github.com/wasmi-labs/wasmi/blob/73043945031ca07ab283bcad9d0d45c0c01cb4c7/crates/wasmi/src/func/caller.rs#L36-L74)),
  and `Module::imports`, `exports` and `custom_sections`
  ([module/mod.rs L336–463](https://github.com/wasmi-labs/wasmi/blob/73043945031ca07ab283bcad9d0d45c0c01cb4c7/crates/wasmi/src/module/mod.rs#L336-L463)). [R]
- **Warning from history.** Calling `cabi_realloc` from a host function re-enters the guest and may grow its
  memory. wasmi kept a stale memory pointer in that case and crashed with a segmentation fault; fixed in
  2.0.0-beta.3 ([#1837](https://github.com/wasmi-labs/wasmi/pull/1837)) [R]. This path belongs in our fuzz target. [I]

**What the crates offer for our own host generator**

| Building block | Where |
|---|---|
| Parsed, resolved WIT with docs and stability | `wit-parser`, `Resolve` |
| Flat signature per function; 16 flat parameters, 1 flat result | [wit-parser `abi.rs` L184–204](https://github.com/bytecodealliance/wasm-tools/blob/9929c14cfcaf56a0024eb43f7e41495bcda14cbc/crates/wit-parser/src/abi.rs#L184-L204) |
| Sizes and alignments | `wit-parser/src/sizealign.rs` |
| Instruction stream for lifting and lowering: `trait Bindgen`, `fn call` | [wit-bindgen-core `abi.rs` L735–812](https://github.com/bytecodealliance/wit-bindgen/blob/ca4140d3b8d0c4f981be9eb01f620115446cc0bc/crates/core/src/abi.rs#L735-L812) |
| One callback per type and world item: `WorldGenerator`, `InterfaceGenerator` | [wit-bindgen-core `lib.rs` L28, L165](https://github.com/bytecodealliance/wit-bindgen/blob/ca4140d3b8d0c4f981be9eb01f620115446cc0bc/crates/core/src/lib.rs#L28) |

The ABI module covers the host side as well: `GuestExport` + `LowerArgsLiftResults` is "host calls guest", and
`GuestImport` + `LiftArgsLowerResults` is "host implements an import". The code comments say so
([abi.rs L1082–1161, L1334–1345](https://github.com/bytecodealliance/wit-bindgen/blob/ca4140d3b8d0c4f981be9eb01f620115446cc0bc/crates/core/src/abi.rs#L1082-L1161)),
and Gravity uses exactly these two combinations. [R]

**Easy and hard features** (grading is [I], from
[CanonicalABI.md](https://github.com/WebAssembly/component-model/blob/5a1a972d35f3583bc818577cf787ecf21f8bc0a2/design/mvp/CanonicalABI.md))

| Grade | Features |
|---|---|
| Easy | integers, floats, bool, char, UTF-8 string, list, record, tuple, enum, flags, option, result, variant: memory layout plus `cabi_realloc` and post-return |
| Medium | resources: a handle table per instance, own and borrow, drop, destructors |
| Hard | async, streams, futures, threads: task state, waitables, stack switching |

The interface needs only the easy group: snapshots are immutable, instances hold no lasting state, and objects have
stable IDs that can cross as plain values (08 §5.2, §5.3). [I]

**Determinism.** Lifting turns every NaN into the canonical one. Lowering may scramble NaN bits, except under the
deterministic profile (CanonicalABI.md L2185–2213, L2516–2559) [R]. Our host must canonicalise in both directions. [I]

**The risk.** The core-module form is **not a finished standard**:

- The build-target document is an open pull request since 2024-07-17
  ([#378](https://github.com/WebAssembly/component-model/pull/378)). Its author wrote in January 2026 that it is only
  partly implemented and that the `cm32p2` names might be skipped for a later scheme
  ([comment](https://github.com/WebAssembly/component-model/pull/378#issuecomment-3820503710)). wit-parser carries
  both the old names and `cm32p2`. [R]
- "Lazy lowering" ([#383](https://github.com/WebAssembly/component-model/issues/383), open) would replace
  `cabi_realloc` before 1.0. The issue proposes an opt-in at first and an automatic conversion of old components. [R]
- So we would have to write down our subset (names, layout, ownership) in `docs/spec/` as our own version 1 and pin
  the generators to releases that produce it. Upstream changes then reach us only when we move the pin. [I]

**Prior art**

| Project | What it does | Lesson |
|---|---|---|
| [Arcjet Gravity](https://github.com/arcjet/gravity/tree/44d0257d463a064e53210af8b0235ff513f03388) (Apache-2.0, 0.1.0, 2026-12-15) | WIT to a **Go host on wazero**, a core-only engine; reads core modules with the WIT section; uses `wit-bindgen-core::abi::call` ([exports.rs L84](https://github.com/arcjet/gravity/blob/44d0257d463a064e53210af8b0235ff513f03388/cmd/gravity/src/codegen/exports.rs#L84), [imports.rs L595](https://github.com/arcjet/gravity/blob/44d0257d463a064e53210af8b0235ff513f03388/cmd/gravity/src/codegen/imports.rs#L595)) | **the middle way exists**, but early: tuples, flags, resources and async are `todo!` in `func.rs` |
| [Wasmer WAI](https://github.com/wasmerio/wai) (last push 2023-11) | fork of early wit-bindgen, core modules, canonical ABI | a fork of the *language* gets left behind |
| [Zed](https://github.com/zed-industries/zed/blob/0608a2c2d00fdc5b049faad7978c93bb22b8d0af/crates/extension_host/src/wasm_host/wit.rs#L93-L196) | WIT and components on wasmtime; one frozen WIT directory and host module per version, `since_v0.0.1` to `since_v0.8.0` | versioning works through **frozen copies and adapters**, not growing types |
| [Typst](https://github.com/typst/typst/blob/172df910adba27499c471d187b2b4461ea109828/crates/typst-library/src/foundations/plugin.rs) | wasmi, bytes in and out, no description | proves wasmi for plugins; no interface to speak of |
| [Zellij](https://github.com/zellij-org/zellij/tree/f9f665b2fd9246c91a6071ac755ba2aca4de28fe) 0.47 | wasmi 1.1, Protobuf messages through **one** import | hand-written filters (`released_contract.rs`) for values old plugins cannot decode: serialisation does not solve new enum values |
| [proxy-wasm](https://github.com/proxy-wasm/spec/tree/bf6919b429b2710dba581110a30a4639aa69fcda) | hand-specified core ABI | has a host-feature query, a precedent for "does this function exist?" |
| [Fastly Viceroy](https://github.com/fastly/Viceroy/tree/37aca793446b1a1cc572a66118e75577b4d61406/wasm_abi) | holds witx and WIT side by side | witx is the predecessor; its crate was last released in 2021 |
| Lapce | wasmtime with JSON-RPC-style messages | details unverified |
| Extism | bytes in and out, see section 5 | |

## 4. Guest languages

"Core-only, no WASI" means: works in a sandbox without clock, files and random, on a host without components.

| Language | Generator | Maturity as stated | Core-only, no WASI |
|---|---|---|---|
| **Rust** | wit-bindgen | main target | **yes**: `wasm32-unknown-unknown`; Gravity's examples are built this way [R] |
| **MoonBit** | wit-bindgen | README warns of breaking changes and an evolving language | **yes**: the documented flow builds a plain core module and wraps it afterwards [R] |
| **C, C++** | wit-bindgen (C++17 or newer) | in the repository | **likely**: the generated C includes `<stdlib.h>` ([lib.rs L362](https://github.com/bytecodealliance/wit-bindgen/blob/ca4140d3b8d0c4f981be9eb01f620115446cc0bc/crates/c/src/lib.rs#L362)) and exports a weak `cabi_realloc`; the docs use the WASI SDK. Whether the result imports WASI depends on the libc functions used. [I, spike] |
| Zig | through the C bindings | none of its own | likely, as C [I] |
| D | wit-bindgen `crates/d` | in the repository | unverified |
| **Go** | wit-bindgen, [componentize-go](https://github.com/bytecodealliance/componentize-go) | active | **only with stubs**: builds for `wasip1`, so the runtime imports WASI [R]; async needs a patched Go |
| TinyGo | separate WIT generator, README says no longer maintained | | has a `wasm-unknown` target without WASI; combining it with wit-bindgen's Go output is unverified |
| **C#** | wit-bindgen, [componentize-dotnet](https://github.com/bytecodealliance/componentize-dotnet) | states that all underlying technologies are under heavy development | **only with stubs**: `wasi-wasm` target [R] |
| **JavaScript** | [ComponentizeJS](https://github.com/bytecodealliance/ComponentizeJS), [componentize-qjs](https://github.com/andreiltd/componentize-qjs) | experimental; the second is one developer's project | **no**: output is a component; ComponentizeJS embeds an engine of about 8 MB |
| **Python** | [componentize-py](https://github.com/bytecodealliance/componentize-py) | active | **no**: a component of several linked modules; `--stub-wasi` removes WASI, not the component |
| Dart | pub packages | experimental, recent Dart and Wasmtime | no |
| Java | the TeaVM generator was removed | | no |

- `wasi-stub` of the Typst community replaces the WASI imports of a core module with no-op functions
  ([source](https://github.com/typst-community/wasm-minimal-protocol/tree/d1626031077bda4d32c04aadc8d4ddafad213bd5/crates/wasi-stub)) [R].
  It makes Go and C# plausible, not proven. [I]
- **The gap is JavaScript and Python**, the languages most hobby authors know. No option here closes it cheaply:
  byte-based SDKs also embed an interpreter in every module. §5.5 (one interpreter extension, small scripts) is the
  better answer, whatever the interface description. [I]

## 5. Alternatives

### (a) Serialised messages over a tiny fixed core ABI

The host needs four or five functions once, and all structure sits in the messages.

| Schema | Tooling | Growing | Determinism | Licence |
|---|---|---|---|---|
| **Protobuf** | protoc for 11 languages; pure Rust: prost 0.14.6 with protox 0.10.0 | fields can be added, unknown fields are kept ([proto3 guide](https://protobuf.dev/programming-guides/proto3/)); new enum values are safe on the wire, handling differs by language | [output is explicitly not canonical](https://protobuf.dev/programming-guides/serialization-not-canonical/) | prost Apache-2.0, protox MIT OR Apache-2.0 |
| **FlatBuffers** | 15 languages; `flatc` is C++; planus 1.3.0 is pure Rust | new table fields at the end or with `id` ([evolution](https://github.com/google/flatbuffers/blob/0eece1ac88cc05b524632552654a9c007227f90b/docs/source/evolution.md)) | unverified | Apache-2.0; planus MIT OR Apache-2.0 |
| **Cap'n Proto** | the compiler is C++ | fields, enumerants, methods and defaulted parameters can be added ([rules](https://capnproto.org/language.html)); **the best fit to §5.7 on paper** | has a canonical form, details unverified | Rust crates MIT |
| **CBOR + CDDL** | ciborium, minicbor, `cddl` 0.10.7; **no established generator for several languages found** | maps grow freely; CDDL has extension points ([RFC 8610](https://www.rfc-editor.org/rfc/rfc8610) §3.9) | **defined**: [RFC 8949](https://www.rfc-editor.org/rfc/rfc8949.txt) §4.2.1 | mostly MIT or Apache-2.0; minicbor is BlueOak-1.0.0, to check against GPL |
| **JSON Schema** | widest support; schemars, typify | optional properties | canonical JSON needs a further rule | MIT, Apache-2.0 |

- typify's own README says JSON Schema is made for validation and suits translation into types badly
  ([README](https://github.com/oxidecomputer/typify/blob/main/README.md) *(unpinned)*). [R]
- None of the message schemas describes the *functions* fully: Protobuf and Cap'n Proto have services or interfaces,
  the others do not. Capabilities, optional functions and the link to a wasm export are our own convention in every
  case. [I]
- Cost: every call encodes and decodes inside an interpreted guest, and every guest carries a codec. For large
  snapshots that could outweigh the canonical ABI's copying; it could also be the other way round. **Needs a spike.** [I]

**Extism and XTP**

- Extism 1.42.0 (BSD-3-Clause) is this pattern with SDKs for about a dozen languages. Its runtime is **hard-wired to
  wasmtime** ([Cargo.toml](https://github.com/extism/extism/blob/v1.42.0/runtime/Cargo.toml)) and brings an HTTP
  client by default. It is not usable with wasmi, but its design can be copied. [R]
- XTP bindgen (BSD-3-Clause) uses its own OpenAPI-like language; the main repository's last commit is from
  2025-02-12 ([repository](https://github.com/dylibso/xtp-bindgen/tree/237aa107946d54349545ce04f9f4b71c87d07c8d)).
  Its documentation shows no unions or maps, and enums are strings only. Not a base for ten years. [R; judgement I]

### (b) TypeSpec, Smithy

Both are maintained: TypeSpec (MIT) with a Node toolchain and emitters for OpenAPI, JSON Schema, Protobuf and HTTP
clients ([packages](https://github.com/microsoft/typespec/tree/079ec04c1fb44e957f4c77c93f106b02d2dec97a/packages)),
Smithy (Apache-2.0) with a JVM toolchain
([README](https://github.com/smithy-lang/smithy/blob/3109c8e7815d26375dc8f123afc6edff31f8defc/README.md)). Both
describe network services. Neither lists a WebAssembly emitter there, so we would write all bindings ourselves.
They may interest the later integration API (O-33), not this interface. [R for the facts, I for the judgement]

### (c) Typst's wasm-minimal-protocol

Two imports, byte buffers, exports returning 0 or 1; public-domain licence (Unlicense text)
([repository](https://github.com/typst-community/wasm-minimal-protocol/tree/d1626031077bda4d32c04aadc8d4ddafad213bd5)).
Works with wasmi and six guest languages in its examples. It has **no description of the content**, so it answers
only the wire half of the question. [R]

### (d) Our own description language

Full control over fallbacks, optional functions and capabilities. The price is a parser, an editor mode, a
documentation tool and *every* language generator, and nobody outside knows it. WAI and XTP show how such a language
ages. Not recommended. [I]

### (e) WIT as description, serialised messages as wire form

An existing example is [witforge](https://crates.io/crates/witforge) 0.12.2 (Apache-2.0 OR MIT). It takes a
hand-written WIT subset and generates plain types, adapters between adjacent versions, Protobuf schemas with locked
field numbers, JSON Schema, a Markdown reference and compatibility reports for Rust, TypeScript, Python, Go, Java and
C#. It is limited to synchronous, value-only contracts, which is our case. It was first published on 2026-11-01 by a
single vendor outside GitHub. [R: crates.io page]

**Too young to depend on**, but it shows that choosing WIT does not lock the wire form, and its version adapters and
lock file are worth copying as ideas. [I]

### Comparison

Judged for: wasmi, several languages, §5.7, §5.4 and §5.5. Ratings are [I].

| | WIT + components | **WIT + core modules** | WIT + messages | Protobuf + tiny ABI | CBOR/CDDL + tiny ABI | Own language |
|---|---|---|---|---|---|---|
| Runs on wasmi 2 | only through waclay or wcmp | **yes** | yes | yes | yes | yes |
| Host work | small, but a young dependency | medium: own generator | medium | **small** | small | large |
| Guest bindings ready today | most languages | Rust, MoonBit, C/C++; Go, C# with stubs | types only | **many languages**, but function glue is ours | few | none |
| Typed functions, not only messages | yes | **yes** | yes | partly | no | yes |
| Adding a function | yes | **yes** | yes | yes | yes | yes |
| Adding a record field | no | **no** | through adapters | **yes** | **yes** | as designed |
| Adding an enum value with fallback | no | by our rule | by our rule | on the wire yes, meaning by our rule | by our rule | yes |
| Generic calls for scripts | host API | extra function | easy | possible with descriptors | **easy** | as designed |
| Deterministic bytes | yes, with canonical NaN | yes, with canonical NaN | depends | no | **yes** | as designed |
| Path to the wider ecosystem | is it | **`component new` wraps the same module** | partly | none | none | none |
| Main risk | phase 1, single-author hosts | unfinished core-module convention | own glue, more parts | untyped edges, codec in every guest | thin tooling | lifetime cost |

## 6. Versioning against 08 §5.7

**What WIT gives** ([WIT.md L1148–1298](https://github.com/WebAssembly/component-model/blob/5a1a972d35f3583bc818577cf787ecf21f8bc0a2/design/mvp/WIT.md#L1148-L1298)) [R]

- Packages carry an optional semantic version. Items carry `@since(version = …)`, `@unstable(feature = …)` and
  `@deprecated(version = …)`. Once an item is `@since`, it must not change incompatibly.

**What may change**

| Change in a minor | Compatible for existing guests? |
|---|---|
| New interface or function the app offers | **yes** [R: `wit-component` [semver_check.rs L10–17](https://github.com/bytecodealliance/wasm-tools/blob/9929c14cfcaf56a0024eb43f7e41495bcda14cbc/crates/wit-component/src/semver_check.rs#L10-L17)] |
| New function the extension *must* export | no |
| New function the extension *may* export | not expressible in WIT; possible on our host, which simply looks at the exports [I] |
| New record field or function parameter | **no**: types are compared structurally [R] |
| New variant or enum case | **no**: WIT.md L1298 calls it a breaking change until subtyping is relaxed [R] |

- Growing types are only discussed: [#454](https://github.com/WebAssembly/component-model/issues/454), open since
  2025-02. [R]

**This contradicts §5.7 in one point.** §5.7 lets a minor add "enum variants with a defined fallback"; WIT does not.
Three rules close the gap [I]:

1. **Enums without payload may grow.** Appending a case leaves the memory layout unchanged up to 256 cases. The app
   reads the guest's minor and sends the declared fallback for a case the guest does not know. The fallback has to be
   written down by us, for example as a structured doc comment that our generator checks, because WIT has no
   attribute for it.
2. **Variants with payload and records never change.** A new case can change size, alignment and flat signature even
   if it is never sent. A change is a new type used by a new function.
3. **Data that must grow** (facet values, article properties) crosses as a list of keyed values, not as a record.

A CI check has to compare each new minor with the released WIT files. `wit-component`'s `semver_check` is a start, but
it would reject rule 1. [I]

**Optional functions**

- *Component Model:* [#775](https://github.com/WebAssembly/component-model/pull/775) proposes optional imports and
  exports with a presence test. It was opened on 2026-12-01, revised on 2026-12-22, and waits for an experimental
  implementation. A tool convention, `[is-available]name`, is described in
  [#555](https://github.com/WebAssembly/component-model/issues/555). wasmtime has no optional imports; it can define
  unknown imports as traps
  ([linker.rs L364](https://github.com/bytecodealliance/wasmtime/blob/f2806c6e85233af950703a0b7df4a804458563ed/crates/wasmtime/src/runtime/component/linker.rs#L364)). [R]
- *Core-only host:* easier, because we own the linking. The app reads the module's imports before instantiation.
  It links a trapping stub for a function that a *later minor of a supported major* defines, refuses anything else,
  and offers one query function "is this function present?". One build then works with several minors, as §5.7
  asks. [I]
- wasmtime matches import versions compatibly in both directions
  ([names.rs L10–53](https://github.com/bytecodealliance/wasmtime/blob/f2806c6e85233af950703a0b7df4a804458563ed/crates/environ/src/component/names.rs#L10-L53)) [R].
  Our host should use the same rule. [I]
- "Current major plus the previous one" fits WIT well: two frozen packages and two generated host modules, as Zed
  does. [I]

**Judgement.** WIT covers "add functions", "refuse unsupported majors" and "several majors at once" well, "optional
functions" with a small rule of ours, and growing data types badly. Protobuf and Cap'n Proto are clearly better at
the last point. Zellij shows that they do not solve the *meaning* of an unknown value either.

## 7. API reference from WIT

- `wit-bindgen markdown` writes Markdown and HTML from doc comments
  ([crates/markdown](https://github.com/bytecodealliance/wit-bindgen/blob/ca4140d3b8d0c4f981be9eb01f620115446cc0bc/crates/markdown/src/lib.rs)).
  It **ignores the version gates**: `since`, `unstable` and `deprecated` do not occur in its source. [R]
- `wasm-tools component wit --json` prints the resolved document as JSON, and `wit-parser` exposes docs and
  stability. [R]
- `wkg` handles registries and WIT dependencies; its README names no reference generator. No other established tool
  was found. [R; the search was not exhaustive]
- Our reference has to show capability, minor version, fallback and limits per function. That needs a generator of
  our own over `wit-parser`, sharing its input with the host generator; small compared with that one. [I]

## 8. Browser build

- No browser runs components natively. [R: wcmp README]
- **jco** (Apache-2.0 WITH LLVM-exception, v1.44.0, 2026-12-18) transpiles a component into JavaScript and core
  modules, normally at build time ([repository](https://github.com/bytecodealliance/jco)). Extensions installed by
  the user would need transpiling inside the running app, or wcmp's browser backend. [R; second sentence I]
- **A core-only ABI needs much less** [I]:
  - *wasmi compiled to WebAssembly:* the same host code, limits, fuel and results as on the desktop; slower.
  - *the browser's own engine:* a small adapter to read and write memory, call exports and `cabi_realloc`, and link
    imports. The generated lifting code stays the same if it is written against a small engine trait.
    `wasm_runtime_layer` shows such a trait.
- wcmp's notes list traps of the second way: the JavaScript API can change NaN bits, engines word traps differently,
  and Chromium refuses synchronous compilation above 8 MB on the main thread
  ([known limits](https://github.com/dialog-db/wasm-component-model-polyfill/blob/v0.1.4/notes/known-limits.md)) [R].
  The browser's engine offers no fuel, so "same limits" (§6) points to wasmi in the browser. [I]

## 9. Calls between extensions and user scripts

**Services (§5.4).** In every option the call runs guest A → app → guest B, with A still on the stack. The app
checks both grants, copies the values and charges fuel. Consequences [I]:

- each instance has its own store and fuel; the app must pass a budget on and cap the nesting depth, since wasmi does
  not bound it (section 2);
- a service interface is *defined by an extension*, so the app has no generated bindings for it. The app needs a
  **dynamic** path. With WIT, it lifts from A and lowers into B by walking the types that `wit-parser` decoded from
  B's published WIT. With self-describing messages, it passes bytes on.

**Scripts (§5.5).** Can an interpreter reach an interface generically at run time?

- **Not through WIT alone.** Types are static, and recursive types are forbidden
  ([WIT.md L2079](https://github.com/WebAssembly/component-model/blob/5a1a972d35f3583bc818577cf787ecf21f8bc0a2/design/mvp/WIT.md#L2079)),
  so a JSON-like value cannot even be declared; [#56](https://github.com/WebAssembly/component-model/issues/56) has
  been open since 2022. [R]
- `wit-dylib` maps any WIT world to one generic C interface, so an interpreter need not know the world. It is linked
  per world **at build time** and yields a component
  ([README](https://github.com/bytecodealliance/wasm-tools/blob/9929c14cfcaf56a0024eb43f7e41495bcda14cbc/crates/wit-dylib/README.md)) [R].
  That does not help an interpreter shipped once. [I]
- **It is needed only in part.** The app's own interface is known when the interpreter extension is built: its
  generated bindings can be exposed to scripts, and a new minor means a new interpreter build. Only services of
  other extensions are unknown then. [I]
- **Remedy: one reflective function in the WIT**, roughly
  `invoke(service: string, function: string, arguments: list<u8>) -> result<list<u8>, call-error>`, plus `describe`,
  which returns the service's description. The bytes are CBOR in RFC 8949's deterministic encoding, or JSON. Both
  grants are checked as for any call. This also gives the later integration API (JSON over WebSocket, 08 §12) one
  shared value mapping. [I]

| Option | Services | Scripts |
|---|---|---|
| WIT + components | dynamic values in the host API of wasmtime, waclay and wcmp | same gap, same remedy |
| WIT + core modules | our own dynamic lifter, or `invoke` only | `invoke` |
| Messages (CBOR, JSON) | bytes passed on | **no extra mechanism** |
| Protobuf | descriptors needed | descriptors needed |

If services (stage 2) use only `invoke` with self-describing values, the dynamic lifter is not needed at all; the
price is untyped service calls unless the kit generates wrappers. **The cheaper start.** [I]

## 10. Needs a spike

1. **Own host generator:** size and effort for the easy group on wasmi 2.0.6, using `wit-bindgen-core::abi`. Pass
   criterion: one importer and one check rule run end to end.
2. **Speed:** a snapshot of a large layout through the canonical ABI versus one CBOR or Protobuf buffer, measured
   *inside the interpreter*, including `cabi_realloc` calls for nested lists.
3. **Guests without WASI:** the same extension in Rust, C, MoonBit, and Go or C# with stubs; which imports remain,
   module size, start-up time.
4. **Version checks:** an old guest on a newer app and the reverse; missing function with stub and query; new enum
   case with fallback; `component-type` section missing, broken or lying.
5. **Nested calls:** A → app → B with separate stores, fuel passed on, depth cap, cancellation in the middle.
6. **Re-entry:** `cabi_realloc` that grows memory, traps, returns bad pointers or calls an import; as the seed of the
   host-interface fuzz target.
7. **Scripts:** the chosen script language calls `invoke` and `describe`.
8. **Browser:** wasmi inside WebAssembly versus the browser engine; same results, same NaN bits?
9. **Optional comparison:** the same guest wrapped with `wasm-tools component new` on waclay or wcmp, to test that the
   exit path is real.

## Not verified

- Every performance statement; no measurement was made.
- That C, C++ or Zig guests come out free of WASI imports in practice; that stubbed Go or C# modules work.
- TinyGo's `wasm-unknown` target with wit-bindgen's Go output; D without WASI.
- The self-reported conformance and safety claims of waclay and wcmp; their code was not audited.
- Whether submilli-wasm, a pure-Rust engine first seen in December 2026, supports components.
- Lapce's plugin protocol in detail; Cap'n Proto's canonical form; FlatBuffers determinism.
- Whether BlueOak-1.0.0 (minicbor) can be combined with GPL-3.0-or-later.
- TypeSpec and Smithy beyond their READMEs and package lists.
- witforge beyond its crates.io page.
- That none of the crates needed brings native code or build-time downloads (the check of 04 §11). `wit-parser`'s and
  `wit-component`'s direct dependencies look like pure Rust; the full tree was not read.

## Recommendation

**Write the extension interface in WIT. Ship extensions as core modules. Specify the boundary as our own small,
frozen, synchronous subset of the canonical ABI.** In detail:

1. **Types:** integers, floats, bool, char, UTF-8 string, list, record, tuple, option, result, enum, flags, variant.
   No resources, async, streams or threads in 1.0; object IDs cross as plain values.
2. **Specification:** `docs/spec/` holds the WIT package and a page defining names, layout, ownership,
   post-return, NaN handling and limits, under `MIT OR Apache-2.0`. It refers to a pinned CanonicalABI.md.
3. **Host bindings** come from our own generator over pinned `wit-parser` and `wit-bindgen-core`, against a small
   engine trait, so wasmi, wasmtime or a browser engine can sit below it.
4. **Install check** reads the `component-type` section and compares names, types and version with the supported
   packages. Both parsers count as parsers of untrusted input.
5. **Growth:** the three rules and the "is it present?" function of section 6; a frozen WIT copy per released minor.
   §5.7 needs a sentence saying that only enums *without payload* get new variants.
6. **Scripts and services:** one `invoke` and one `describe` function with self-describing values.
7. **Reference** from the same `wit-parser` data, by a small generator of our own.

**Why this one**

- It is the only option that has typed functions, ready guest generators for several languages *and* runs on wasmi
  without a component host.
- The same module can be wrapped into a real component later, so a change of engine or a finished standard does not
  strand extensions. [I, spike 9]
- Gravity shows that a host generator for a core-only engine can be built from these crates.

**Strongest counter-argument.** We would tie a contract meant to last many years to a **phase 1 proposal's
core-module convention that its own authors have not finished** (#378) and may change before 1.0 (#383), through
tools at 0.x that break every few weeks. In exchange we get types that cannot grow, against a requirement that asks
for growth, and must still add a second, self-describing path for scripts. Messages in Protobuf or CBOR over five
fixed functions would need less host code, add fields freely, serve scripts without extra work, and are what the two
wasmi users found here (Typst, Zellij) actually ship.

**Why it does not win, narrowly.** Our ABI subset is frozen by *our* specification, so upstream changes cost us a
pinned generator, not broken extensions. The message route moves the work rather than removing it: function glue for
every guest language, a codec in every guest and a convention for errors, optional functions and capabilities would
all be ours.

**What would change the recommendation**

- Spike 1 shows the host generator is much larger than a hand-written message layer, or spike 2 shows the canonical
  ABI to be clearly slower: keep WIT as the description and switch the **wire form** to messages (option 5e).
- wasmtime becomes the engine: ship real components; the WIT stays the same.
- waclay or wcmp gains several maintainers and an audit: reconsider components on wasmi.

In all three cases the WIT file survives. That is the main reason to decide the description now and to let the wire
form be confirmed by the spike.

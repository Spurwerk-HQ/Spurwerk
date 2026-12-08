# Fuzzing on a stable toolchain (O-15)

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/9; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Which fuzzing toolchains work for Rust on a stable toolchain (for example afl.rs, LibAFL-based tools, bolero, honggfuzz-rs), what does cargo-fuzz need nightly for, how does each run on GitHub Actions on Linux, Windows and macOS, and which per-pull-request and daily durations do comparable Rust projects use?

## Answer

- **cargo-fuzz itself does not need nightly. Its sanitizers do.** cargo-fuzz 0.13.2 always adds `-Cpasses=sancov-module`, `-Cllvm-args=-sanitizer-coverage-*`, `--cfg fuzzing` and `-Cdebug-assertions`.
  - Stable rustc accepts all of these. `passes` and `llvm-args` sit outside rustc's CLI stability guarantee.
  - Nightly is needed for:
    - `-Zsanitizer=<name>`, because the default `--sanitizer` is `address`;
    - `-Zbuild-std`, only with `--build-std`, `--careful` or `-s memory`;
    - the extra `-Z` checks of `--careful`.
  - With `-s none`, cargo-fuzz builds on stable on x86-64 Linux. ruff does this in CI on its pinned stable 1.100.0, and bolero documents stable runs with `--sanitizer NONE`.
  - ruff's README says Apple Silicon needs nightly and a sanitizer. A cargo-fuzz Windows pull request reported link failures with `-s none` on Windows.
- **A possible stable route to ASan (lead, untested).** Stable 1.100.1 ships the standard library for the Tier 2 target `x86_64-unknown-linux-gnuasan`, which turns AddressSanitizer on by default.
  - No source found uses it with cargo-fuzz. Try it in M0.
  - Stabilisation of `-Csanitizer` (rust-lang/rust#123617) is still open, with merge conflicts since 2026-05-24.
- **`RUSTC_BOOTSTRAP=1` on stable** is how rustls and uutils run cargo-fuzz with ASan. The Rust project "strongly discourage[s]" this, and says it opts out of stable's compatibility guarantee. It is nightly by another name.
- **Every coverage-guided engine compiles native code:**
  - libfuzzer-sys compiles libFuzzer C++ (NCSA licence);
  - afl.rs builds AFL++ C with `make`;
  - honggfuzz-rs builds honggfuzz C with `make` against system libraries;
  - LibAFL needs clang.
  
  Only coverage-less property-style runs are pure Rust: bolero's plain `cargo test` mode, proptest and arbtest. Whichever engine is chosen needs a native-code register row (04 §11), as a dev/CI-only tool.
- **Platforms.** Linux x86-64 is the only platform that every engine supports, and the only one on which any surveyed project fuzzes in CI.
  - Windows: cargo-fuzz's README says "not Windows", and its Windows-support PR was closed unmerged on 2026-05-31. honggfuzz-rs refuses Windows, and afl.rs does not list it.
  - macOS: the cargo-fuzz and afl.rs books list it, but no surveyed project fuzzes on macOS runners.
- **OSS-Fuzz and ClusterFuzzLite.** Rust works only through cargo-fuzz on a nightly in their Docker image, with libFuzzer and ASan only.
  - OSS-Fuzz requires "a significant user base and/or [being] critical to the global IT infrastructure".
  - ClusterFuzzLite's GitHub Actions defaults: 600 s per PR, 3600 s batch runs every 6 h, and a daily prune.
- **Durations in practice (per PR):**
  - 10 s per target: rustls smoke test;
  - 60 s per affected target: uutils;
  - 120–600 s in total via CIFuzz: image-png 120, rustls 150, gitoxide and quick-xml 600;
  - 600 s per target: zip2, with AFL.
- **Durations in practice (scheduled):** zip2 runs 7200 s per target daily. The OSS-Fuzz projects rely on continuous fuzzing there. Six projects only compile their fuzz targets in CI: tokio, serde_json, wasmtime, wasm-tools, image and regalloc2.
- **Nightly can be confined to the fuzz job.** rustup gives `cargo +<toolchain>` and `RUSTUP_TOOLCHAIN` precedence over `rust-toolchain.toml`. tokio, wasm-tools and wasmtime pin a dated nightly in that job only.
- **Options for the O-15 ADR:**
  - (a) cargo-fuzz `-s none` on stable, on `ubuntu-latest`: no exception, no ASan;
  - (b) (a) plus an M0 trial of the `gnuasan` target;
  - (c) a dated nightly in the fuzz job only, as a registered exception, with full ASan;
  - (d) `RUSTC_BOOTSTRAP`, which the Rust project discourages.

  ASan matters most for the C code in the Project reader (`libzstd`, ADR-0005). The project forbids `unsafe_code` in its own crates.

| Tool | Version (crates.io, 2026-12-08) | Stable? | Native code | Linux / Windows / macOS on Actions | Licence |
|---|---|---|---|---|---|
| cargo-fuzz + libfuzzer-sys | 0.13.2 (2026-06-09) + 0.4.13 (2026-06-04) | Yes with `-s none` (x86-64 Linux, shown by ruff). ASan, `--build-std` and `--careful` need nightly. | libFuzzer C++ built by `cc` (C++ compiler needed) | Yes (cargo-fuzz CI: ubuntu, nightly) / No per README, Windows PR closed unmerged / Book says yes; `-s none` reported not to work on Apple Silicon | cargo-fuzz MIT OR Apache-2.0; libfuzzer-sys (MIT OR Apache-2.0) AND NCSA |
| afl.rs (`cargo-afl`, `afl`) | 0.19.2 (2026-12-05), AFL++ 5.03c | Yes without plugins. CMPLOG/LLVM plugins need nightly (`-Z llvm-plugins`). | AFL++ C from the bundled submodule, built with `make` by `cargo afl config --build` | Yes (book: x86-64; aarch64 build fixed in 0.19.1) / Not listed / x86-64 and arm64 per book | Apache-2.0 |
| LibAFL; libafl_libfuzzer | 0.16.1 (2026-08-11), MSRV 1.93.1 | LibAFL targets stable, but needs clang. libafl_libfuzzer needs nightly. | clang/LLVM 15–18.1.3 required | LibAFL: Linux, Windows, macOS. libafl_libfuzzer: Linux and macOS; Windows only standalone. | MIT OR Apache-2.0 |
| cargo-libafl | 0.1.8 (2022-03-07) | Nightly | via LibAFL | Superseded by libafl_libfuzzer | MIT OR Apache-2.0 |
| bolero (`cargo-bolero`) | 0.13.7 (2026-10-03), MSRV 1.68 | Yes: the `cargo test` mode, and engines with `--sanitizer NONE`. Sanitizers switch to nightly. | Plain `cargo test` mode: none. Engines compile libFuzzer, AFL or honggfuzz C. | Platforms not stated; follows the chosen engine | MIT |
| honggfuzz-rs | 0.5.63 (2026-11-22), MSRV 1.85 | Yes ("stable, beta, nightly") | honggfuzz C via `make`; needs libbfd, libunwind, liblzma and BlocksRuntime headers | Yes / Refused by `build.rs` (WSL only) / Listed | MIT/Apache-2.0/Unlicense/WTFPL (crate) |
| proptest / arbtest (+ `arbitrary`) | 1.12.0 / 0.3.2 / 1.5.0 | Yes | None | All | MIT OR Apache-2.0 |
| ClusterFuzzLite, OSS-Fuzz (CIFuzz) | Actions `@v1` / `@master` | Nightly in the `base-builder-rust` image | libFuzzer + ASan | Linux runners (Docker image) | n/a |

## Findings

Every source in this section was read on 2026-12-08 (checked 2026-12-08). The version named by the source is given inline, and the Sources section repeats each with the date.

### 1. cargo-fuzz and libfuzzer-sys: what needs nightly

- **Versions and licences.** cargo-fuzz 0.13.2 is the latest, published 2026-06-09, under MIT OR Apache-2.0 ([crates.io API](https://crates.io/api/v1/crates/cargo-fuzz)). libfuzzer-sys 0.4.13 was published 2026-06-04 under `(MIT OR Apache-2.0) AND NCSA` ([crates.io API](https://crates.io/api/v1/crates/libfuzzer-sys)). The README says the files in `libfuzzer/` are NCSA and everything else is Apache-2.0/MIT ([libfuzzer README](https://github.com/rust-fuzz/libfuzzer)).
- **What the projects themselves state:**
  - The cargo-fuzz README: "This also needs a nightly compiler since it uses some unstable command-line flags." It also says it works "only on Unix-like operating systems (not Windows)" ([README](https://github.com/rust-fuzz/cargo-fuzz)).
  - The rust-fuzz book: cargo-fuzz "requires the nightly compiler since it uses the `-Z` compiler flag to provide address sanitization". It lists "x86-64 Linux, x86-64 macOS and Apple-Silicon (aarch64) macOS, and Windows" ([book, setup](https://rust-fuzz.github.io/book/cargo-fuzz/setup.html)).
  - The two disagree on Windows. The libfuzzer-sys README says it "only works on Linux" ([libfuzzer README](https://github.com/rust-fuzz/libfuzzer)), which the book contradicts.
- **The exact flags.** `Project::cargo` in [`src/project.rs`](https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/src/project.rs) (main branch, which matches 0.13.2) builds `RUSTFLAGS`.
  - **Always added:**
    - `-Cpasses=sancov-module`;
    - `-Cllvm-args=-sanitizer-coverage-level=4`;
    - `-Cllvm-args=-sanitizer-coverage-inline-8bit-counters`;
    - `-Cllvm-args=-sanitizer-coverage-pc-table`.
  - **Added by default:**
    - `-Cllvm-args=-sanitizer-coverage-trace-compares`;
    - `--cfg fuzzing`;
    - `-Cllvm-args=-simplifycfg-branch-fold-threshold=0`;
    - `-Cdebug-assertions`, outside release builds or with `--debug-assertions`;
    - `-Ccodegen-units=1`;
    - `-Cllvm-args=-sanitizer-coverage-stack-depth`, on `-linux-` triples only;
    - `-Clink-arg=/include:main`, on `-msvc` triples.
  - **Nightly-only parts:**
    - the sanitizer flag, `-Zsanitizer=<name>`, added only when `sanitizer != None`;
    - `-Zsanitizer-memory-track-origins`, for `memory`;
    - `-Z build-std`, when `sanitizer == Memory || build_std || careful_mode`, and not for coverage;
    - `-Zextra-const-ub-checks -Zstrict-init-checks`, for `--careful`;
    - user `-Z` flags.
  - **Defaults** ([`src/options.rs`](https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/src/options.rs)): `--sanitizer` defaults to `address`, so the default build needs nightly. `--build-std` is a plain `#[arg(long)] bool`, so it is off unless passed.
  - The doc comment of `--build-std` says the option "defaults to true". That contradicts the field. ruff's stable build (§8) confirms that `-Zbuild-std` is not passed by default.
- **Stable status of the `-C` flags.** All the always-added flags are `-C` options, which stable rustc accepts. The rustc book says of `passes` and `llvm-args`: "Because this flag directly talks to LLVM, it [is] not subject to the usual stability guarantees of rustc's CLI interface" ([rustc book, codegen options](https://doc.rust-lang.org/rustc/codegen-options/index.html), stable channel).
- **Stable in practice:**
  - ruff runs `cargo fuzz build -s none` in CI on its pinned stable `1.100.0`, with no nightly and no `RUSTC_BOOTSTRAP` in that job ([ruff ci.yaml](https://raw.githubusercontent.com/astral-sh/ruff/main/.github/workflows/ci.yaml), [ruff rust-toolchain.toml](https://raw.githubusercontent.com/astral-sh/ruff/main/rust-toolchain.toml)).
  - ruff's fuzz README tells users to run `cargo fuzz run -s none …`. It adds that Apple M1 users "must use a nightly compiler and omit the `-s none` portion … as this architecture does not support fuzzing without a sanitizer" ([ruff fuzz/README.md](https://raw.githubusercontent.com/astral-sh/ruff/main/fuzz/README.md)).
- **Sanitizer stabilisation.** cargo-fuzz already contains a switch to `-Csanitizer`. `has_sanitizers_on_stable()` compares against a placeholder release of `u32::MAX`, marked "TODO: the release that stabilizes sanitizers is not currently known", so today it is always false ([`src/rustc_version.rs`](https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/src/rustc_version.rs)).
  - The stabilisation PR [rust-lang/rust#123617](https://github.com/rust-lang/rust/pull/123617) ("sanitizers: Stabilize AddressSanitizer and LeakSanitizer") is open. Bors reported merge conflicts on 2026-05-24.
  - Its target table lists `address` for aarch64/x86-64 Linux and macOS, x86_64- and i686-pc-windows-msvc, and the new `x86_64-unknown-linux-gnuasan`.
  - The project goal [rust-lang/rust-project-goals#403](https://github.com/rust-lang/rust-project-goals/issues/403) reported on 2026-08-28: "No update, still pending on rust-lang/rust#123617".
- **ASan on stable through a target.**
  - The Tier 2 target `x86_64-unknown-linux-gnuasan` is "`x86_64-unknown-linux-gnu` with AddressSanitizer enabled by default". It exists "to allow shipping ASAN-instrumented standard libraries through rustup … without requiring nightly features" ([rustc book, target page](https://doc.rust-lang.org/nightly/rustc/platform-support/x86_64-unknown-linux-gnuasan.html)).
  - Its target spec sets `default_sanitizers = SanitizerSet::ADDRESS` ([target spec](https://raw.githubusercontent.com/rust-lang/rust/main/compiler/rustc_target/src/spec/targets/x86_64_unknown_linux_gnuasan.rs)).
  - It is in the stable platform-support table ([stable platform support](https://doc.rust-lang.org/stable/rustc/platform-support.html)).
  - The stable channel manifest (date 2026-11-27, rustc 1.100.1) has `[pkg.rust-std.target.x86_64-unknown-linux-gnuasan] available = true`, as do `…-gnumsan` and `…-gnutsan` ([channel-rust-stable.toml](https://static.rust-lang.org/dist/channel-rust-stable.toml)).
  - No source was found that combines this target with cargo-fuzz. See "Not reached or uncertain".
- **`RUSTC_BOOTSTRAP`.**
  - The Unstable Book: it "tells rustc to act as if it is a nightly compiler". Also: "we strongly discourage using this feature", and "Using this feature opts you out of the normal stability/backwards compatibility guarantee of stable" ([Unstable Book, RUSTC_BOOTSTRAP](https://doc.rust-lang.org/nightly/unstable-book/compiler-environment-variables/RUSTC_BOOTSTRAP.html)).
  - cargo-fuzz's `is_nightly` treats a set `RUSTC_BOOTSTRAP` as nightly ([`src/rustc_version.rs`](https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/src/rustc_version.rs)).
  - rustls (`# cargo fuzz uses a bunch of -Z options` / `RUSTC_BOOTSTRAP: 1`) and uutils ("Emulate a nightly toolchain") use it in CI (§8).
- **Native code and its toolchain.**
  - libfuzzer-sys's [`build.rs`](https://raw.githubusercontent.com/rust-fuzz/libfuzzer/main/build.rs) compiles the libFuzzer C++ sources with the `cc` crate (`build.cpp(true)`, `build.std("c++17")`, `build.compile("libfuzzer.a")`) under the `link_libfuzzer` feature. `CUSTOM_LIBFUZZER_PATH` links a prebuilt library instead.
  - The libfuzzer-sys repository pins `nightly` in its own `rust-toolchain` file ([rust-toolchain](https://raw.githubusercontent.com/rust-fuzz/libfuzzer/main/rust-toolchain)), but `src/lib.rs` has no `#![feature]`.
  - cargo-fuzz's own CI runs only on `ubuntu-latest` with nightly ([main.yml](https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/.github/workflows/main.yml)).
- **libFuzzer upstream.** "The original authors of libFuzzer have stopped active work on it and switched to working on another fuzzing engine". It "is still fully supported in that important bugs will get fixed" ([LLVM libFuzzer docs](https://llvm.org/docs/LibFuzzer.html), LLVM 24.0.0git).
- **cargo-fuzz LibAFL engine.** `cargo fuzz init` can also write a LibAFL engine dependency (`libfuzzer-sys = { version = "0.15.3", package = "libafl_libfuzzer" }`). With the fuzzing-workspace option it writes `[workspace] members = ["."]`, a separate workspace for the fuzz crate ([`src/templates.rs`](https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/src/templates.rs)).

### 2. afl.rs (cargo-afl)

- **Versions.** `cargo-afl` and `afl` 0.19.2 were published 2026-12-05, under Apache-2.0 ([crates.io cargo-afl](https://crates.io/api/v1/crates/cargo-afl), [crates.io afl](https://crates.io/api/v1/crates/afl)). 0.19.0 upgraded to AFL++ 5.03c, and the project is active ([CHANGES.md](https://raw.githubusercontent.com/rust-fuzz/afl.rs/master/CHANGES.md)).
- **Toolchain.** `run_cargo` in [`cargo-afl/src/main.rs`](https://raw.githubusercontent.com/rust-fuzz/afl.rs/master/cargo-afl/src/main.rs) has two paths:
  - **Without AFL++ plugins:** `-C passes=sancov-module` (rustc ≥ 1.59), `-C llvm-args=-sanitizer-coverage-level=3`, `…-trace-pc-guard`, `…-prune-blocks=0` and `…-trace-compares`. All are stable `-C` options.
  - **With plugins (CMPLOG and other AFL++ passes):** it asserts a nightly compiler ("cargo-afl must be compiled with nightly for CMPLOG and other advanced AFL++ features") and adds `-Z llvm-plugins=…`.
  - **Always:** `-C debug-assertions`, `-C overflow_checks`, `-C codegen-units=1`, `-C target-cpu=native` and `--cfg fuzzing`.
- **Native code.** AFL++ is built from its C sources with `make clean install`. The source is the AFLplusplus submodule bundled in the crate; with `--update` it is a `git clone` of `https://github.com/AFLplusplus/AFLplusplus` ([`cargo-afl-common/src/config.rs`](https://raw.githubusercontent.com/rust-fuzz/afl.rs/master/cargo-afl-common/src/config.rs)).
  - The book lists "C compiler (e.g. gcc or clang)" and "make" ([book, afl setup](https://rust-fuzz.github.io/book/afl/setup.html)).
- **Network.** Every subcommand except `config` runs `curl -fs --max-time 3` against `raw.githubusercontent.com/AFLplusplus/AFLplusplus/stable/include/config.h` to warn about updates. `AFLRS_NO_UPDATE_CHECK` turns this off ([main.rs](https://raw.githubusercontent.com/rust-fuzz/afl.rs/master/cargo-afl/src/main.rs)).
- **Platforms.** "afl.rs works on x86-64 Linux, x86-64 macOS, and ARM64 macOS" ([book](https://rust-fuzz.github.io/book/afl/setup.html)). 0.19.1 fixed the build on aarch64 Linux ([CHANGES.md](https://raw.githubusercontent.com/rust-fuzz/afl.rs/master/CHANGES.md)). No source mentions Windows.
- **System setup.** `cargo afl system-config` tunes the system with sudo ([README](https://raw.githubusercontent.com/rust-fuzz/afl.rs/master/README.md)). zip2 runs it on `ubuntu-latest` (§8).

### 3. LibAFL and its Rust front ends

- **LibAFL** 0.16.1 was published 2026-08-11 under MIT OR Apache-2.0, with `rust_version` 1.93.1 ([crates.io](https://crates.io/api/v1/crates/libafl)).
  - The book: LibAFL "always targets the latest `stable` version". Clang is needed because stable Rust "still does not support features that some parts of LibAFL may need" ([LibAFL book, setup](https://aflplus.plus/libafl-book/getting_started/setup.html)).
  - README: "LibAFL runs on Windows, macOS, iOS, Linux, and Android". It needs "LLVM tools (including clang, clang++) … (newer than LLVM 15.0.0 up to LLVM 18.1.3)" ([README](https://raw.githubusercontent.com/AFLplusplus/LibAFL/main/README.md)).
  - LibAFL is a library for building a fuzzer, not a ready runner.
- **libafl_libfuzzer** 0.16.1 ([crates.io](https://crates.io/api/v1/crates/libafl_libfuzzer)) is a "libFuzzer shim which uses LibAFL with common defaults". It replaces `libfuzzer-sys` in a cargo-fuzz project.
  - Its README says to "install a recent **nightly** version of Rust". It reports "known support for Rust, C, and C++ targets on Linux and macOS", and "Windows is only supported via [usage as a standalone library]" ([crate directory README](https://github.com/AFLplusplus/LibAFL/tree/main/crates/libafl_libfuzzer)).
- **cargo-libafl** 0.1.8 (2022-03-07): "This repository is outdated. It is superseded by libafl_libfuzzer". It also says "You need a nightly compiler" ([repo](https://github.com/AFLplusplus/cargo-libafl), [crates.io](https://crates.io/api/v1/crates/cargo-libafl)).
- **ziggy** 1.7.3 (2026-09-01, Apache-2.0) drives AFL++ and honggfuzz. "Fuzzing features such as CMPLOG or ASAN require ziggy to be built with the Rust nightly toolchain" ([crates.io](https://crates.io/api/v1/crates/ziggy), [README](https://raw.githubusercontent.com/srlabs/ziggy/main/README.md)).
- **fuzzcheck** 0.13.0 (last release 2024-10-10): "Rust nightly is also required", and "Linux or macOS is required" ([crates.io](https://crates.io/api/v1/crates/fuzzcheck), [README](https://raw.githubusercontent.com/loiclec/fuzzcheck-rs/main/README.md)).

### 4. bolero

- **Version.** 0.13.7 was published 2026-10-03, under MIT, with `rust_version` 1.68.0 ([crates.io](https://crates.io/api/v1/crates/bolero)). It is a "fuzz and property testing front-end".
- **Engines.** libFuzzer (the default for `cargo bolero test`), AFL, honggfuzz and Kani ([book, unified interface](https://camshaft.github.io/bolero/features/unified-interface.html)).
- **Stable.** "`bolero` does not require nightly to execute test targets". `cargo bolero test … --sanitizer NONE` runs on stable. "Unfortunately, sanitizers require Rust nightly to compile", and with a sanitizer "`cargo-bolero` will use `cargo +nightly`". `--toolchain` pins a nightly ([book, works on Rust stable](https://camshaft.github.io/bolero/features/rust-stable.html)).
- **Plain `cargo test` mode, without an engine.**
  - The engine crates load only under `cfg(fuzzing_afl)`, `cfg(fuzzing_libfuzzer)`, `cfg(fuzzing_honggfuzz)` or `cfg(kani)`. Under `cfg(not(any(fuzzing, kani)))` only `bolero-engine` with `rng` and `rand` load ([lib/bolero/Cargo.toml](https://raw.githubusercontent.com/camshaft/bolero/master/lib/bolero/Cargo.toml)).
  - That mode replays `crashes`, `afl_state/*` and `corpus` files, then generates random inputs ([lib/bolero/src/test/mod.rs](https://raw.githubusercontent.com/camshaft/bolero/master/lib/bolero/src/test/mod.rs)).
  - Defaults: 1 s of test time per target when no iteration count is set, and `max_len` 4096. These are set by `BOLERO_RANDOM_TEST_TIME_MS`, `BOLERO_RANDOM_ITERATIONS`, `BOLERO_RANDOM_MAX_LEN` and `BOLERO_RANDOM_SEED` ([lib/bolero-engine/src/rng.rs](https://raw.githubusercontent.com/camshaft/bolero/master/lib/bolero-engine/src/rng.rs)).
  - This mode is coverage-less and pure Rust.
- **Native code.** `bolero-libfuzzer`'s `build.rs` compiles libFuzzer C++ with `cc` when `CARGO_CFG_FUZZING_LIBFUZZER` is set ([build.rs](https://raw.githubusercontent.com/camshaft/bolero/master/lib/bolero-libfuzzer/build.rs)).
- **Platforms.** None are stated. The README has only a Linux section on the libraries `cargo-bolero` needs ([README](https://raw.githubusercontent.com/camshaft/bolero/master/README.md)).

### 5. honggfuzz-rs

- **Version.** 0.5.63 was published 2026-11-22, with `rust_version` 1.85, under `MIT/Apache-2.0/Unlicense/WTFPL` ([crates.io](https://crates.io/api/v1/crates/honggfuzz)).
- **README.** It names these:
  - "__Rust__: stable, beta, nightly";
  - "__OS__: GNU/Linux, macOS, FreeBSD, NetBSD, Android, WSL (Windows Subsystem for Linux)";
  - "__Sanitizer__: none, address, thread, leak";
  - Debian packages `build-essential binutils-dev libunwind-dev libblocksruntime-dev liblzma-dev`.

  See the [README](https://raw.githubusercontent.com/rust-fuzz/honggfuzz-rs/master/README.md).
- **`build.rs`.** It runs GNU `make -C honggfuzz` on the bundled C sources. On Windows it refuses with "honggfuzz-rs does not currently support Windows but works well under WSL" ([build.rs](https://raw.githubusercontent.com/rust-fuzz/honggfuzz-rs/master/build.rs)).
- **Upstream activity.** google/honggfuzz's last numbered release is 2.6 (2023-09-21). There is also an `oss-fuzz` rolling release from 2024-07-20 ([GitHub API](https://api.github.com/repos/google/honggfuzz/releases?per_page=3)). The Rust wrapper is active; upstream releases are not.

### 6. Pure-Rust, coverage-less alternatives

- **The options:**
  - proptest 1.12.0 (2026-10-10, MIT OR Apache-2.0, MSRV 1.88) ([crates.io](https://crates.io/api/v1/crates/proptest)). This matches 04 §10.
  - `arbitrary` 1.5.0 (2026-10-06, MIT OR Apache-2.0), "The trait for generating structured data from unstructured data". It is the same input trait that cargo-fuzz targets use ([crates.io](https://crates.io/api/v1/crates/arbitrary)).
  - arbtest 0.3.2 (2024-12-18), "A minimalist property-based testing library based on arbitrary" ([crates.io](https://crates.io/api/v1/crates/arbtest)).
  - bolero's plain `cargo test` mode (§4).
- **What they lose:**
  - **Coverage feedback.** libFuzzer is "an in-process, coverage-guided, evolutionary fuzzing engine" ([LLVM docs](https://llvm.org/docs/LibFuzzer.html)). Random generation without feedback does not steer towards new branches.
  - **Rare values.** proptest's own book: "property testing is extremely unlikely to find single-value edge cases in a large space", and "only a randomly sampled portion of the input space can be explored" ([proptest book, limitations](https://proptest-rs.github.io/proptest/proptest/limitations.html)).
  - **Corpora, minimisation and sanitizers.** These also depend on the engine.
- **What they gain:** stable, no native code, every platform, and they run inside `cargo test`.

### 7. GitHub Actions, ClusterFuzzLite and OSS-Fuzz

- **Runners** ([GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners)). All standard runners for public repositories are "free and unlimited":
  - `ubuntu-latest`: Ubuntu 24.04, x64, 4 CPU, 16 GB;
  - `ubuntu-24.04-arm`: arm64;
  - `windows-latest`: Windows 2025, x64;
  - `windows-11-arm`;
  - `macos-latest`: macOS 26, arm64 M1, 3 CPU, 7 GB;
  - `macos-15-intel`.
- **Limits** ([limits](https://docs.github.com/en/actions/reference/limits)):
  - "Each job in a workflow can run for up to 6 hours of execution time";
  - 20 concurrent jobs on the Free plan, at most 5 of them macOS;
  - 10 GB `actions/cache` storage per repository.
- **Schedules** ([events](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows)):
  - they "will only run on the default branch";
  - they "can be delayed during periods of high loads";
  - "In a public repository, scheduled workflows are automatically disabled when no repository activity has occurred in 60 days."
- **Linux.** cargo-fuzz (nightly, or stable with `-s none`), afl.rs, honggfuzz, bolero and ClusterFuzzLite all run on `ubuntu-latest`. rustls runs cargo-fuzz on an arm64 Linux runner (§8).
- **Windows:**
  - rustc supports ASan on `x86_64-pc-windows-msvc` (`base.supported_sanitizers = SanitizerSet::ADDRESS`) but not on `aarch64-pc-windows-msvc` ([x86-64 spec](https://raw.githubusercontent.com/rust-lang/rust/main/compiler/rustc_target/src/spec/targets/x86_64_pc_windows_msvc.rs), [arm64 spec](https://raw.githubusercontent.com/rust-lang/rust/main/compiler/rustc_target/src/spec/targets/aarch64_pc_windows_msvc.rs)).
  - The Unstable Book's sanitizer page lists no Windows target at all ([Unstable Book, sanitizer](https://doc.rust-lang.org/nightly/unstable-book/compiler-flags/sanitizer.html)). It is out of date against the compiler source.
  - The cargo-fuzz book's Windows setup needs Visual Studio with "C++ AddressSanitizer", and the MSVC ASan DLL on `PATH` ([book, Windows setup](https://rust-fuzz.github.io/book/cargo-fuzz/windows/setup.html)).
  - The `windows-2025` image ships `Microsoft.VisualStudio.Component.VC.ASAN 17.14.36510.44`, LLVM 20.1.8 and Rust 1.100.1 (image 20261129.346.1) ([Windows2025-Readme.md](https://raw.githubusercontent.com/actions/runner-images/main/images/windows/Windows2025-Readme.md)).
  - cargo-fuzz PR [#379 "Windows Support"](https://github.com/rust-fuzz/cargo-fuzz/pull/379) was closed unmerged on 2026-05-31. Its notes:
    - linking ASan even with `sanitizers=none`, because builds otherwise failed on unresolved sanitizer-coverage symbols;
    - adding the ASan DLL to `PATH`;
    - an unresolved hang on one machine.
  - honggfuzz-rs refuses Windows, and afl.rs does not list it.
- **macOS.** The cargo-fuzz and afl.rs books list x86-64 and arm64 macOS, and the Unstable Book lists ASan for `aarch64-apple-darwin`. ruff reports that `-s none` does not work on Apple Silicon (§1). No surveyed project fuzzes on macOS runners.
- **ClusterFuzzLite:**
  - Languages include Rust; the engine is libFuzzer; the sanitizers are ASan, MSan and UBSan ([overview](https://google.github.io/clusterfuzzlite/)).
  - For Rust, the Dockerfile starts `FROM gcr.io/oss-fuzz-base/base-builder-rust`, the build uses `cargo fuzz build -O`, the image provides "the latest nightly release of Rust", and "The only supported sanitizer is `address`" ([Rust integration](https://google.github.io/clusterfuzzlite/build-integration/rust-lang/)).
  - GitHub Actions modes and defaults ([GitHub Actions page](https://google.github.io/clusterfuzzlite/running-clusterfuzzlite/github-actions/)):
    - `code-change` with `fuzz-seconds: 600`;
    - `batch` with `fuzz-seconds: 3600` on a sample cron "Every 6th hour";
    - `prune` once a day;
    - `coverage`.
  - Corpora go to a separate storage repository through a `PERSONAL_ACCESS_TOKEN` secret, or to GitHub artefacts. The actions are `google/clusterfuzzlite/actions/{build,run}_fuzzers@v1`.
- **OSS-Fuzz and CIFuzz:**
  - Rust: "The only supported fuzzing engine and sanitizer are `libfuzzer` and `address`", with cargo-fuzz required ([OSS-Fuzz Rust guide](https://google.github.io/oss-fuzz/getting-started/new-project-guide/rust-lang/)).
  - The docs say "latest nightly". The `base-builder-rust` Dockerfile on `master`, however, sets `ENV RUSTUP_TOOLCHAIN nightly-2025-09-05`, with a comment that it forces rustup to ignore `rust-toolchain.toml` ([Dockerfile](https://raw.githubusercontent.com/google/oss-fuzz/master/infra/base-images/base-builder-rust/Dockerfile)). `install_rust.sh` runs `cargo install cargo-fuzz --locked` with no version ([install_rust.sh](https://raw.githubusercontent.com/google/oss-fuzz/master/infra/base-images/base-builder/install_rust.sh)).
  - Acceptance: "an open-source project must have a significant user base and/or be critical to the global IT infrastructure". The contact must be an established committer and linked to a Google account ([accepting new projects](https://google.github.io/oss-fuzz/getting-started/accepting-new-projects/)).
  - Disclosure: reported issues open to the public after 90 days, or after the fix is released, whichever is earlier ([disclosure guidelines](https://google.github.io/oss-fuzz/getting-started/bug-disclosure-guidelines/)).
  - CIFuzz's `fuzz-seconds` defaults to 600. Without coverage data CIFuzz will "divide up the allotted fuzzing time … among all fuzzers", and with coverage it "only runs the fuzzers affected by a pull request". It "uses 30 day old/public regressions and corpora from OSS-Fuzz" ([CIFuzz](https://google.github.io/oss-fuzz/getting-started/continuous-integration/)).

### 8. Comparable Rust projects

All workflow files are on the default branch, read on 2026-12-08. "Compile only" means the targets are built or checked but not run.

| Project | Engine | Toolchain in the fuzz job | Per pull request | Scheduled | Corpus handling | Files |
|---|---|---|---|---|---|---|
| rustls | CIFuzz (OSS-Fuzz, libFuzzer + ASan), plus a cargo-fuzz smoke test | CIFuzz: OSS-Fuzz image. Smoke: `dtolnay/rust-toolchain@stable` with `RUSTC_BOOTSTRAP: 1`, on `ubuntu-24.04-arm64-8x` | CIFuzz `fuzz-seconds: 150` on every PR. Smoke `cargo fuzz run $target -- -max_total_time=10` for every target, on push, PR and merge queue | `build.yml` also runs on cron `0 18 * * *` (the same 10 s smoke). Continuous fuzzing on OSS-Fuzz (`projects/rustls`: libfuzzer, address). | CIFuzz uses the OSS-Fuzz corpora; crash artefacts uploaded on failure. The smoke test keeps none. | [build.yml](https://raw.githubusercontent.com/rustls/rustls/main/.github/workflows/build.yml), [cifuzz.yml](https://raw.githubusercontent.com/rustls/rustls/main/.github/workflows/cifuzz.yml), [project.yaml](https://raw.githubusercontent.com/google/oss-fuzz/master/projects/rustls/project.yaml) |
| zip2 | afl.rs | `channel: nightly`, not pinned | `FUZZ_SECONDS: 600` per job, 4 jobs (read/write × feature sets), plus a regression replay | Daily `17 3 * * *`, `cargo afl fuzz … -V 7200` (s) per matrix entry, 4 entries, `timeout-minutes: 150` | Seeds in `fuzz/<target>/in`. `regressions/` replayed. Corpus minimised with `cargo afl cmin` and uploaded as an artefact. Crashes and hangs uploaded. | [ci-impl.yaml](https://raw.githubusercontent.com/zip-rs/zip2/master/.github/workflows/ci-impl.yaml), [fuzz-scheduled.yml](https://raw.githubusercontent.com/zip-rs/zip2/master/.github/workflows/fuzz-scheduled.yml), [fuzz-ci action](https://raw.githubusercontent.com/zip-rs/zip2/master/.github/actions/fuzz-ci/action.yml) |
| gitoxide | CIFuzz | OSS-Fuzz image | `fuzz-seconds: 600`, on PRs to `main` touching `src/**`, `tests/**` or `*.toml` | OSS-Fuzz continuous (libfuzzer, address) | OSS-Fuzz corpora; crash artefact | [cifuzz.yml](https://raw.githubusercontent.com/GitoxideLabs/gitoxide/main/.github/workflows/cifuzz.yml), [project.yaml](https://raw.githubusercontent.com/google/oss-fuzz/master/projects/gitoxide/project.yaml) |
| quick-xml | CIFuzz | OSS-Fuzz image | `fuzz-seconds: 600`, every PR | OSS-Fuzz continuous | OSS-Fuzz corpora; crash artefact | [cifuzz.yml](https://raw.githubusercontent.com/tafia/quick-xml/master/.github/workflows/cifuzz.yml), [project.yaml](https://raw.githubusercontent.com/google/oss-fuzz/master/projects/quick-xml/project.yaml) |
| image-png | CIFuzz | OSS-Fuzz image | `fuzz-seconds: 120`, every PR | OSS-Fuzz continuous | OSS-Fuzz corpora; crash artefact; SARIF upload | [cifuzz.yml](https://raw.githubusercontent.com/image-rs/image-png/master/.github/workflows/cifuzz.yml), [project.yaml](https://raw.githubusercontent.com/google/oss-fuzz/master/projects/image-png/project.yaml) |
| uutils/coreutils | cargo-fuzz (default ASan) | Runner's stable, with `RUSTC_BOOTSTRAP=1` ("Emulate a nightly toolchain") | `RUN_FOR: 60`: `-max_total_time=60` per affected target (19 targets, `max-parallel: 10`), on path-filtered PRs and pushes | None | No corpus kept; stats artefacts for 5 days | [fuzzing.yml](https://raw.githubusercontent.com/uutils/coreutils/main/.github/workflows/fuzzing.yml) |
| ruff | cargo-fuzz (compile only, `-s none`), plus its own Python fuzzer of the parser | Stable `1.100.0` from `rust-toolchain.toml` | `cargo fuzz build -s none`. py-fuzzer on PRs touching the parser, with a budget. | `daily_fuzz.yaml` `0 0 * * *`: py-fuzzer, 20 min, 1000 random seeds; opens an issue on failure | Seed-based | [ci.yaml](https://raw.githubusercontent.com/astral-sh/ruff/main/.github/workflows/ci.yaml), [daily_fuzz.yaml](https://raw.githubusercontent.com/astral-sh/ruff/main/.github/workflows/daily_fuzz.yaml) |
| tokio | cargo-fuzz (compile only) | `rust_nightly: nightly-2026-03-01`, pinned in `env` | `cargo fuzz check --all-features` | None | None | [ci.yml](https://raw.githubusercontent.com/tokio-rs/tokio/master/.github/workflows/ci.yml) |
| wasmtime | cargo-fuzz (compile only) | `wasmtime-ci-oss-fuzz-pin` = `nightly-2026-07-09`, "pinned to match the version of Rust used on OSS-Fuzz"; cargo-fuzz `0.13.2` | `cargo fuzz check --dev …` when fuzz paths change | OSS-Fuzz continuous | None | [main.yml](https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/.github/workflows/main.yml), [install-rust](https://raw.githubusercontent.com/bytecodealliance/wasmtime/main/.github/actions/install-rust/action.yml) |
| wasm-tools | cargo-fuzz (compile only) | `nightly-2026-09-18` | `cargo fuzz build --dev -s none` | None | None | [main.yml](https://raw.githubusercontent.com/bytecodealliance/wasm-tools/main/.github/workflows/main.yml) |
| serde_json | cargo-fuzz (compile only) | `dtolnay/rust-toolchain@nightly` | `cargo fuzz check` | The whole CI on cron `40 1 * * *` | None | [ci.yml](https://raw.githubusercontent.com/serde-rs/json/master/.github/workflows/ci.yml) |
| image | cargo-fuzz and afl.rs (compile only) | nightly | `cargo fuzz check`, `cargo afl check` | Weekly `5 16 * * 6` | None | [rust.yml](https://raw.githubusercontent.com/image-rs/image/main/.github/workflows/rust.yml) |

- **Checked, no fuzzing in CI:**
  - hickory-dns ([test.yml](https://raw.githubusercontent.com/hickory-dns/hickory-dns/main/.github/workflows/test.yml)) and regex ([ci.yml](https://raw.githubusercontent.com/rust-lang/regex/master/.github/workflows/ci.yml)) have none.
  - regalloc2 only runs `cargo +nightly fuzz build` ([rust.yml](https://raw.githubusercontent.com/bytecodealliance/regalloc2/main/.github/workflows/rust.yml)).
- **The pattern:** a short run per PR, from 10 s to 600 s per target or in total. Long runs happen in a scheduled job (zip2: 2 h per target daily) or on OSS-Fuzz. Fuzzing always runs on Linux.

### 9. Confining nightly to the fuzz job, and supply-chain implications

- **Override precedence.** rustup takes the first that is set ([rustup, overrides](https://rust-lang.github.io/rustup/overrides.html)):
  1. `cargo +<toolchain>`;
  2. `RUSTUP_TOOLCHAIN`;
  3. a directory override;
  4. `rust-toolchain.toml`;
  5. the default.

  A dated channel such as `nightly-2020-07-10` is valid in `rust-toolchain.toml`. So a fuzz job can run `cargo +nightly-YYYY-MM-DD fuzz …`, or set `RUSTUP_TOOLCHAIN` for that job only, without touching the repository's pinned stable `rust-toolchain.toml`. OSS-Fuzz's image does exactly this with `RUSTUP_TOOLCHAIN` ([Dockerfile](https://raw.githubusercontent.com/google/oss-fuzz/master/infra/base-images/base-builder-rust/Dockerfile)).
- **Nightly availability.** "Nightly toolchains may fail to build, so for any given date and target platform there may not be a toolchain available", and nightlies "may be published with missing non-default components". The advice is to "Install a specific date that contains the components you need" ([rustup, channels](https://rust-lang.github.io/rustup/concepts/channels.html)).
- **Practice:**
  - tokio pins `nightly-2026-03-01` in a workflow `env` variable.
  - wasm-tools pins `nightly-2026-09-18`.
  - wasmtime pins `nightly-2026-07-09` to OSS-Fuzz, warning "Update OSS-Fuzz first" (§8).
- **A separate fuzz workspace.** `cargo fuzz init` can write `[workspace] members = ["."]` into `fuzz/Cargo.toml` ([templates.rs](https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/src/templates.rs)). The fuzz crate then has its own `Cargo.lock`, and its dependencies (libfuzzer-sys, the engine) stay out of the product's lock file.
  - Inference: `cargo-deny` and `--locked` then have to cover `fuzz/Cargo.lock` as well.
- **Installing the tool from crates.io only.** `cargo install cargo-fuzz --version 0.13.2 --locked` keeps to "Only crates.io"; wasmtime installs a fixed `0.13.2`. Other projects use third-party install actions (`taiki-e/install-action`, `taiki-e/cache-cargo-install-action`). Where those fetch binaries from was not checked.
- **Native code in CI.** Every engine compiles C or C++ during the fuzz build (§1–5). The fuzz crate is never shipped, but AGENTS.md requires a register row for any dependency with native code. libFuzzer's NCSA licence needs the ADR-0004 check.
- **Network from the tools.** cargo-afl contacts `raw.githubusercontent.com` unless `AFLRS_NO_UPDATE_CHECK` is set (§2). ClusterFuzzLite's corpus storage needs a personal access token stored as a repository secret (§7).
- **Pinning nightly against `RUSTC_BOOTSTRAP`.** A dated nightly is a fixed, reproducible toolchain. `RUSTC_BOOTSTRAP` on stable uses unstable flags that the Rust project may "change or remove … in the future" ([Unstable Book](https://doc.rust-lang.org/nightly/unstable-book/compiler-environment-variables/RUSTC_BOOTSTRAP.html)). Both are outside the stable guarantee.

## Differences from the plan

| Document and section | What it states | What the source states | Suggested correction |
|---|---|---|---|
| 04 §12, fuzz bullet | "`cargo-fuzz` uses a nightly toolchain for its sanitizers, which conflicts with the stable-only rule" | True, but incomplete. Only `-Zsanitizer` (default `address`), `-Zbuild-std` (`--build-std`, `--careful`, `-s memory`) and `--careful`'s `-Z` checks need nightly. The coverage instrumentation uses `-C` flags, and `cargo fuzz build -s none` runs on stable 1.100.0 in ruff's CI. Stable 1.100.1 also ships `x86_64-unknown-linux-gnuasan` with ASan on by default. | Say that cargo-fuzz needs nightly only for sanitizers, `--build-std` and `--careful`, and that with `-s none` it builds on stable on x86-64 Linux. |
| `open-points.md` O-15 | Two options: cargo-fuzz on nightly as a registered exception, or a stable alternative | At least four routes are in use or available: (a) stable `-s none` (ruff); (b) stable with the `gnuasan` target (untested); (c) a dated nightly in the fuzz job (tokio, wasm-tools, wasmtime); (d) stable with `RUSTC_BOOTSTRAP=1` (rustls, uutils), which the Rust project "strongly discourage[s]" | List the routes. Note that the choice decides whether ASan covers the `libzstd` C code that ADR-0005 says "the fuzz target cover[s]". |
| `AGENTS.md` "Tech stack"; O-15 | "no alpha, beta, RC or `-dev` versions without a registered exception" | No register for toolchain or version exceptions exists. 04 §11 registers native code only. | If O-15 picks nightly, name where the exception is registered (a table in 04 §12 or §11), with the dated nightly and a re-check date. |
| 04 §11, candidates list | The candidates that will need a row do not include a fuzz engine | Every coverage-guided engine compiles native code: libFuzzer C++ via `cc` (NCSA); AFL++ C via `make`; honggfuzz C via `make` plus libbfd and libunwind; LibAFL needs clang | Add "the fuzz engine (CI only, never shipped)" to the candidates, with the libFuzzer NCSA licence for the ADR-0004 check. |
| 04 §12 (CI on each platform) and the fuzz bullet | Says nothing on where fuzz jobs run | cargo-fuzz's README says "not Windows", its Windows PR #379 was closed unmerged, and honggfuzz-rs and afl.rs do not support Windows. No surveyed project fuzzes on Windows or macOS. | State that fuzz jobs run on Linux x86-64 hosted runners. Parsers are platform-independent code (reasoning, not a source claim). |
| 04 §12 / 05 M0a (durations "fixed in M0") | Brief per-PR run, longer daily run | Scheduled workflows run only on the default branch, can be delayed, and are disabled after 60 days without activity in public repositories. A job runs at most 6 h. CIFuzz splits its time across all targets. | Record these limits next to the M0 durations decision. |
| `open-points.md` O-63 | Lists the tools that must be verified against the SHA-256 object format | ClusterFuzzLite and CIFuzz check out and build inside their own Docker image | If ClusterFuzzLite is considered, add it to the O-63 tool list (not verified here). |
| 04 §10 Tests row | proptest 1.12.0 | crates.io: 1.12.0, 2026-10-10 | None (agrees). |

## Not reached or uncertain

- **The `gnuasan` target with cargo-fuzz on stable.** Whether `cargo fuzz build -s none --target x86_64-unknown-linux-gnuasan` builds, links the ASan runtime with libFuzzer and catches errors on stable is untested. No source shows it. It needs an M0 trial.
- **ASan over C code.** cargo-fuzz sets only `RUSTFLAGS` (source reading). Inference: C code built by `cc` (`libzstd` through `zstd-sys`) is not ASan-instrumented unless `CFLAGS` are set. Not verified.
- **The macOS claim.** ruff's statement that `-s none` does not work on Apple Silicon comes from ruff, not from cargo-fuzz. No cargo-fuzz document confirms or refutes it.
- **Windows.** The cargo-fuzz book (Windows supported, with setup steps) contradicts the README ("not Windows"). No CI of any surveyed project exercises Windows, so the state is untested here.
- **OSS-Fuzz nightly.** The docs say "latest nightly", but the `base-builder-rust` Dockerfile on `master` pins `nightly-2025-09-05`. wasmtime pins `nightly-2026-07-09` "to match … OSS-Fuzz", which suggests per-project overrides. Not verified.
- **AFL on hosted runners.** Whether `cargo afl system-config` and AFL++ shared-memory settings work on `macos-latest` runners was not checked.
- **Platforms not stated.** bolero states no platforms, and ziggy states none either.
- **LibAFL on Windows.** In-process fuzzing of Rust code with LibAFL on Windows was not verified.
- **Inferences not verified:**
  - that bolero's engine crates, declared under custom `cfg` keys, still appear in `Cargo.lock` and so in `cargo-deny`'s view;
  - where the third-party install actions fetch their binaries.
- **Licence of the bundled honggfuzz C sources.** Not read; only the crate licence was.
- **OSS-Fuzz acceptance.** Whether Spurwerk would meet OSS-Fuzz's "significant user base" criterion is a judgement for later, not a fact.

## Sources

All checked 2026-12-08.

- cargo-fuzz README, rust-fuzz, main branch — https://github.com/rust-fuzz/cargo-fuzz
- cargo-fuzz crate metadata, crates.io, 0.13.2 — https://crates.io/api/v1/crates/cargo-fuzz
- cargo-fuzz `src/project.rs`, `src/options.rs`, `src/rustc_version.rs`, `src/templates.rs`, main branch — https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/src/project.rs (and sibling files)
- cargo-fuzz CI workflow, main branch — https://raw.githubusercontent.com/rust-fuzz/cargo-fuzz/main/.github/workflows/main.yml
- cargo-fuzz PR #379 "Windows Support", closed 2026-05-31 — https://github.com/rust-fuzz/cargo-fuzz/pull/379
- Rust Fuzz Book, cargo-fuzz setup and Windows setup; afl.rs setup — https://rust-fuzz.github.io/book/cargo-fuzz/setup.html, https://rust-fuzz.github.io/book/cargo-fuzz/windows/setup.html, https://rust-fuzz.github.io/book/afl/setup.html
- libfuzzer-sys README, `build.rs`, `src/lib.rs`, `rust-toolchain`; crates.io 0.4.13 — https://github.com/rust-fuzz/libfuzzer, https://crates.io/api/v1/crates/libfuzzer-sys
- afl.rs README, CHANGES.md, `cargo-afl/src/main.rs`, `cargo-afl-common/src/config.rs`, master; crates.io 0.19.2 — https://github.com/rust-fuzz/afl.rs, https://crates.io/api/v1/crates/cargo-afl, https://crates.io/api/v1/crates/afl
- LibAFL README and book (setup); crates.io libafl and libafl_libfuzzer 0.16.1; libafl_libfuzzer README — https://raw.githubusercontent.com/AFLplusplus/LibAFL/main/README.md, https://aflplus.plus/libafl-book/getting_started/setup.html, https://github.com/AFLplusplus/LibAFL/tree/main/crates/libafl_libfuzzer
- cargo-libafl repository and crates.io 0.1.8 — https://github.com/AFLplusplus/cargo-libafl
- bolero README, book (Works on Rust Stable; Unified Interface), sources (`lib/bolero/Cargo.toml`, `test/mod.rs`, `bolero-engine/src/rng.rs`, `bolero-libfuzzer/build.rs`); crates.io 0.13.7; docs.rs 0.13.7 — https://github.com/camshaft/bolero, https://camshaft.github.io/bolero/
- honggfuzz-rs README and `build.rs`; crates.io 0.5.63; google/honggfuzz releases (GitHub API) — https://github.com/rust-fuzz/honggfuzz-rs, https://api.github.com/repos/google/honggfuzz/releases
- ziggy README, crates.io 1.7.3; fuzzcheck README, crates.io 0.13.0 — https://github.com/srlabs/ziggy, https://github.com/loiclec/fuzzcheck-rs
- proptest 1.12.0, arbitrary 1.5.0, arbtest 0.3.2 (crates.io); proptest book "Limitations" — https://proptest-rs.github.io/proptest/proptest/limitations.html
- LLVM libFuzzer documentation, LLVM 24.0.0git — https://llvm.org/docs/LibFuzzer.html
- The Rust Unstable Book: sanitizer; RUSTC_BOOTSTRAP (nightly) — https://doc.rust-lang.org/nightly/unstable-book/compiler-flags/sanitizer.html, https://doc.rust-lang.org/nightly/unstable-book/compiler-environment-variables/RUSTC_BOOTSTRAP.html
- The rustc book: codegen options; platform support; `x86_64-unknown-linux-gnuasan` — https://doc.rust-lang.org/rustc/codegen-options/index.html, https://doc.rust-lang.org/stable/rustc/platform-support.html
- rustc target specs (`x86_64_pc_windows_msvc.rs`, `aarch64_pc_windows_msvc.rs`, `x86_64_unknown_linux_gnuasan.rs`), rust-lang/rust main — https://github.com/rust-lang/rust/tree/main/compiler/rustc_target/src/spec/targets
- Rust stable channel manifest, date 2026-11-27, rustc 1.100.1 — https://static.rust-lang.org/dist/channel-rust-stable.toml
- rust-lang/rust PR #123617; rust-lang/rust-project-goals #403 — https://github.com/rust-lang/rust/pull/123617, https://github.com/rust-lang/rust-project-goals/issues/403
- rustup book: overrides; channels — https://rust-lang.github.io/rustup/overrides.html, https://rust-lang.github.io/rustup/concepts/channels.html
- GitHub Docs: GitHub-hosted runners; limits; events that trigger workflows — https://docs.github.com/en/actions/reference/runners/github-hosted-runners, https://docs.github.com/en/actions/reference/limits, https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows
- actions/runner-images Windows 2025 readme, image 20261129.346.1 — https://raw.githubusercontent.com/actions/runner-images/main/images/windows/Windows2025-Readme.md
- ClusterFuzzLite overview, Rust integration, GitHub Actions — https://google.github.io/clusterfuzzlite/
- OSS-Fuzz: Rust guide, accepting new projects, disclosure guidelines, CIFuzz; `base-builder-rust` Dockerfile, `install_rust.sh`; project.yaml of rustls, gitoxide, quick-xml, image-png, wasmtime — https://google.github.io/oss-fuzz/, https://github.com/google/oss-fuzz
- Workflow files of rustls, zip2, gitoxide, quick-xml, image-png, uutils/coreutils, ruff (plus `rust-toolchain.toml`, `fuzz/README.md`, `pyproject.toml`, the setup action), tokio, wasmtime (plus `install-rust`), wasm-tools, serde_json, image, regalloc2, hickory-dns, regex — linked in §8

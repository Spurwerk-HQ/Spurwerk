# ADR-0018 — Fuzzing with cargo-fuzz on the stable toolchain, without a sanitizer

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-09.

- **Status:** Accepted on 2026-12-09 by @greluc
- **Date:** 2026-12-09
- **Deciders:** @greluc
- **Related:** R-SEC-2 · F14 · O-12 · O-15 · O-68 · O-70 · ADR-0004 · ADR-0005 ·
  [04](../plan/04-architecture.md) §11, §12 · [05](../plan/05-roadmap.md) §2, M0a

## Context

Every parser of untrusted input has limits and a fuzz target (R-SEC-2). The target runs briefly
on every pull request that touches the parser and longer in a scheduled daily job, and a crash
blocks the merge (04 §12). The toolchain is stable only, pinned in `rust-toolchain.toml`, and a
dependency with native code needs a row in the native-code register (04 §11). The review of the
initial plan found that `cargo-fuzz` runs its sanitizers on nightly (F14).

Researched on 2026-12-08
([findings](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/fuzzing-on-stable/docs/research/fuzzing-on-stable.md));
the versions and the open pull request were read again on 2026-12-09:

- **cargo-fuzz** 0.13.2 (2026-06-09) and **libfuzzer-sys** 0.4.13 (2026-06-04) are the latest
  versions on crates.io. cargo-fuzz needs nightly only for `-Zsanitizer` (its default sanitizer is
  AddressSanitizer), for `-Zbuild-std` and for `--careful`. With `--sanitizer none` it builds on
  stable on Linux x86-64; ruff does so in CI on a pinned stable toolchain.
- The coverage flags that cargo-fuzz always passes (`-Cpasses=sancov-module` and
  `-Cllvm-args=…`) are accepted by stable rustc but lie outside the stability guarantee of its
  command line.
- The stabilisation of AddressSanitizer (rust-lang/rust#123617) is still open. Stable 1.100.1
  ships the standard library of the target `x86_64-unknown-linux-gnuasan`, which has
  AddressSanitizer on by default; no source uses it with cargo-fuzz. `RUSTC_BOOTSTRAP=1` makes
  stable act as nightly, which the Rust project strongly discourages.
- Without a sanitizer, memory errors in C code are seen only when they crash. The Project reader
  runs the C library `libzstd` (ADR-0005); zstd is itself fuzzed in OSS-Fuzz (project `zstd`).
- Every coverage-guided engine compiles C or C++. libfuzzer-sys builds the libFuzzer C++ sources
  with `cc`, under `(MIT OR Apache-2.0) AND NCSA`; the FSF lists the NCSA licence as compatible
  with the GPL. The authors of libFuzzer have stopped active work on it but still fix important
  bugs.
- Linux x86-64 is the only platform that every engine supports and the only one on which the
  surveyed projects fuzz in CI. cargo-fuzz does not support Windows; on Apple Silicon it needs
  nightly with a sanitizer.
- The surveyed projects run 10 to 600 s per target on a pull request and up to 7,200 s per target
  daily. ClusterFuzzLite's defaults are 600 s per pull request and 3,600 s per batch run.
- In a public repository everyone signed in to GitHub can read the logs and download the
  artefacts of a workflow run (GitHub Docs). The runner image `ubuntu-26.04` (20261129.15.1)
  contains GnuPG 2.4.8.

## Decision

1. **Engine and toolchain.** Fuzzing uses cargo-fuzz with libFuzzer (`libfuzzer-sys`), built with
   the pinned stable toolchain and `--sanitizer none`. There is no nightly toolchain, no
   `RUSTC_BOOTSTRAP` and no toolchain exception. CI installs cargo-fuzz from crates.io with
   `cargo install --locked` at a pinned version, verified at the source in M0.
2. **No sanitizer.** The fuzz targets find panics, aborts, timeouts and excessive memory use. For
   memory errors in `libzstd` the project relies on the fuzzing of zstd in OSS-Fuzz, on the limits
   that the Project reader enforces before it decompresses (ADR-0005) and on the advisories that
   `cargo-deny` checks. A sanitizer, the `gnuasan` target included, is turned on only by a new ADR,
   even once stable Rust offers it.
3. **The fuzz workspace.**
   - The targets live in `fuzz/`, a Cargo workspace of its own with a committed `Cargo.lock`, so
     `libfuzzer-sys` never enters the dependency graph of the app.
   - `cargo-deny` checks the fuzz workspace like the main one. `libfuzzer-sys` has a row in the
     native-code register (04 §11) as a tool of CI and of developers, never shipped.
   - `fuzz/README.md` says what belongs there and how to run a target.
4. **Platform.** Fuzzing runs on Linux x86-64, on the fixed runner label of O-68 (`ubuntu-26.04`).
   Developers on other platforms rely on CI.
5. **Durations.**
   - A pull request that touches a parser or `fuzz/` builds every target and runs each target
     whose parser it touches for 60 s. A crash or a failed build blocks the merge.
   - The scheduled daily job runs every target for 3,600 s, in parallel jobs.
6. **Corpus.**
   - Each target has a few small seed files in `fuzz/corpus/<target>/`. The project makes them
     itself: no user data and no data files of other tools.
   - The corpus that the runs grow is minimised and kept in the Actions cache of the daily job.
     Pull requests start from the seeds and that cache.
   - Every crash becomes a minimised regression test in the parser crate's tests, committed with
     the fix.
7. **A crash in the daily job.**
   - The job minimises the input and encrypts it, together with libFuzzer's own output, which
     prints the input, with `gpg` to the OpenPGP public key of @greluc, which the workflow names by
     its fingerprint. Only the encrypted file is uploaded as an artefact.
   - The log names the target and the kind of crash, never the input.
   - The failed run notifies @greluc, who handles the finding as O-70 says: a vulnerability as a
     private draft security advisory, anything else as an issue.
   - A crash in a pull request is shown in its log, because its author needs the input.

## Consequences

- **The stable-only rule holds without an exception,** and F14 is resolved.
- **Memory errors in `libzstd` stay unseen by our fuzzing** unless they crash. The project's own
  crates forbid `unsafe_code`, so a memory error can come only from a dependency, above all from
  the C code, which is fuzzed only upstream.
- **A Rust update can break the fuzz build,** because the coverage flags lie outside rustc's
  stability guarantee; the pinned toolchain makes such a break visible when the toolchain is
  updated.
- **Only Linux x86-64 is fuzzed.** The parsers are platform-independent Rust, so this covers them;
  developers on Windows or macOS cannot run the targets on stable.
- **CI needs a C++ compiler** for the fuzz workspace, and libFuzzer gets only bug fixes upstream.
- **The daily job costs one hour per target** in parallel jobs, free for a public repository and
  bounded by the organisation's limit on concurrent jobs.
- **Only @greluc can read a crash input of the daily job.** A second maintainer who handles
  security reports needs to become a recipient of the encryption.

## Alternatives considered

- **Stable, with a trial of the `x86_64-unknown-linux-gnuasan` target in M0** — not chosen: no
  source has used the target with cargo-fuzz, and @greluc chose not to try it.
- **A nightly pinned by date for the fuzz job only, as a registered exception** — rejected: it
  makes an exception to the stable-only rule.
- **`RUSTC_BOOTSTRAP=1` on stable** — rejected: the Rust project strongly discourages it, and it
  is nightly by another name.
- **AddressSanitizer as soon as stable Rust stabilises it, without a new decision** — not chosen:
  @greluc wants a new decision for it.
- **afl.rs (AFL++)** — rejected: every command checks for updates over the network unless an
  environment variable turns it off, its system configuration needs `sudo`, and AFL++ is built
  with `make`.
- **bolero** — rejected: a further layer over the same engines, with sanitizers on nightly too.
- **honggfuzz-rs and LibAFL** — rejected: honggfuzz needs system libraries; LibAFL needs clang
  and is a library for building a fuzzer, not a runner.
- **OSS-Fuzz or ClusterFuzzLite** — not chosen: both build Rust on nightly, and OSS-Fuzz asks for
  a significant user base.
- **The whole corpus in the repository, or only in the cache** — rejected: the first makes the
  repository grow with binary files; the second starts from nothing after every cache loss.
- **A crash input as a plain artefact, or not uploaded at all** — rejected: a plain artefact
  discloses a possible vulnerability before its fix; without the input, a finding may be lost,
  because fuzzing is not deterministic.
- **Pull requests with 10 s or 600 s per target, or 7,200 s daily** — rejected: 10 s finds little
  before the next daily run, 600 s holds up every parser change, and 3,600 s daily follows
  ClusterFuzzLite.

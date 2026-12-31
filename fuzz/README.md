# Fuzz targets

One program per parser of untrusted input, which `cargo-fuzz` feeds with inputs that it varies until
the parser panics, hangs or takes too much memory
([ADR-0018](../docs/adr/0018-fuzzing-with-cargo-fuzz-on-stable.md)). This is a Cargo workspace of its
own, so that `libfuzzer-sys` never enters the dependencies of the app.

| What | Where |
|---|---|
| The targets | `fuzz_targets/<target>.rs`, with what they share in `src/lib.rs` |
| Which folders hold the parser of a target, so that a pull request that changes it runs the target | `[package.metadata.spwk.parsers]` in `Cargo.toml` |
| Small samples of every kind of input, made by the project, whole ones and refused ones; a run cuts off what is longer than 16 KiB | `corpus/<target>/` |
| The licences that only this workspace may use | `deny.exceptions.toml` |
| The OpenPGP key of @greluc, to which the daily job encrypts a crash | `greluc.asc` |

A target runs on Linux on x86-64 with a C++ compiler and `cargo install --locked cargo-fuzz@0.13.2`:

```sh
cargo xtask fuzz run theme 60
```

The inputs it finds go to `out/fuzz/<target>/`, a crash to `fuzz/artifacts/<target>/`; Git ignores
both. A crash becomes a small regression test in the tests of the parser's crate, committed with the
fix. A crash that is a vulnerability is not shown in public before its fix
([`SECURITY.md`](../SECURITY.md)).

**A new target** needs its program and its row in `Cargo.toml`, the folders of its parser and at
least one sample; `cargo xtask check` finds what is missing. The jobs in
[`fuzz.yml`](../.github/workflows/fuzz.yml) pick it up from there.

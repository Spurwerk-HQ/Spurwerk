# Spike: the extension sandbox

Throwaway code for [Sandbox spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/228). It tests the
sandbox of ADR-0057: wasmtime with the Pulley interpreter, one process per extension, and Monty
against CPython as the script interpreter. This branch is never merged; nothing here talks to
hardware.

## What is where

| Path | Contents |
|---|---|
| `wit/` | the test interface in two minor versions, and the interface of the script world |
| `guests/rust-ext/` | a test extension: check rule, rule action, simulation model, faults on request |
| `guests/monty-script/`, `guests/cpython-script/` | the two interpreters as components |
| `guests/wasi-stub/` | answers the six WASI calls that Monty's module makes, so that its component imports none |
| `componentise/` | turns a core module into a component and lists a component's imports |
| `host/` | the app's side and the extension's process, and the scenarios |
| `python/subset/`, `python/speed/` | scripts that run on both interpreters |
| `results/` | output of the runs |

## Running it

```powershell
rustup target add wasm32-unknown-unknown wasm32-wasip1
.\scripts\build-guests.ps1 -ComponentizePy <path of componentize-py 0.26.0>
cargo build --locked --release -p spwk-spike-sandbox
cargo build --locked --release -p spwk-spike-sandbox --features "parallel,precompiled" --target-dir target\variant
.\target\release\spwk-spike-sandbox.exe versions
```

Scenarios: `transport`, `start <component> <processes>`, `compile <component> <variant>`, `calls`,
`versions`, `limits`, `compile-bomb`, `stop`, `connection`. The second build adds
`start-bytecode <component> <processes>`, `write-bytecode <component> <file>`, `scripts`, `script-speed` and `script-limits`, which load
the interpreters as bytecode compiled beforehand. A third build with `--features incremental` has
`incremental <component>`.

`scripts/run-reference.ps1` runs scenarios in the reference profile
(`docs/runbook/reference-profile.md`), waits for a quiet machine and rejects disturbed runs.

The results are **provisional**: the machine was busy with other programs throughout, so every run
used `-Loaded`, which keeps the active power scheme, limits the spike to the eight logical
processors of the profile and records the load. Times that decide something are repeated in the
reference profile.

`results/link-*.md` compares the local socket with the standard streams. `scripts/compare-links.ps1`
runs both at the same time, so that both see the same load. All other results used the streams.

Monty's module holds vector instructions, which ADR-0057 switches off, because its dependency
`bytecount` 0.6.9 uses them on `wasm32` without a condition. `monty.wasm` runs with them switched
on. `monty-nosimd.wasm` was built with a local change to `bytecount`, which uses them only with the
target feature `simd128`; it runs with them switched off, and `results/nosimd-*.md` holds its runs.
The scenarios with scripts use it, and `build-guests.ps1` does not build it.
To build it, take the sources of `bytecount` 0.6.9 through `[patch.crates-io]` and replace the
condition `target_arch = "wasm32"` with `all(target_arch = "wasm32", target_feature = "simd128")` in its four
places: at `mod simd`, in `count` and in `num_chars` of `src/lib.rs`, and at `mod wasm` of
`src/simd/mod.rs`.

Compiled three times, twice on several threads and once on one, `monty-nosimd.wasm` gave the same
21,775,264 bytes of bytecode.
CPython runs with its cycle collector switched off, because a collection asks for the time and the
stubs of `componentize-py --stub-wasi` answer every WASI call with a trap.

## The process

The app starts its own program in another role, without an environment. It creates a local socket
with a random name that only the user's account may open, and hands the name and a key for this one
connection to the process over standard input. The process connects twice: one connection carries
messages in both directions, as a length and a postcard message; the other carries stop requests
alone, as frames of a fixed size behind a mark, and a thread of the app reads nothing else. The app
closes every connection whose process ID is not that of its child or whose key is wrong. The process
ends when the connection for messages closes.

`SPWK_SPIKE_LINK=pipes` uses the three standard streams instead, to compare.
## Limits of the spike

- Measured on Windows only. On macOS a socket is a file and the system does not name the process at
  the other end, so the key alone tells the connections apart there; this is untested.
- The restriction of the process by the operating system is not part of it.
- The app is the test program itself, not a program with the size of the real one.
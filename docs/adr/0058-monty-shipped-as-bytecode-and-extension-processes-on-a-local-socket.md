# ADR-0058 — Monty shipped as bytecode, and extension processes on a local socket

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-23.

- **Status:** Accepted. Decided and accepted by @greluc on 2026-12-23. Settles what ADR-0057 rule 10
  left to the sandbox spike, except the values of the limits (O-95); makes one exception to ADR-0057
  rule 2 and completes its rules 3 and 4
- **Date:** 2026-12-23
- **Deciders:** @greluc
- **Related:** R-AUT-9 · R-EXT-6 · R-EXT-16 · R-NF-14 · R-SAFE-7 · R-SEC-2 · R-SEC-9 · R-SEC-12 ·
  O-10 · O-51 · O-95 · ADR-0004 · ADR-0011 · ADR-0057 ·
  [04](../plan/04-architecture.md) §3.5, §10 to §12 · [08](../plan/08-extension-system.md) §5.5, §6 ·
  [sandbox spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/228) on the branch
  [`spike/extension-sandbox`](https://github.com/Spurwerk-HQ/Spurwerk/tree/spike/extension-sandbox/spike/extension-sandbox)
  (never merged)

## Context

ADR-0057 decided the sandbox on what its sources say. The spike built it with `wasmtime` 48.0.12
and measured it on Windows 11 on the reference hardware. **Every value here is provisional:** other
programs kept the machine busy throughout, so no run met the reference profile (O-95). Differences
of a few tens of per cent mean nothing; the ones that decide something are far larger.

**The sandbox works as decided.** An endless loop, unbounded memory, unbounded recursion, a panic,
a flood of messages, a file that is too large, a file that is no component and a killed process each
ended or slowed only the extension that caused it, while another went on answering. An extension
built against 1.0 of a test interface got the fallbacks of 1.1, and a component with `wasi:` imports
was refused by name before anything was compiled. Three things came out that ADR-0057 did not know:

- After a trap, `wasmtime` lets no call into that component instance again.
- Compiling has no memory limit: one function of 0.7 MB took 4 to 8 s and 1.2 GB.
- An extension that waits for an answer the app never gives cannot send a stop request, because its
  calls are synchronous. The app's own emergency stop does not depend on it.

**What it costs.**

| | Measured |
|---|---|
| Small extension (58 kB): start to first call, of which compiling | 130 to 200 ms, 110 to 175 ms |
| 20 of them started at once, until the last one is ready | 0.3 to 1.7 s |
| Private memory of an idle process | 7.5 MiB |
| Empty call; rule action; simulation step with 50 vehicles | 40 to 70 µs; 42 to 83 µs; 95 to 132 µs |
| Check rule over 5,000 and over 20,000 track pieces | 23 to 30 ms, 90 to 183 ms |

**The interpreter cannot be compiled at every start.** Compiled from its component, Monty took 12
to 16 s, 6 to 7 s with the engine's cheapest settings and 3.4 to 3.6 s on eight logical processors;
CPython took 18 to 22 s. Bytecode compiled beforehand loaded in 3 to 7 ms. Compiling Monty three
times, on one thread and on several, gave the same bytes. `wasmtime`'s own store of compiled
functions, which needs no `unsafe`, still took 2.6 s. Loading bytecode is `unsafe`, because
`wasmtime` does not check its contents: forged bytecode can run any code.

**The two interpreters** ran the same 26 scripts with the same results in 23 of them. In the other
three, a syntax error, `open()` and a use of `os`, CPython trapped, because `componentize-py` can
build it without `wasi:` imports only by making every such call trap.

| | Monty 1.8.0-beta.4 | CPython 3.15.2 |
|---|---|---|
| Component; bytecode | 9 MB; 21 MB | 19 MB; 35 MB |
| Start from bytecode to ready | 78 to 90 ms | 127 to 200 ms |
| Private memory of a waiting script | 27 MiB | 52 MiB |
| Typical driving rule | 5 to 7 ms | 9 to 31 ms |
| Loop of integer arithmetic | 0.7 to 1.2 s | 2.0 to 4.0 s |
| Recursive function calls | 0.26 to 0.72 s | 0.10 to 0.32 s |
| Objects, sorting and strings | 0.46 to 1.29 s | 0.12 to 0.16 s |

CPython also had to run without its cycle collector, whose call for the time trapped, and it worked
on an enormous power of ten until the deadline, which Monty refused at once at its memory limit.
Monty 1.8 is a beta, and its dependency `bytecount` 0.6.9 uses SIMD on WebAssembly without a
condition, against ADR-0057 rule 6. With that condition added in a local copy, Monty ran with SIMD
switched off, with the same results and at about the same speed.

**The connection.** A local socket (crate `interprocess`) and the process's three standard streams,
measured side by side, took the same time to start, per call and per stop request. Over the socket a
stop request reached the app's reader after 20 to 54 µs in the median and 0.31 ms at most, also when
19 other extensions flooded the app and when the app had stopped reading everything else. While four
foreign processes kept connecting to the same socket name, 20 of 20 extensions started and 3,961
foreign connections were closed. When the app died, the process of an extension in an endless loop
was gone within about 55 ms.

## Decision

1. **Interpreter.** Monty ships as the interpreter of the Python subset (ADR-0057 rule 9), from its
   first stable release that covers the subset and whose component runs with SIMD switched off. We
   build that component ourselves from published crates, without a changed copy of one. CPython
   stays the second implementation in the conformance suite and is not shipped.
2. **Bytecode for the bundled interpreter only.** The release build compiles the interpreter to
   Pulley bytecode with the app's own version and settings of `wasmtime`, and the app ships that
   bytecode. This is an exception to ADR-0057 rule 2, under which only the extension's process
   compiles code. Every other extension, a script interpreter by someone else included, is still
   compiled in its process at every start.
3. **One `unsafe` call, in a crate of its own.** Loading that bytecode is the only `unsafe` in our
   crates. The crate does nothing else. Its safe function takes the bytes, compares their SHA-256
   with the value the build compiled into the app, and refuses all others, so no bytecode from a
   package, a download, a cache or a setting can reach the call. The function works on the bytes it
   has checked, never on a file that can change afterwards. The crate has a lint table of its own
   with `unsafe_code = "deny"` instead of the workspace's `forbid`, and one `#[expect]` with its
   reason at the call. Nothing else may use this exception, and every change to the crate is
   reviewed by @greluc.
4. **The app's own program in another role.** The app starts itself as the extension's process. The
   role is chosen before anything else runs: before settings, user interface, hardware or the data
   root. The process gets no environment.
5. **Two connections over a local socket.** For every process the app creates a socket with a new
   random name that only the user's account may open. One connection carries messages both ways, the
   other only stop requests, in frames of a fixed size, to a thread that reads nothing else
   (ADR-0057 rule 4). In the process, messages to the app go through a bounded queue and a thread of
   their own, so an extension that floods the app still sends its stop; log lines beyond the queue
   are dropped.
6. **Who is at the other end.** The app hands the name and a random key to the process over standard
   input, never as an argument. It accepts a connection only with the right key and, where the
   system reports it, the process ID of its own child, and it closes every other one. A connection
   that does not send its key in time is closed, and a process that does not connect in time is
   ended. The key is worth nothing beyond this one connection; ADR-0057 rule 3, which keeps the
   app's secrets from the process, stands.
7. **After a trap.** The app ends the process and starts a new one before it calls the extension
   again.
8. **Limits.** Their values are set with version 1 of the extension interface, on the spike's
   results (O-95). Beside those of ADR-0057 rule 6 there are limits on the size of a single
   function, read before compiling, on the time for compiling and on the memory of the whole
   process, which the app watches.

## Consequences

- A script starts in about a tenth of a second instead of many seconds, for about 21 MB more in the
  app before the package compresses it.
- `unsafe_code = forbid` no longer holds for the whole workspace. A mistake in the one crate, or a
  build that produces wrong bytecode, could run any code with the user's rights; the check against
  the built-in SHA-256, the reproducible build (O-51) and the review stand against it.
- The bytecode belongs to exactly one version and one set of settings of `wasmtime`. The build
  compiles it anew with every update of either, and a test loads it on every platform.
- Extensions that bring a language runtime of their own, such as those written in Python or
  JavaScript, start only after seconds of compiling. The developer guide says so.
- No interpreter can ship before Monty 1.8 is stable and `bytecount` or Monty has a release without
  the unconditional SIMD.
- Monty is slower than CPython where scripts call many functions or build many objects. Scripts
  that drive trains mostly wait.
- `interprocess` joins the dependencies. Other programs of the same user can see the socket and
  connect to it; they are turned away and can delay a start, not stop it.
- The process loads the whole app's program. What that costs with the real app is not measured. A
  separate small program would change neither the messages nor the socket.
- The socket was tried on Windows only. On macOS the system does not report the process ID of the
  other end, so there the key alone decides, and the socket is a file whose folder is still to be
  chosen (R-NF-14); on Linux it has a name in the abstract namespace. Both are checked under O-95.

## Alternatives considered

- **CPython** — faster at calls and objects, and stable today; rejected by @greluc. It takes twice
  the memory, needs an answer of our own to every WASI call so that ordinary errors do not trap, and
  brings C code with the libraries it bundles.
- **Compiling the interpreter at every start** — no `unsafe` and nothing new to ship, but every
  script would wait for seconds and load the processors meanwhile.
- **One process for all scripts** — one compilation per start of the app, but one crash would end
  every script.
- **A store of compiled functions** — `wasmtime`'s way without `unsafe` still took 2.6 s per start.
- **Standard streams instead of the socket** — recommended by the spike: as fast, no dependency and
  no name that others can see; rejected by @greluc. Stop requests would share standard error with
  whatever a library writes there.
- **A separate program for the process** — smaller and without the app's hardware code, but a second
  program in every package to build, sign and keep at the same version.

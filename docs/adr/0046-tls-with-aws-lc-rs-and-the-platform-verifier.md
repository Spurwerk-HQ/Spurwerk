# ADR-0046 — TLS with the `aws-lc-rs` provider and the platform verifier

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-21.

- **Status:** Accepted on 2026-12-21 by @greluc
- **Date:** 2026-12-21
- **Deciders:** @greluc
- **Related:** O-14 · O-54 · O-12 · O-51 · O-87 · R-SEC-1 · R-SEC-4 · R-HW-26 · ADR-0025 · ADR-0029 ·
  ADR-0031 · ADR-0044 · [04](../plan/04-architecture.md) §9.1, §9.3, §10, §11 ·
  [TLS crypto provider and the verifier's network access (O-14, O-54)](https://github.com/Spurwerk-HQ/Spurwerk/issues/170)

## Context

Every TLS connection of the app goes through `rustls` with `ureq` (downloads D2, the update check
D3, Depot D7) or the JMRI WebSocket (D1, ADR-0031), and HTTPS cameras (D8, ADR-0044) need the same.
Depot requires TLS 1.3 with `X25519MLKEM768` (O-87).

Read at source on 2026-12-20 and checked again on 2026-12-21
([findings](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/rustls-providers-platform-verifier/docs/research/rustls-providers-platform-verifier.md)):

- `rustls` 0.23.49 enables `aws-lc-rs` by default and deprecates its *ring* provider, which has no
  post-quantum key exchange. `aws-lc-rs` 1.20.0 with `aws-lc-sys` 0.48.0 offers and prefers
  `X25519MLKEM768`; its `build.rs` compiles C and assembler. A non-FIPS build needs only a C
  compiler (clang-cl on Windows arm64), no CMake and no Go. On Windows x86-64 it assembles with NASM
  whenever NASM is found; without NASM, and with `AWS_LC_SYS_PREBUILT_NASM=1`, it takes prebuilt
  NASM objects from its repository, whose CI checks them against a build from source.
- The pure or nearly pure alternatives fall short: `rustls-graviola` 0.4.6 runs only on x86-64
  and aarch64 CPUs with required features and has no outside review; `rustls-pure` 0.15.6 verifies
  no RSA signatures and has no outside review.
- `rustls-platform-verifier` 0.7.1 has the operating system verify. On Windows it fetches CRLs,
  OCSP responses, missing intermediates and roots; on macOS it may fetch intermediates and
  revocation data, as Apple does not document its default policy; on Linux it fetches nothing and
  checks no revocation, verifying with `rustls-webpki` against the system's CA files. The crate
  has no switch that stops the fetching.

## Decision

1. `rustls` uses the `aws-lc-rs` provider, without the `fips` feature, on every target. Its native
   code has a row in the native-code register (04 §11).
2. On Windows x86-64 every build, the second build of O-51 included, sets
   `AWS_LC_SYS_PREBUILT_NASM=1` and runs without NASM on the path, which the build checks, so both
   builds take the same prebuilt objects. No tool joins the set of O-12.
3. Certificates are verified with `rustls-platform-verifier`, which uses the operating system's
   trust store as R-SEC-4 asks.
4. The fetches the operating system makes while it verifies are the approved data flow D9 (04
   §9.3): only during a TLS connection the user's settings or actions started, to the revocation
   and certificate addresses the certificate names and, on Windows, to Windows Update for roots,
   through the system's own proxy settings.
5. A connection to a pinned certificate is checked against the pin alone; the operating system
   does not verify it and fetches nothing.
6. On Linux no revocation is checked. R-SEC-4, 04 §9.1 and the user guide name this limit;
   Spurwerk fetches no revocation data of its own.

## Consequences

- Depot's key exchange is available, and the provider follows `rustls`'s default, which keeps the
  set of crates small and the code path the most used one.
- The app carries AWS-LC's C and assembler and, on Windows x86-64, prebuilt objects; a release of
  `aws-lc-sys` is read again before a build takes it in.
- A build machine with NASM on the path fails the check of rule 2 instead of producing a binary
  that differs from the second build.
- On Windows and macOS revocation is checked and incomplete chains still verify, at the price of
  requests the operating system makes to certificate authorities, which learn which certificate
  was checked. They use the system's proxy, while the app's own requests use none unless the user
  enters one (04 §10).
- Linux users get no revocation checking, as with most programs that use the system's CA files.
- ADR-0029 waits for no open point now; it is accepted on its own ticket. The JMRI backend uses
  TLS where JMRI offers it from the first build that has this provider (ADR-0031).

## Alternatives considered

- **`rustls-graviola`** — no C and no `build.rs`, but a CPU without its required features could
  not open any TLS connection, and its young code has no outside review.
- **`rustls-pure`** — no native code, but without RSA verification many servers and reverse
  proxies fail, and it has no outside review.
- ***ring*** — deprecated in `rustls` and without `X25519MLKEM768`, which Depot requires.
- **NASM from source on Windows x86-64** — no prebuilt objects, but a pinned NASM in every build
  adds a tool to O-12.
- **FIPS build** — no requirement asks for it, and it needs CMake and Go on every build.
- **A verifier of our own on `rustls-webpki` with the system's roots** — no fetches anywhere, but
  it loses revocation, chains whose server omits an intermediate and the system's trust decisions.
- **Bundled roots (`webpki-roots`)** — contradicts R-SEC-4, ages with the release and misses the
  certificate authorities of organisations.

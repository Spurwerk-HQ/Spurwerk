# Remaining crate candidates of 04 §10 at source

> **Doc type:** Historical record — research findings for
> [Remaining crate candidates of 04 §10 at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/195).
> Last reviewed: 2026-12-21.

## Question

Verify at source every candidate of 04 §10 that the M0 and M1 check
([Toolchain and crates for M0 and M1 at source](https://github.com/Spurwerk-HQ/Spurwerk/issues/64))
left out, including the crates used only after 1.0: version, licence in the files, `rust-version`,
native code and `build.rs`, `unsafe` surface, threads and connections of their own, advisories. Also
decide what winit's `wayland-csd-adwaita` brings.

## Method

Four read-only checks on 2026-12-21 against crates.io, the crates' repositories at their release
tags (or the default branch where no tag exists, as each section says), their documentation and the
RustSec advisory database. Nothing was downloaded or built. Key facts were checked again against the
crates.io API and RustSec on the same day.

## Answer

The decisions @greluc made on these findings on 2026-12-21 are in the resolution of the ticket and
in 04 §10 and §11. In short:

- HTTP client `ureq` 3.6.0 without defaults, HTTPS only, no cross-origin redirect, a proxy only when
  the user enters one.
- The package index signed with SLH-DSA in Minisign 2's format (ADR-0045, Proposed).
- `cpal`, `gilrs` and `faer` get approved native-code rows; `nusb`, `serialport` (without defaults)
  and `async-hid` fall under the system-bindings row.
- `nusb` and `mdns-sd` may start threads of their own, as 04 §5.4 names them.
- winit's `wayland-csd-adwaita` stays, with its Cantarell font.
- HEIC: a pure-Rust decoder first (ADR-0041 rule 1, changed while Proposed).
- MQTT and the HTTP server stay chosen after 1.0.


## Crate verification for ticket #195: USB, Noise, TLS, HTTP, discovery, signatures

All facts read on 2026-12-21 unless marked otherwise. Sources: the crates.io API
(`https://crates.io/api/v1/crates/<name>` and `.../<name>/<version>/dependencies`), the repository at the
release tag (`gh api repos/<owner>/<repo>/git/trees/<tag>?recursive=1` and
`https://raw.githubusercontent.com/<owner>/<repo>/<tag>/<path>`), GitHub releases, and the RustSec advisory
database (`https://github.com/rustsec/advisory-db/tree/main/crates/<name>`). No archive was downloaded, nothing
was built.

**`unsafe` method:** count of the token `unsafe` (regex `\bunsafe\b`) in every `src/**/*.rs` of the crate at the
tag, plus a search for `#![forbid(unsafe_code)]` / `#![deny(unsafe_code)]` at the file roots. A count includes
`unsafe` in doc text and attributes; it is a size indicator, not an audit.

The TLS providers and `rustls-platform-verifier` were researched in Spurwerk-HQ/Spurwerk#169 on 2026-12-20
(resolution comment; branch `research/rustls-providers-platform-verifier`, commit `9cbfd82`). Re-checked here only
for releases since then and for the columns #169 lacks.

### Table

| Crate | Latest stable (date) | Pre-release newer | `rust-version` | Licence (crates.io / files at tag) | `build.rs` | Native code | `unsafe` |
|---|---|---|---|---|---|---|---|
| `nusb` | 0.2.9 (2026-10-24) | – | 1.85 | Apache-2.0 OR MIT / `LICENSE-APACHE`, `LICENSE-MIT` (`v0.2.9`) | none | No C. System APIs: Linux usbfs/sysfs/netlink through `rustix` (raw syscalls, no libc); Windows WinUSB, cfgmgr32, registry through `windows-sys` (0.60–0.61, `windows-link`); macOS IOKit and CoreFoundation frameworks (`io-kit-sys` `build.rs` emits `cargo:rustc-link-lib=framework=IOKit`) | 346 tokens, all in the platform backends (macOS `iokit_c.rs` 137, Windows 77, Linux 38) and transfer buffers; no `forbid` |
| `x25519-dalek` | 3.0.0 (2026-07-06) | – | 1.85 | BSD-3-Clause / `x25519-dalek/LICENSE` (`x25519-3.0.0`) | none | none | 0 in `src/`; no `forbid` |
| ↳ `curve25519-dalek` | 5.1.0 (2026-11-29) | – | 1.85 | BSD-3-Clause / `LICENSE` | yes: selects `curve25519_dalek_bits` and backend (`serial`/`simd`) cfgs from target; no C | none | 38 at `curve25519-5.0.0`, in the AVX2/IFMA SIMD backends (no tag `curve25519-5.1.0` in the repository) |
| `chacha20poly1305` | 0.11.0 (2026-06-28) | – | 1.85 | Apache-2.0 OR MIT / `LICENSE-APACHE`, `LICENSE-MIT` (read at `master`, whose `Cargo.toml` says 0.11.0; the repository has no `chacha20poly1305/v0.11.0` tag) | none | none | 0 in the crate; `chacha20` 70 and `poly1305` 135 tokens in their SSE2/AVX2/AVX-512/NEON backends (read at `master`) |
| `sha2` | 0.11.3 (2026-11-30) | – | 1.88 | MIT OR Apache-2.0 (crates.io only) | not read | not read | not read |
| `snow` (tests only) | 0.10.3 (2026-12-01) | – | 1.87 | Apache-2.0 OR MIT / `LICENSE-APACHE`, `LICENSE-MIT` (`v0.10.3`) | yes: uses `rustc_version`; sets feature `nightly` only on a nightly compiler, warns on `sodiumoxide` | none with default features (pure-Rust resolver: aes-gcm, chacha20poly1305, blake2, sha2, curve25519-dalek); `ring` only with `ring-resolver` | 0 in `src/` |
| `rustls` | 0.23.49 (2026-12-11) | 0.24.0-dev.4 (2026-12-18) | 1.71 | Apache-2.0 OR ISC OR MIT / `LICENSE-APACHE`, `LICENSE-ISC`, `LICENSE-MIT` (`v/0.23.49`) | yes: only sets `read_buf` cfg on nightly with feature `read_buf` | none itself; default provider `aws-lc-rs` (C, see #169) | `#![forbid(unsafe_code)]` in `lib.rs` |
| `aws-lc-rs` / `aws-lc-sys` | 1.20.0 / 0.48.0 (2026-12-12) | – | 1.71.0 | `ISC AND (Apache-2.0 OR ISC)` / `aws-lc-sys`: `ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0)` (crates.io) | yes (#169) | C and assembler; prebuilt NASM objects for Windows x86-64 (#169) | not counted |
| `ring` | 0.17.14 (2025-03-11) | – | 1.66.0 | Apache-2.0 AND ISC (crates.io) | yes (#169) | C and assembler, precompiled objects for Windows (#169) | not counted |
| `rustls-graviola` / `graviola` | 0.4.6 (2026-12-04) | – | 1.85 / 1.89 | Apache-2.0 OR ISC OR MIT-0 on crates.io; the root `LICENSE` at `v/0.4.6` names Apache-2.0, **MIT** and ISC | none in the tree | inline `asm!` only; x86-64 and aarch64 only | `rustls-graviola`: 0; `graviola`: `unsafe` confined to its `low` module (comment in `lib.rs`: "`unsafe` is allowed only here"), lint `clippy::undocumented_unsafe_blocks` |
| `rustls-pure` | 0.15.6 (2026-11-30) | – | 1.89 | MIT / `LICENSE` ("Furnace Contributors") | none | none | `#![forbid(unsafe_code)]` |
| `rustls-platform-verifier` | 0.7.1 (2026-09-24) | – | 1.85 | MIT OR Apache-2.0 / `LICENSE-APACHE`, `LICENSE-MIT` (`v/0.7.1`) | none | Windows: `windows-sys` (CryptoAPI, `>=0.52,<0.62`); macOS: `security-framework`(-`sys`), `core-foundation`(-`sys`) → Security and CoreFoundation frameworks; Linux: `rustls-native-certs` + `rustls-webpki`, no system library | 31 tokens: Windows 26, Apple 1, Android 4 |
| `reqwest` | 0.13.5 (2026-09-08) | – | 1.85.0 | MIT OR Apache-2.0 (crates.io) | not read | default `rustls` feature pulls `aws-lc-rs` (C); `system-proxy` pulls `windows-registry` and macOS `system-configuration` | no `forbid`/`deny(unsafe_code)` in `lib.rs`; not counted |
| `ureq` | 3.6.0 (2026-12-05) | – | 1.85 | MIT OR Apache-2.0 / `LICENSE-APACHE`, `LICENSE-MIT` (`3.6.0`) | none | default `rustls` feature pulls `aws-lc-rs` (C); with `rustls-no-provider` none | `#![forbid(unsafe_code)]` |
| `hyper` | 1.13.1 (2026-12-07) | – | 1.63 | MIT (crates.io) | not read | none | no `forbid` in `lib.rs`; not counted |
| `hyper-util` | 0.1.22 (2026-12-09) | – | 1.85 | MIT (crates.io) | not read | `client-legacy` uses `libc`, `socket2`; `client-proxy-system` uses `windows-registry`, `system-configuration` | no `forbid` in `lib.rs`; not counted |
| `hyper-rustls` | 0.27.11 (2026-12-15) | – | 1.85 | Apache-2.0 OR ISC OR MIT (crates.io) | not read | default `aws-lc-rs` (C) | no `forbid` in `lib.rs`; not counted |
| `mdns-sd` | **0.23.1** (2026-12-18) | – | 1.71.0 | Apache-2.0 OR MIT / `LICENSE-APACHE`, `LICENSE-MIT` (`v0.23.1`) | none | none; `mio`, `socket2`, `socket-pktinfo` 0.4.3 (MIT), `if-addrs` ^0.15 (MIT OR BSD-3-Clause) use `libc` / `windows-sys` 0.61 | `#![forbid(unsafe_code)]`, 0 tokens; its socket dependencies not counted |
| `minisign-verify` | **0.3.2** (2026-12-10) | – | 1.80 | MIT / `LICENSE`: MIT, plus the ISC licence of rust-crypto for `blake2b.rs`, `cryptoutil.rs`, `curve25519.rs`, `ed25519.rs` (`0.3.2`) | none | none; no dependencies | `#![forbid(unsafe_code)]` in `base64.rs` and `crypto/sha256.rs`; 0 tokens in `src/` |
| `minisign` | **0.11.0** (2026-12-10) | – | not set (edition 2018) | MIT / `LICENSE`: MIT plus ISC (rust-crypto) for `src/crypto` (`0.11.0`) | none | none; deps `scrypt` 0.12, `sha2` 0.11, `ct-codecs` 1.1.8, `getrandom` 0.4, `rpassword` 7.5.5 (Apache-2.0; `libc` / `windows-sys` 0.61 for the terminal) | 0 tokens in `src/` |

None of these crates is yanked at the versions named; all `rust-version`s are at most 1.101.

### Notes per crate

#### `nusb` 0.2.9
- README at `v0.2.9`: pure Rust, no libusb, and "a global event loop thread that is started when opening the
  first device". On Windows it also has a `threadpool.rs` backend. The crate therefore starts threads of its own,
  which AGENTS.md ("Only the binary creates runtimes, pools and threads") should name as an accepted exception, or
  `transport` must own the only call that opens a device.
- Runtime features: none by default; `tokio` or `smol` optional. Recommend no features (blocking API plus
  `MaybeFuture`), or `tokio` if `transport` drives it from the shared I/O runtime.
- Windows: `windows-sys` 0.61 uses `windows-link` (`raw-dylib`), so no `windows_*_msvc` import libraries; with 0.60
  it would pull `windows-targets` 0.53 import libraries. `Cargo.lock` should resolve 0.61.
- For the §11 system-bindings row: Linux nothing linked (raw syscalls via `rustix`/`linux-raw-sys`), Windows
  WinUSB/SetupAPI/cfgmgr32/advapi32 through `windows-sys`, macOS IOKit and CoreFoundation frameworks.
- No network. No RustSec advisory.

#### Noise: `x25519-dalek` 3.0.0, `chacha20poly1305` 0.11.0, `sha2` 0.11.3
- Unchanged since 04 §10. **`chacha20poly1305`'s default features are `alloc` and `getrandom`**: the row's
  "without an allocator" needs `default-features = false` (then no features; add `zeroize` if wanted).
  `x25519-dalek` defaults (`precomputed-tables`, `zeroize`) need no allocator; `getrandom` is off by default.
- `x25519-dalek` 3.0.0 requires `curve25519-dalek ^5.0.0`. RUSTSEC-2026-0620 (2026-11-29, AVX-512 scalar
  multiplication bug) is patched in `>= 5.1.0`: `Cargo.lock` must take 5.1.0.
- `chacha20poly1305` has no release tag in RustCrypto/AEADs; licence files read at `master`.

#### `snow` 0.10.3 (test only)
- RUSTSEC-2026-0626 (2026-11-30, `HandshakeState` rollback) is patched in `>= 0.10.2`; 0.10.3 is fine.
- Default features are pure Rust. Keep defaults (no `ring-resolver`).

#### `rustls` and providers
- No stable release since #169: `rustls` 0.23.49, `aws-lc-rs` 1.20.0 / `aws-lc-sys` 0.48.0, `ring` 0.17.14,
  `graviola` 0.4.6, `rustls-pure` 0.15.6, `rustls-platform-verifier` 0.7.1 are still the latest. New since then:
  only the pre-release `rustls` 0.24.0-dev.4 (2026-12-18), not a candidate.
- RustSec for `rustls` 0.23: RUSTSEC-2026-0285 (patched `>= 0.23.45`), -0346 to -0349 (patched `>= 0.23.46`);
  0.23.49 is clear. `rustls-webpki` RUSTSEC-2026-0382 patched `>= 0.103.16`; latest 0.103.17.
- Licence discrepancy: `graviola`'s crates.io SPDX says `MIT-0`, its `LICENSE` says MIT. Both are GPL-compatible;
  `deny.toml` must allow whichever expression cargo-deny reads (`MIT-0` from the manifest).
- `aws-lc-sys` carries seven SPDX terms including `MIT-0`; all GPL-compatible.

#### HTTP client (04 §10 "Opens no connection beyond the request")
- **`reqwest` 0.13.5** defaults: `default-tls` (= `rustls` with `aws-lc-rs` and `rustls-platform-verifier`),
  `charset`, `http2`, `system-proxy` (reads the Windows registry and macOS SystemConfiguration proxy settings;
  `auto_sys_proxy: true` in `async_impl/client.rs`). Redirects follow `redirect::Policy::default()` (up to 10, to
  any host). Needs `tokio`. Largest tree.
- **`ureq` 3.6.0** defaults: `rustls` (= `aws-lc-rs` + `webpki-roots`) and `gzip`. In `src/config.rs`:
  `proxy: Proxy::try_from_env()`, `max_redirects: 10`, `redirect_auth_headers: Never`, idle pool 10 (3 per host),
  `https_only: false`. Blocking, no runtime, no threads of its own, `#![forbid(unsafe_code)]`, no `build.rs`.
  Optional `platform-verifier` and `rustls-no-provider` features exist.
- **`hyper` 1.13.1 + `hyper-util` 0.1.22 + `hyper-rustls` 0.27.11**: no redirects and no proxy unless we build
  them; `hyper-rustls` defaults to `aws-lc-rs` and `rustls-native-certs`. Most code of our own to write
  (redirect, timeouts, body limits).
- All three resolve names through the OS resolver (DNS query to the configured resolver) and, with
  `rustls-platform-verifier` on Windows/macOS, the OS may fetch CRLs/OCSP/intermediates (#169, O-54).
- With defaults, **none of the three holds the 04 §10 sentence**: `reqwest` and `ureq` follow redirects to other
  hosts and honour proxy settings (`reqwest` also the system proxy). Recommendation: `ureq` 3.6.0 with
  `default-features = false, features = ["rustls-no-provider"]` (+ `platform-verifier` if O-54 keeps it, +
  `gzip` only if a server needs it), `max_redirects(0)` or a same-origin check of our own, an explicit proxy
  decision (none, or the user's setting) instead of `try_from_env`, `https_only(true)`, and the provider chosen
  under O-14. Whether proxies count as "beyond the request" is an owner decision.

#### `mdns-sd` 0.23.1 (04 §10 says 0.22.1)
- Releases since 0.22.1: 0.23.0 (2026-12-14, breaking: `browse()` no longer reports subtypes; new
  `browse_with()`), 0.23.1 (2026-12-18, conflict-detection fix).
- `ServiceDaemon::new()` (`src/service_daemon.rs`, `new_with_port`): spawns one thread `mDNS_daemon`, binds UDP
  `0.0.0.0:5353` and `[::]:5353` with `SO_REUSEADDR` (and `SO_REUSEPORT` on Unix), and joins `224.0.0.251` /
  `ff02::fb` on **every interface, loopback included** (`if_selections = vec![]` with the comment "Enable
  everything, including loopback interfaces"). It rescans interfaces every 5 s
  (`IP_CHECK_INTERVAL_IN_SECS_DEFAULT = 5`). While it runs it receives and caches all mDNS traffic on the segment;
  `accept_unsolicited` is `false` by default.
- It sends queries for `browse`/`resolve_hostname`/`verify` and announcements/answers only for services passed
  to `register` (read from the API docs and the command handling; not traced line by line).
- Controls: `disable_interface` / `enable_interface` (`IfKind`, or an `IfPredicate`), `set_ip_check_interval`,
  `shutdown()`. To meet D5/D6: create the daemon when the dialog opens and `shutdown()` it when it closes; for
  `server`, a separate daemon only while the advertisement switch is on; restrict interfaces to the LAN the user
  enabled. The own thread is the same AGENTS.md question as `nusb`.
- Features: default `async` (flume async) and `logging`. Recommend `default-features = false, features =
  ["logging"]` unless `recv_async` is used.
- Requires `if-addrs ^0.15` while `if-addrs` 0.16.0 (2026-12-07) is out: two versions only if something else
  needs 0.16.

#### Signatures: `minisign-verify` 0.3.2, `minisign` 0.11.0 (04 §10 says 0.3.0 / 0.10.0)
- Minisign 2.0.0 (C tool, 2026-12-05) added **SLH-DSA-SHA2-128s** signatures: keys `minisign2.pub`/`.key`,
  signatures `<file>.minisig2`; Minisign 0.12 and older cannot verify them. `minisign` 0.11.0 (Rust,
  2026-12-10) makes SLH-DSA the default `KeyAlgorithm` and changes its API (`KeyAlgorithm` argument, `TryFrom`
  conversions). `minisign-verify` 0.3.1/0.3.2 (2026-12-10) add the SLH-DSA verifier and "Verify Minisign 2
  signatures" (commit list `0.3.0...0.3.2`); still no dependencies.
- ADR-0024 and the 04 §6.1 row "minisign signature" do not say which algorithm. Needs an owner decision: Ed25519
  (compatible with every minisign) or SLH-DSA (post-quantum, larger signatures), and the file name of the
  signature beside the index.
- `minisign`'s `rpassword` (terminal password prompt) matters only in the index build; the build must sign
  without a prompt.

### Deviations from 04 §10 / §11

1. `mdns-sd` 0.22.1 → **0.23.1** (breaking browse API in 0.23.0); joins multicast on all interfaces incl.
   loopback, binds 5353 on all addresses, rescans every 5 s, starts its own thread.
2. `minisign-verify` 0.3.0 → **0.3.2**, `minisign` 0.10.0 → **0.11.0**; Minisign 2 / SLH-DSA format choice open.
3. Noise row: `chacha20poly1305` needs `default-features = false` to be "without an allocator";
   `curve25519-dalek` must be ≥ 5.1.0 (RUSTSEC-2026-0620).
4. HTTP client row: no candidate holds "no connection beyond the request" with defaults (redirects, proxy from
   env / system); `ureq` 3.6.0 recommended with the settings above.
5. §11: `nusb` needs no C and no import libraries (with `windows-sys` 0.61), only framework links on macOS; it
   can go into the system-bindings row. `nusb` and `mdns-sd` start threads of their own.
6. TLS: nothing new since #169 except `rustls` 0.24.0-dev.4 (pre-release); `graviola` licence text vs SPDX
   (`MIT` vs `MIT-0`).

### Not verified

- Line-by-line audit of `unsafe`; counts for `reqwest`, `hyper`, `hyper-util`, `hyper-rustls`, `aws-lc-rs`, `ring`,
  `socket-pktinfo`, `if-addrs`, `mio`, `sha2` were not made.
- `build.rs` of `reqwest`, `hyper`, `hyper-util`, `hyper-rustls`, `sha2` not read.
- `chacha20poly1305` 0.11.0, `chacha20`, `poly1305` read at `master`, not at a release tag (none exists);
  `curve25519-dalek` read at `curve25519-5.0.0`, not 5.1.0.
- That `mdns-sd` sends nothing beyond queries when no service is registered (inferred from the API and command
  handling, not traced through all code paths).
- `nusb`'s behaviour in the Flatpak sandbox and on Windows arm64.
- Licences of `reqwest`, `hyper`, `hyper-util`, `hyper-rustls`, `sha2`, `aws-lc-*`, `ring` read from crates.io
  only, not from the files at the tag.
- Whether a Minisign 2 format specification is published beyond the release notes and source.

## Ticket #195 — group "devices, media, CAD and maths": findings

Read on 2026-12-21. Sources: the crates.io API (`/api/v1/crates/<name>` and `/<version>/dependencies`, generic
User-Agent), the repositories at the release tag through the GitHub API (`gh api repos/<o>/<r>/contents/...?ref=<tag>`),
the GitLab API (gilrs) and the Codeberg API (faer). Nothing was downloaded, cloned or built.

**`unsafe` method:** every `.rs` file under the crate's `src/` at the release tag was fetched through the API and the
word `unsafe` counted with the regex `\bunsafe\b` (tokens), `unsafe\s*\{` (blocks), `unsafe fn`, `unsafe impl`;
`#![forbid(unsafe_code)]` / `#![deny(unsafe_code)]` looked for in the crate root. Counts include comments and doc text.

Judged against 04 §10/§11 and `AGENTS.md` ("Supply chain", "Privacy gate", "Third-party code and data") on
`origin/main` of `Spurwerk-HQ/Spurwerk`.

### Summary table

| Crate | Latest stable (date) | `rust-version` | Licence (crates.io / repo file) | `build.rs` | Native code (default tree) | `unsafe` | Verdict |
|---|---|---|---|---|---|---|---|
| `cpal` | 0.18.2 (2026-08-16) | 1.85 | Apache-2.0 / `LICENSE` (Apache-2.0) at `v0.18.2` | sets `cfg(asio)` if `CPAL_ASIO_DIR` is set; nothing else | Linux: `alsa` 0.11.0 → `alsa-sys` 0.4.0 (`links = "alsa"`, links `libasound` found by pkg-config); Windows: `windows` 0.62 (WASAPI, `windows-link` raw-dylib, no import libs); macOS: `objc2-*` → CoreAudio/AudioToolbox frameworks | no forbid; 203 tokens, 151 blocks (FFI: WASAPI, CoreAudio, ALSA) | Recommend, needs §11 row |
| `rodio` | 0.23.0 (2026-10-11) | 1.87 | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` | none | only through `cpal`; decoders through `symphonia` 0.5 (MPL-2.0, pure Rust) | 1 token | Optional layer over cpal |
| `tinyaudio` | 2.0.0 (2025-11-15) | 1.56 | MIT / `LICENSE` | — | `alsa-sys` 0.3 (default), `coreaudio-sys` (bindgen at build time), `winapi` DirectSound | not counted | Not recommended |
| `gilrs` / `gilrs-core` | 0.11.2 / 0.6.8 (2026-05-30) | 1.84.0 / 1.80.0 | Apache-2.0/MIT / root `LICENSE-APACHE`, `LICENSE-MIT` at tag `gilrs-core-v0.6.8` | `gilrs`: filters the bundled `SDL_GameControllerDB/gamecontrollerdb.txt` (Zlib) for the target platform; no compile, no download | Linux: `libudev-sys` 0.1.4 (`links = "libudev"`, pkg-config, links `libudev`; build.rs runs `rustc` on a probe); Windows: `windows` (Windows.Gaming.Input, default `wgi`); macOS: `objc2-io-kit` (IOKit HID) | `gilrs-core`: 83 tokens (Linux evdev/udev 56, macOS 23) | Recommend, needs §11 row |
| `async-hid` | 0.5.3 (2026-06-11) | not declared (edition 2021) | MIT / `License.md` (MIT) at commit `1d34435` (no tags) | none | none bundled; Linux hidraw via `nix`, Windows Win32 HID / WinRT via `windows` 0.61, macOS IOHIDManager via `objc2-io-kit` | 92 tokens, 65 blocks (Win32 and IOKit FFI) | Recommend for stop devices, needs §11 row |
| `hidapi` | 2.6.7 (2026-08-27) | not declared | MIT; `build.rs` carries a GPL-3.0-or-later header | compiles the C library hidapi (submodule `libusb/hidapi`) with `cc` on macOS always, on Windows and Linux unless `windows-native` / `linux-native` | C hidapi (GPL-3.0 / BSD / HIDAPI licence, user's choice); `libudev` on Linux | 101 tokens | Not recommended (C on macOS) |
| `hidapi-rusb` | 1.3.3 (2023-11-24) | — | MIT | C hidapi + `rusb`/libusb | C | — | Not recommended (stale, C) |
| `nusb` HID | 0.2.9 (2026-10-24) | 1.85 | Apache-2.0 OR MIT | none | none bundled | 346 tokens | Unsuitable for HID (see note) |
| `libheif-rs` / `libheif-sys` | 3.1.0 / 5.4.0+1.23.7 (2026-12-18) | 1.82.0 / — | MIT (bindings) | `system-deps` (pkg-config) on Linux/macOS, `vcpkg` on Windows, `embedded-libheif` builds vendored libheif with CMake; optional bindgen | libheif 1.23.7 (C++, LGPL-3.0-or-later) + libde265 1.1.3 (C++, LGPL-3.0-or-later) | FFI | Possible, heavy (see HEIC) |
| `heic-decoder` | 0.1.1 (2026-10-20) | 1.90 | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` at `v0.1.1` | none | none (deps `rayon`, `thiserror`) | `#![forbid(unsafe_code)]`, 0 tokens | Pure-Rust candidate |
| `heif-oxide` | 0.3.0 (2026-12-20) | 1.88 | MIT OR Apache-2.0 / both files at `v0.3.0` | none | none; HEVC via `rust_h265` 0.4.1 | crate forbids; `rust_h265`: 41 tokens (`shared.rs`, `cu_tree.rs`) | Pure-Rust candidate |
| `heic-rs` | 0.1.5 (2026-11-21) | 1.85 | MIT OR Apache-2.0 / both files at `v0.1.5` | none | none (`rayon` optional) | `#![forbid(unsafe_code)]`, 2 tokens (in docs) | Pure-Rust candidate |
| `heic` (imazen) | 0.2.1 (2026-12-09) | 1.89 | **AGPL-3.0-only OR LicenseRef-Imazen-Commercial** / `LICENSE-AGPL3`, `LICENSE-COMMERCIAL` | yes (not read) | optional OS back ends | — | **Rejected** (licence) |
| `dxf` | 0.6.2 (2026-10-03) | not declared (edition 2021) | MIT / `LICENSE.txt` at `v0.6.2` | `build/build.rs` generates Rust from the XML in `spec/` with `xmltree`; no compile, no download | none | 0 tokens | Recommend |
| `gltf` (+`gltf-json`, `gltf-derive`) | 1.4.1 (2024-05-10) | 1.61 | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` | none | none | 0 tokens (`src/`, `gltf-json/src/`) | Recommend without default features |
| `faer` | 0.24.4 (2026-06-24) | 1.84.0 | MIT / `LICENSE` at tag `faer-v0.24.4` (Codeberg) | none in `faer` | **generated x86-64 assembler** through `pulp` 0.22.3 (always on x86-64) and `private-gemm-x86` 0.1.22 (with `std`) | 1178 tokens in `faer/src`; `pulp` 1638; `gemm-common` 271; `private-gemm-x86` 70 | Needs §11 row or an alternative |

All `rust-version` values found are ≤ 1.101. No yanked latest versions. No pre-release newer than the stable versions
above was a candidate except `nix` 0.32.0 (indirect only).

### Notes per area

#### Audio output (`audio`, R-CTL-14, R-SIM-14)

- **`cpal` 0.18.2** — <https://crates.io/api/v1/crates/cpal>, repo `RustAudio/cpal` tag `v0.18.2` (pushed
  2026-12-19, 126 open issues, not archived). `default = []`. Backends always compiled per OS: ALSA on Linux, WASAPI on
  Windows, CoreAudio on macOS (`src/host/mod.rs`).
  - **Linux:** `alsa` ^0.11 resolves to 0.11.0 (2025-12-26), which requires `alsa-sys` ^0.4 → 0.4.0 (MIT,
    `links = "alsa"`). `alsa-sys` 0.4.0 `build.rs` only probes `alsa` with pkg-config (dynamic, `statik(false)`); the
    binary is **linked** against `libasound.so.2`, not loaded with `dlopen`. (Newer `alsa-sys` 0.6.1 additionally
    compiles a C probe with `cc` on 32-bit glibc; not in cpal's tree.) PulseAudio and PipeWire are reached through
    the ALSA plugins of the system. Optional features `pulseaudio` (pure-Rust `pulseaudio` 0.3.2 client, MIT; would
    connect to whatever `PULSE_SERVER` names, possibly TCP — privacy-gate note), `pipewire` (`pipewire` 0.10.1 →
    `libspa`/`pipewire-sys`, C via `cc` and `system-deps`), `jack`, `realtime` (`audio_thread_priority`, `realtime-dbus`
    talks to D-Bus) — leave all off.
  - **Windows:** `windows` 0.62 → `windows-core` 0.62.2 → `windows-link` 0.2 (raw-dylib; no prebuilt
    `windows_*_msvc` import libraries). Feature `asio` pulls `asio-sys`, whose `build.rs` **downloads the Steinberg
    ASIO SDK** (`ASIO_SDK_URL = "https://www.steinberg.net/asiosdk"`) and compiles C++ — must stay off.
  - **macOS:** `coreaudio-rs` 0.14.2 (no defaults) and `objc2-core-audio`, `objc2-audio-toolbox` etc. 0.3 (Zlib OR
    Apache-2.0 OR MIT) bind CoreAudio and AudioToolbox; same objc2 family as the already approved UI row.
  - No network on its own with default features. Recommended: `cpal = { version = "0.18.2" }` (no features).
- **`rodio` 0.23.0** — defaults `playback, recording, flac, mp3, mp4, vorbis, wav, dither`; decoders via
  `symphonia` ^0.5.5 (MPL-2.0, combinable with GPL-3.0-or-later; latest `symphonia` is 0.6.1, rodio still on 0.5).
  If used: `default-features = false, features = ["playback", "wav"]` (plus `vorbis`/`flac` only if the sound format
  needs it). `recording` is not needed.
- **`tinyaudio` 2.0.0** — last release 2025-11-15; `alsa-sys` ^0.3 by default, `coreaudio-sys` (runs bindgen against
  the macOS SDK at build time), Windows DirectSound through `winapi`. Not recommended.
- Others seen, not checked in depth: `kira` 0.12.6 (MIT OR Apache-2.0, on cpal), `web-audio-api` 1.8.0 (MIT), `sdl2`
  (C SDL2).

#### Game-controller input (`input-controllers`, R-CTL-20)

- **`gilrs` 0.11.2 / `gilrs-core` 0.6.8** — GitLab `gilrs-project/gilrs`, tags `v0.11.2` and `gilrs-core-v0.6.8`
  (2026-05-30), project active (last activity 2026-12-20). Default feature `wgi`.
  - **Linux:** evdev ioctls through `nix` 0.31 and `libc`; enumeration and hot-plug through `libudev-sys` 0.1.4
    (last release 2018-01-07, repo last pushed 2024-02-28): `links = "libudev"`, pkg-config `find_library("libudev")`,
    and its `build.rs` invokes `rustc` on a generated probe linking `-l udev` to detect `udev_hwdb_new`. So the binary
    is **linked** against `libudev.so.1`. In a Flatpak (`/.flatpak-info` present) or with `GILRS_DISABLE_UDEV`,
    `gilrs-core` falls back to `inotify` on `/dev/input` (`src/platform/linux/gamepad.rs`); the Flatpak needs device
    access to `/dev/input` (`--device=input` or `--device=all`; manifest permission not verified).
  - **Windows:** Windows.Gaming.Input through `windows` (>=0.44, <=0.62); `xinput` feature (`rusty-xinput` loads
    `xinput*.dll` at run time) is the alternative. Keep default `wgi`.
  - **macOS:** IOKit HID through `objc2-io-kit` 0.3 and `objc2-core-foundation`.
  - **Embedded data:** `gilrs/build.rs` filters SDL's `gamecontrollerdb.txt` (repo `mdqinc/SDL_GameControllerDB`,
    Zlib, verified via its `LICENSE`) into `OUT_DIR`; the mappings end up in the binary. Zlib is compatible; it is
    third-party data shipped in the app and needs its notice.
  - No network. Recommended: `gilrs = "0.11.2"` with default features.

#### Stop-device input (`input-stop-devices`, R-SAFE-10)

- **Windows restriction (affects every library):** Windows opens HID top-level collections of keyboards (usage page
  0x01, usage 0x06–0x07) and mice **exclusively** for the system; game controllers and consumer controls are shared
  (<https://learn.microsoft.com/en-us/windows-hardware/drivers/hid/top-level-collections-opened-by-windows-for-system-use>,
  updated 2025-07-18). A foot switch or push button that enumerates as a keyboard therefore cannot be read through
  the HID API on Windows; one that reports as a game controller, consumer control or vendor-defined collection can.
  This should shape the device list of R-SAFE-10.
- **`async-hid` 0.5.3** — MIT (`License.md`), no `build.rs`, no C. Backends: Linux `hidraw` (via `nix` 0.29: fs,
  ioctl, socket; hot-plug from kernel uevents in `src/backend/hidraw/uevent.rs`, no libudev), Windows Win32 HID
  (default `win32`) or WinRT (`winrt`), macOS IOHIDManager (`objc2-io-kit`, `dispatch2`, `block2`). 92 `unsafe`
  tokens, all in the platform back ends. Repo has no tags; 0.5.3 = commit `1d3443591f4a` (2026-06-11); `main` is
  already at 0.6.0 (unreleased, adds open options and fixes Win32 buffer lifetime on cancel, 2026-11). Single
  maintainer, 5 open issues. Pulls `windows` 0.61 while `cpal` pulls 0.62 (two versions in the tree). Recommended:
  `async-hid = { version = "0.5.3", default-features = false, features = ["win32", "tokio"] }` (whether `tokio`
  replaces `async-io` cleanly on Linux not verified). Flatpak needs `/dev/hidraw*` (`--device=all`).
- **`hidapi` 2.6.7** — default features `linux-static-hidraw, illumos-static-libusb`: compiles `etc/hidapi/linux/hid.c`
  with `cc` and links `libudev`; on Windows compiles `etc/hidapi/windows/hid.c` unless `windows-native`; on **macOS
  always compiles** `etc/hidapi/mac/hid.c` and links IOKit, CoreFoundation, AppKit. C hidapi is licensed GPL-3.0 /
  BSD-style / original HIDAPI licence at the user's choice (`LICENSE.txt` of `libusb/hidapi` at the submodule commit
  `ff67c77`). The crate states MIT on crates.io and `LICENSE.txt`, but its `build.rs` carries a GPL-3.0-or-later header
  (compatible, but inconsistent). No tags on GitHub; 2.6.7 = commit `8729463f8a96`.
- **`hidapi-rusb` 1.3.3** — last release 2023-11-24, C hidapi plus libusb through `rusb`. Not recommended.
- **`nusb` 0.2.9** — its own crate docs (`src/lib.rs` at `v0.2.9`) say that for standard classes such as HID it is
  "probably not the library you're looking for"; on Windows it needs the WinUSB driver bound to the device, and
  devices with a kernel driver are not accessible. Not usable for off-the-shelf HID push buttons; stays the Spurwerk
  Link crate.

#### HEIC decoding (ADR-0041 rule 1)

- **`libheif-rs` 3.1.0 / `libheif-sys` 5.4.0+1.23.7** — MIT bindings. libheif 1.23.7 (2026-10-26) and libde265 1.1.3
  (2026-09-14): `COPYING` of each says the library is under the GNU LGPL (version 3 text), and the file headers say
  "either version 3 of the License, or (at your option) any later version" → **LGPL-3.0-or-later**, combinable with
  GPL-3.0-or-later. `libheif-sys` finds a system libheif (≥ 1.17) through `system-deps`/pkg-config, on Windows
  through `vcpkg`; `embedded-libheif` builds vendored libheif with CMake, but per its README "doesn't have statically
  linked it dependencies, such as libde265". So every platform needs libheif and libde265 shipped or installed: C++
  code, CMake/vcpkg in the build, Homebrew-style packaging on macOS. libheif's README also notes its own security
  limits (overridable by `LIBHEIF_SECURITY_LIMITS=off` in the environment).
- **Pure-Rust decoders now exist** (contradicts the premise of ADR-0041 rule 1 and 04 §11 that HEIC needs native code,
  as #185 already noted):
  - `heic-decoder` 0.1.1 (repo `Multipad-cyber/heic-decoder-rust`, last push 2026-11-14): `#![forbid(unsafe_code)]`,
    two dependencies, README claims 62/63 Nokia HEIF conformance files, bit-exact against HM, a 268-megapixel limit
    checked before allocation. One release line, young.
  - `heif-oxide` 0.3.0 (repo `dan335/heif-oxide`, released 2026-12-20, ~1 M downloads): forbids `unsafe`, configurable
    `Limits` (`max_pixels`, `max_grid_tiles`); HEVC from `rust_h265` 0.4.1 (MIT OR Apache-2.0, README: 147/147 JCT-VC
    HEVC_v1 vectors, fuzzed, resource limits; 41 `unsafe` tokens in `src/shared.rs` and `src/cu_tree.rs`).
  - `heic-rs` 0.1.5 (repo `tbraun96/heic-rs`, ~611 k downloads): `#![forbid(unsafe_code)]`, README says no `unsafe` in
    the whole chain, own HEVC decoder, has `deny.toml` and fuzz targets.
  - Also listed, not checked: `zune-heic` 0.5.1 (MIT OR Apache-2.0 OR Zlib), `heifer` 1.7.0 (MIT OR Apache-2.0,
    claims no unsafe; default features include an encoder and AVIF), `rusty_h265` 1.0.0 (Apache-2.0, `unsafe` only in
    `rusty_h265-accel`).
  - `heic` 0.2.1 (imazen) is **AGPL-3.0-only OR commercial** — not combinable under ADR-0004's rules (a "-only"
    licence that would bind the whole product to version 3, plus the AGPL network clause); rejected.
- **HEVC patents:** unchanged by the choice of language. #185 (comments read 2026-12-20) reports HEVC Advance royalties
  "upon the Sale" per copy of HEVC software and the Access Advance (ex Via LA) pool with a 100,000-unit free tier, and
  that no page read addresses free software distributed without charge. Any decoder above, native or pure Rust,
  sits under the same pools; 04 has no HEVC patent note beyond ADR-0041's consequence line and the HEIF row in
  04 §6.1.
- Recommendation for the owner's decision (not made here): a new ADR could replace "native decoder" in rule 1 by
  "decoder chosen at source", preferring a pure-Rust decoder that forbids `unsafe` (`heic-decoder` or `heic-rs`), which
  would need no §11 row; the patent question stays open either way.

#### CAD and maths

- **`dxf` 0.6.2** — MIT (`LICENSE.txt`), no `unsafe` in `src/`, `build/build.rs` generates entity/header/table code
  from the project's own XML in `spec/` (no download). Dependencies pure Rust: `byteorder`, `chrono` (with `serde`
  feature forced), `encoding_rs`, `enum_primitive`, `image` 0.25 (`bmp` only), `itertools`, `num`, `uuid` (`v4` →
  `getrandom`). Only feature: `serialize`. Repo active (last commit 2026-12-20: "return an error for out-of-range
  header dates", unreleased after 0.6.2 — a panic/error fix relevant to untrusted input). No size or count limits
  seen in the README; the importer must bound input itself (fuzz target per AGENTS.md).
- **`gltf` 1.4.1** — last release 2024-05-10 (repo last pushed 2026-05-11 with an unreleased "fix-panics" merge,
  94 open issues). No `build.rs`, no `unsafe`. Defaults `import, utils, names`; `import` pulls `image` (jpeg, png),
  `base64` 0.13 and `urlencoding` and resolves `file:`/relative URIs from the file system (no network; absolute
  `file:` paths in an untrusted asset are a path-traversal concern). Recommended:
  `gltf = { version = "1.4.1", default-features = false, features = ["utils", "names"] }` (plus the KHR extensions
  needed), with buffers and images resolved by our own code under limits. Maintenance is a risk: no release for
  19 months.
- **`faer` 0.24.4** — MIT, Codeberg `sarah-quinones/faer` tag `faer-v0.24.4` (repo updated 2026-10-22, 39 open
  issues). No `build.rs` in `faer` itself. Defaults `std, rayon, sparse-linalg, rand, npy`. `unsafe`: 1178 tokens in
  `faer/src`, no forbid.
  - **Assembler:** `pulp` 0.22.3 (always a dependency) has a `build.rs` that on x86-64 writes masked load/store
    routines as text into `OUT_DIR/x86_64_asm.rs` inside `core::arch::global_asm!`, and `pulp/src/x86.rs`,
    `x86/v4.rs`, `aarch64.rs` use inline `asm!`. `private-gemm-x86` 0.1.22 (enabled by faer's `std`) has an 81 KB
    `build.rs` that generates x86-64 matmul micro-kernels into `asm.s`, included through `global_asm!`. No C compiler
    and no download, but this is assembler under AGENTS.md's native-code definition → a §11 row with @greluc's
    approval, or an alternative. `nano-gemm` generates Rust with `core::arch` intrinsics (no asm). `gemm` 0.19.0
    (2025-11-14): 271 tokens in `gemm-common`.
  - Recommended if kept: `faer = { version = "0.24.4", default-features = false, features = ["std", "linalg",
    "sparse"] }` (drops `rand`, `npy`, `rayon`; `std` still brings `private-gemm-x86`). Without `std`,
    `private-gemm-x86` drops out but `pulp`'s assembler stays.
  - Alternative seen, not verified at depth: `nalgebra` 0.35.0 (Apache-2.0, `rust-version` 1.89.0) with
    `nalgebra-sparse` 0.12.0 and `matrixmultiply` 0.3.11 (code search found no `asm!` in its repo).

### Deviations from 04 §10 and §11

1. **Audio output row:** can now name `cpal` 0.18.2 without features; §11 needs a row: Linux links `libasound.so.2`
   (`alsa-sys` 0.4.0, `links = "alsa"`), Windows WASAPI through `windows` 0.62/`windows-link`, macOS CoreAudio and
   AudioToolbox through `objc2` 0.3 crates. `asio` must stay off (its `build.rs` downloads the ASIO SDK).
2. **Game-controller row:** `gilrs` 0.11.2 (default `wgi`); §11 row: Linux links `libudev.so.1` through
   `libudev-sys` 0.1.4 (2018, unmaintained), Windows.Gaming.Input, macOS IOKit; SDL_GameControllerDB (Zlib) data
   compiled in needs a third-party notice. 04 §11's "system libraries on Linux" undersells Windows and macOS bindings.
3. **Stop-device row:** `async-hid` 0.5.3 is a pure-Rust candidate for M5; `nusb` (named for USB in 04 §10) cannot
   read HID devices; `hidapi` compiles C on macOS always. New constraint: Windows reserves keyboard and mouse HID
   collections, so keyboard-type foot switches cannot be stop devices on Windows.
4. **HEIC (ADR-0041 rule 1, 04 §11 candidate list):** pure-Rust decoders that forbid `unsafe` exist
   (`heic-decoder` 0.1.1, `heif-oxide` 0.3.0, `heic-rs` 0.1.5); libheif + libde265 are LGPL-3.0-or-later C++ with
   CMake/vcpkg/system packaging. `heic` 0.2.1 is AGPL-3.0-only and excluded. Changing "native decoder" needs a new
   ADR by @greluc. HEVC patent position unchanged.
5. **`dxf` 0.6.2, `gltf` 1.4.1:** versions confirmed current; `gltf` should drop default `import`; both have
   unreleased robustness fixes on their default branches; `gltf` has had no release since 2024-05-10.
6. **`faer` 0.24.4:** version confirmed, but its tree contains generated x86-64 assembler (`pulp` 0.22.3 always,
   `private-gemm-x86` 0.1.22 with `std`) and heavy `unsafe` → needs a §11 row with approval, or an alternative such as
   `nalgebra`. 04 §10 has no note.

### Not verified

- Whether `cpal` and `gilrs` work in the Flatpak with which `finish-args` (`--socket=pulseaudio`, `--device=input`
  or `--device=all`); the Freedesktop runtime's ALSA plugin configuration.
- `async-hid`'s uevent transport details, its `tokio` feature on Linux, and its behaviour with real foot switches;
  whether common USB foot switches report as keyboard, consumer control or vendor collections.
- Conformance, fuzzing and speed claims of the pure-Rust HEIC/HEVC crates (README statements only); `zune-heic`,
  `heifer`, `rusty_h265` and OS-decoder routes (`heif-wic`, macOS ImageIO) not read in depth; the `heic` crate's
  `build.rs`.
- The HEVC patent pools' treatment of free GPL software (carried over from #185).
- `unsafe` counts of `alsa-sys`, `libudev-sys`, `objc2-*`, `windows`, `symphonia`, `gemm-f64`/`nano-gemm`,
  `rust_h265` purpose of each block; `matrixmultiply`/`nalgebra` for assembler beyond one code search.
- MSRV of `dxf`, `hidapi` and `async-hid` (not declared; edition 2021).
- No crate was built; `links` keys and linking behaviour are read from crates.io metadata and `build.rs` only.

## Findings: extensions, after-1.0 crates and winit's `wayland-csd-adwaita` (ticket #195)

All facts read on 2026-12-21 at the sources named. Here "crates.io" means `https://crates.io/api/v1/crates/<name>` and
`/<name>/<version>/dependencies`, read with the User-Agent `spwk-research`. "Tag" means the repository at the
release tag, read through `gh api repos/<owner>/<repo>/contents/<path>?ref=<tag>` or `.../git/trees/<tag>`.

**How `unsafe` was counted:** the regex `\bunsafe\s*(\{|fn|impl)` was run over every `*.rs` file under `src/`
at the tag, fetched from `raw.githubusercontent.com`. This is a rough count that includes `unsafe fn` and
`unsafe impl`.

### Summary table

| Crate | Latest stable (date) | rust-version | Licence (crates.io / file at tag) | build.rs | Native code (default tree) | `unsafe` | Verdict |
|---|---|---|---|---|---|---|---|
| `wasmi` | **2.0.6** (2026-12-11); 04 says 2.0.5 | 1.86 | MIT/Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` | Only sets `cfg` flags (opt-level, tail calls); `wasmi_ir`'s build.rs generates Rust code | None | ~339 across `wasmi`, `wasmi_core`, `wasmi_ir` and `wasmi_collections` (the executor and the code map) | Fits 08 §6 |
| `wasmtime` (comparison only) | 52.0.0 (2026-12-21) | 1.98.0 | Apache-2.0 WITH LLVM-exception | **Compiles C helpers with `cc`** (feature `runtime`, on supported hosts) | C helpers; `ittapi` (C, default feature `profiling`) on x86-64; a JIT that writes machine code at run time | not counted | Not a candidate |
| `rhai` | 1.27.0 (2026-10-21) | 1.66.0 | MIT OR Apache-2.0 / `LICENSE-MIT.txt`, `LICENSE-APACHE.txt` | Sets `cfg`; **writes `src/config/hashing_env.rs` into its own source tree** from `RHAI_HASHING_SEED` | None | 4 (`reify.rs`, `func/*`) | Usable as a script-language extension (08 §5.5) |
| `rumqttc` | 0.25.1 (2025-11-21) | 1.64.0 | Apache-2.0 / root `LICENSE` | None | Defaults `use-rustls` → `tokio-rustls/default` → **`aws-lc-rs` (C)** | 0 | Stale; TLS path fails advisories |
| `rumqttc-next` / `rumqttc-v5-next` | 0.35.0 (2026-12-19) | 1.88 | Apache-2.0 | None in the crates on crates.io | Default `use-rustls` = `use-rustls-aws-lc` (**C**); `use-rustls-ring` (C/asm) or `use-rustls-no-provider` | not counted | Active fork; best MQTT candidate |
| `paho-mqtt` | 0.14.2 (2026-12-21) | 1.75.0 | **EPL-2.0** on crates.io; files `LICENSE` and `about.html` say EPL-2.0 **and** EDL-1.0 | via `paho-mqtt-sys` 0.11.1: cmake build of the Paho C library, bindgen optional | **Bundled C library + OpenSSL (`openssl-sys`)** by default | – | Reject |
| `mqttrs` | 0.4.1 (2021-05-26) | – | Apache-2.0 | – | None | – | Unmaintained; codec only |
| `mqtt-protocol-core` / `mqtt-endpoint-tokio` | 0.7.9 / 0.6.6 (2026-08-26) | 1.86.0 | MIT | – | endpoint defaults `tls`, `ws`, `quic` (rustls, quinn) | not counted | Small user base (17k / 6k downloads) |
| `axum` | 0.8.9 (2026-04-14) | 1.80 | MIT / `axum/LICENSE` | None | None | `unsafe_code = "forbid"` in the workspace `Cargo.toml` | Fits |
| `hyper` | 1.13.1 (2026-12-07) | 1.63 | MIT / `LICENSE` | None | None (`default = []`) | 62, about half in `ffi/` (off unless `ffi`) | Fits |
| `tower-http` | 0.7.1 (2026-08-31) | 1.65 | MIT / `tower-http/LICENSE` | None | None by default; `compression-*`/`decompression-*` pull `async-compression` (zstd, brotli…) | `#![deny(unsafe_code)]`; 1 (test) | Fits, without compression features |
| `tokio-tungstenite` (server use) | 0.30.0 (2026-07-11) | 1.85 | MIT / `LICENSE` | None | None unless a TLS feature is chosen | 0; `tungstenite` 0.30.0: 5 | Fits |
| `serialport` | 4.10.1 (2026-09-08) | 1.59.0 | MPL-2.0 / `LICENSE.txt` (no "Incompatible With Secondary Licenses" notice, so GPL-compatible) | None | **Default `libudev`** → `libudev-sys` 0.1.4: `links = "libudev"`, build.rs runs pkg-config and **links libudev at build time**; macOS: `io-kit-sys` links the IOKit framework, `core-foundation-sys`; Windows: `windows-sys` 0.52 | 97 (termios/ioctl, Win32 COM API) | Fits **without default features** |
| `tokio-serial` | 5.5.0 (2026-06-15) | – | MIT / `LICENSE` | None | `libudev` off by default; via `mio-serial` 5.0.7 (`nix` 0.31, `windows-sys` 0.59–0.61) | 1; `mio-serial`: 17 | Fits; **no git tag for 5.5.0** |
| `sctk-adwaita` (winit `wayland-csd-adwaita`) | 0.12.0 latest; **winit 0.30.13 resolves to 0.10.1** (`^0.10.1`) | – | MIT / `LICENSE` | None | None linked; **runs `fc-match`, `gsettings` and `dbus-send` as child processes**; **embeds Cantarell-Regular.ttf (OFL-1.1)** | `memmap2` of the font file | See below |

### Notes per crate

#### WebAssembly runtime: `wasmi` 2.0.6 (O-10, 08 §6)

- **Version.** 2.0.6 was released on 2026-12-11 and is newer than the 2.0.5 in 04 §10. No pre-release, not yanked,
  tags `v2.0.6` and `v2.0.5` exist. The repository is active.
- **What 08 §6 asks for, and what wasmi offers** (read in `crates/wasmi/src/lib.rs` and `engine/config.rs` at
  `v2.0.6`):
  - Operations per call: `Config::consume_fuel` with `Fuel`, `CustomFuelCosts` and resumable calls that stop when
    the fuel runs out (`ResumableCallOutOfFuel`).
  - Memory per instance: `ResourceLimiter`, `StoreLimits` and `StoreLimitsBuilder`.
  - Module size and counts: `EnforcedLimits` (module size, functions, locals and more, in `limits.rs`).
  - Stack: `set_max_recursion_depth` and `set_max_stack_height`.
  - Determinism: the `deterministic` feature implements the Wasm 3.0 deterministic profile and makes NaNs
    canonical. `Config::floats(false)` can turn floating point off altogether.
  - Browser (R-NF-11): wasmi is an interpreter written in Rust and builds for `wasm32`. Its build.rs handles
    `wasm32`/`wasm64` explicitly.
  - Isolation: there are no WASI imports unless the host links them.
  - Assurance: the README lists two external audits, for versions 0.31.0 and 0.36.0 to 0.38.0, none for 2.x.
- **Native code.** None. Default dependencies are `spin`, `wasmparser` 0.228.0 (Apache-2.0 WITH LLVM-exception OR
  Apache-2.0 OR MIT), `libm` and wasmi's own crates. `wasmparser` is pinned to `^0.228`, while the newest release
  is 0.264.
- **Recommended features:** `default-features = false`, `features = ["std", "validate", "deterministic"]`, plus
  `auto-dispatch` if wanted. Leave out `wat` (it pulls the `wat` parser) except in tests, and leave out `simd` and
  `memory64` unless the extension interface needs them. Wall-clock time and threads do not exist inside wasmi;
  only the host can expose them.
- **wasmtime 52.0.0, for comparison.**
  - Its `runtime` feature has `cc` as a build dependency, and its build.rs calls `build_c_helpers()` on hosts that
    Cranelift supports.
  - Its default features include `profiling`, which pulls `ittapi` (C) on x86-64, plus `cranelift` (a JIT that
    writes executable memory), `cache` (which writes to disk) and `parallel-compilation` (`rayon` threads).
  - It does not run inside a browser.
  - Without a §11 row, it fails the "pure Rust" requirement of 08 §6.

#### Script language: `rhai` 1.27.0

- **Limits** (`src/api/limits.rs`): `set_max_operations`, `set_max_call_levels`, `set_max_expr_depths`,
  `set_max_string_size`, `set_max_array_size`, `set_max_map_size`, `set_max_variables`, `set_max_functions` and
  `set_max_modules`, plus the `on_progress` callback for cancelling a run. There is **no total memory cap**, only
  caps on the size of single values. A Rhai extension therefore needs the host limits too (the worker share and
  stopping the call).
- **The build.rs writes into its own source directory** (`src/config/hashing_env.rs`), not into `OUT_DIR`.
  That is a build-hygiene concern for a read-only registry source and for reproducible builds (R-SEC-6).
- **Hash seed.** Its Cargo.toml enables `ahash/compile-time-rng`, and the default features add
  `ahash/runtime-rng`. This means random hash seeds unless `RHAI_HASHING_SEED` is set. Whether the
  compile-time-random constant ends up in the binary, and breaks bit-identical builds, is **not verified**.
- **Recommended features:** `default-features = false`, `features = ["std", "sync", "no_time"]`, with the
  build-time `RHAI_HASHING_SEED` set. That `no_time` removes all wall-clock access was not verified in the code.

#### MQTT client (after 1.0)

- **`rumqttc` 0.25.1**
  - Upstream has made no release since 2025-11-21. The repository was last pushed on 2026-05-01 and has 198 open
    issues.
  - Its TLS path needs `rustls-webpki ^0.102.8`. RustSec advisories RUSTSEC-2026-0049, -0098, -0099, -0104 and
    -0382 are patched only from 0.103.x. `cargo-deny` would therefore fail any build with `use-rustls`.
  - Without default features (plain TCP) it is pure Rust, with 0 `unsafe`.
- **`rumqttc-next` 0.35.0** is an actively maintained fork (`thehouseisonfire/rumqtt`, pushed 2026-12-20, MQTT 3.1.1
  and 5, Apache-2.0).
  - Its default `use-rustls` means aws-lc, which is C.
  - Recommended: `default-features = false`, with `use-rustls-no-provider` only once O-14 has chosen the crypto
    provider. It requires `rustls-webpki ^0.103.12`, which resolves to a patched 0.103.16 or later.
  - The fork's tags are still `v0.1.0-alpha.*`. The crates.io 0.35.0 release has no matching tag, and its
    sources were **not read**.
  - It has a single maintainer and 39 stars.
- **`paho-mqtt`** is rejected on three counts:
  - It builds the Paho C library with cmake and links OpenSSL by default.
  - Its crates.io SPDX says only EPL-2.0, which is GPL-incompatible without a Secondary Licence notice, while its
    `LICENSE` file says EPL-2.0 and EDL-1.0.
- **`mqttrs`** has had no release since 2021.

#### HTTP and WebSocket server (after 1.0)

- **`axum` 0.8.9 + `hyper` 1.13.1 + `tower-http` 0.7.1** contain no C. Native access is only through tokio/mio to
  `libc` or `windows-sys`.
  - axum's defaults include `tracing`, `json`, `form`, `query` and `http1`. `http2` and `ws` are opt-in.
  - **Version split:** axum 0.8.9's `ws` feature requires `tokio-tungstenite ^0.29.0`, while 04 §10 pins 0.30.0 for
    the JMRI client. Two `tungstenite` versions would end up in the tree.
  - Alternative: drop axum's `ws` and upgrade connections with `tokio-tungstenite` 0.30
    (`default-features = false, features = ["handshake"]`) on top of hyper.
  - axum's optional `tower-http` requirement is `^0.6.8` (docs only), so it does not clash with tower-http 0.7.1.
- **`tower-http`:** keep `default = []` and pick features one by one. The `compression-zstd` and
  `decompression-zstd` features go through `async-compression`; their back ends were not read.
- **TLS:** none of these crates opens connections of its own. TLS for the server is a separate rustls choice
  (O-14).

#### Serial: `serialport` 4.10.1, `tokio-serial` 5.5.0

- **Linux, libudev.** The **default feature `libudev` links libudev at build time.**
  - The chain is `libudev` 0.3.0 (last release 2021) → `libudev-sys` 0.1.4 (2018, `links = "libudev"`).
  - Its build.rs calls `pkg_config::find_library("libudev")` and also runs `rustc` to probe `udev_hwdb_new`. It
    links dynamically, so the build needs the libudev headers and the runtime needs `libudev.so.1`.
  - **Without the feature**, `available_ports()` scans `/sys/class/tty` and still reads USB VID, PID, serial
    number, manufacturer and product from sysfs (`src/posix/enumerate.rs` at `v4.10.1`). Only the
    `usbportinfo-*` extras need care.
  - One defect: that sysfs path calls `.expect()` when `/sys/class/tty` is missing, which would panic inside the
    app.
- **macOS.** `io-kit-sys` 0.4.1 (MIT/Apache-2.0) runs a build.rs that emits `rustc-link-lib=framework=IOKit`. This
  was read on the repository's HEAD, not the 0.4.1 tag. It also uses `core-foundation`/`core-foundation-sys` and
  `mach2`. These are system frameworks; nothing is bundled.
- **Windows.** `windows-sys` 0.52 comes in through serialport, and 0.59 to 0.61 through `mio-serial`. These bring
  the prebuilt `windows_*_msvc` import libraries, the same kind as the approved system-bindings row.
- **Other dependencies.**
  - `serialport` pulls `nix` 0.26, while `mio-serial` pulls `nix` 0.31: two `nix` versions in the tree.
  - `unescaper` 0.1.8 is GPL-3.0/MIT, which is fine.
- **`tokio-serial` releases.**
  - 5.5.0 has **no git tag**. Its `Cargo.toml` on `master` says 5.5.0, MIT, with `serialport = "4"`
    without default features.
  - `mio-serial` 5.0.7 has no tag either; its last tag is 5.0.5.
  - Both repositories were last pushed on 2026-06-15.
- **Recommendation:** `serialport` with `default-features = false` everywhere. A dependency that keeps the
  defaults turns `libudev` back on through feature unification. Use `tokio-serial` without default features.
  Under that recommendation, Linux needs no system library for serial ports.

#### winit 0.30.13 `wayland-csd-adwaita`

- **The feature is on today.** eframe 0.38.1's default features include `winit/default`, and egui-winit's do too.
  winit's defaults are `rwh_06, x11, wayland, wayland-dlopen, wayland-csd-adwaita`.
  - 04 §10's explicit eframe feature list (`wgpu, wayland, x11, accesskit, clipboard`) leaves out `winit/default`.
    That would also drop **`wayland-dlopen`**.
  - Without `wayland-dlopen`, `wayland-sys`'s build.rs probes `wayland-client` with pkg-config and **links it at
    build time** instead of loading it at run time. This was read on the default branch, not at a tag.
  - So the explicit list must add winit's `wayland-dlopen`, and add or deliberately leave out
    `wayland-csd-adwaita`.
- **Crates.** `sctk-adwaita` **0.10.1**, which winit requires as `^0.10.1`; 0.11 and 0.12 exist but are not picked.
  It brings:
  - `tiny-skia` 0.11 (BSD-3-Clause);
  - `ab_glyph` 0.2.x (Apache-2.0) and `owned_ttf_parser`;
  - `memmap2`;
  - `smithay-client-toolkit` 0.19.
  All are pure Rust with no build.rs.
- **Fonts** (`src/title/ab_glyph_renderer.rs` and `src/title/config.rs` at tag `0.10.1`):
  - It runs `gsettings get org.gnome.desktop.wm.preferences titlebar-font`, then `fc-match -f %{file} <font>` as
    child processes, and memory-maps the font file that fc-match names. fontconfig is never linked.
  - It **embeds `Cantarell-Regular.ttf` (SIL OFL 1.1)** with `include_bytes!` as the fallback. That puts a third
    font in the binary, beside Noto Sans and Noto Sans Mono, so it touches ADR-0022's list of approved sources.
- **Other processes** (`src/config.rs`): `dbus-send` reads the color scheme and the button layout from
  `org.freedesktop.portal.Settings`, with a 100 ms reply timeout. This is local IPC, not network. Whether these
  tools exist inside the Flatpak runtime is **not verified**.
- **`wayland-csd-adwaita-notitle`** keeps the Adwaita-like frame without title text. It embeds no font and does
  not call `gsettings` or `fc-match`, but still runs `dbus-send`.
- **What GNOME shows without the feature.**
  - Mutter does not implement `xdg-decoration-unstable-v1`: wayland.app lists Mutter 51 as unsupported (read
    2026-12-21). GNOME therefore always asks for client-side decorations.
  - Without the feature, winit uses sctk's `FallbackFrame` (`src/platform_impl/linux/wayland/window/state.rs` at
    `v0.30.13`). That is a plain 24 px header bar with grey buttons, a 4 px border and **no title text**.
  - An alternative is egui drawing its own title bar inside the window (no decorations). That was not examined.

### Changes needed to 04 §10 and §11

1. **Scripting row:** `wasmi` 2.0.6, not 2.0.5. Recommended features `std`, `validate`, `deterministic`, without
   defaults. Rhai limits cover operations and value sizes but not total memory. Rhai's build.rs writes into its
   source tree, and its hash seed needs `RHAI_HASHING_SEED` for reproducible builds.
2. **MQTT row:** prefer `rumqttc-next` 0.35.0 without default features. Plain `rumqttc` 0.25.1 is stale, and its
   TLS path pins `rustls-webpki` 0.102 with five open RustSec advisories. `paho-mqtt` is C plus OpenSSL with an
   EPL-only SPDX and is out.
3. **HTTP server row:** `axum` 0.8.9 / `hyper` 1.13.1 / `tower-http` 0.7.1 have no native code. axum's `ws`
   requires `tokio-tungstenite` 0.29 against the pinned 0.30, so use tungstenite directly or accept two versions.
4. **Serial row:** `serialport` without default features removes libudev, and the §11 candidate note "system
   libraries on Linux" then shrinks to none. macOS keeps the IOKit and CoreFoundation frameworks, and Windows
   keeps `windows-sys`. `tokio-serial` 5.5.0 and `mio-serial` 5.0.7 have no release tags. The
   `/sys/class/tty` `expect` panic is worth a report upstream; filing it is an external write and is not done
   here.
5. **UI row:** the explicit eframe feature list must also name winit's `wayland-dlopen`, otherwise libwayland is
   linked at build time, and must decide `wayland-csd-adwaita`. That feature embeds Cantarell (OFL-1.1) and runs
   `fc-match`, `gsettings` and `dbus-send`. eframe 0.38.1's defaults also contain `system_fonts`
   (`egui_system_font_provider`), `links` and `web_screen_reader`, which the 04 row does not list. That belongs
   to the UI group.

### Not verified

- `rumqttc-next` 0.35.0 sources at a release tag: the repository has only `v0.1.0-alpha.*` tags. Its `unsafe`
  count and build files were not read.
- `tokio-serial` 5.5.0 and `mio-serial` 5.0.7 at a tag: none exists. They were read on `master`.
- `io-kit-sys` and `wayland-sys` build scripts were read on the default branch, not at the released versions.
- Whether `ahash` compile-time-rng breaks bit-identical builds with rhai, and whether `no_time` removes all time
  access.
- Whether `fc-match`, `gsettings` and `dbus-send` exist in the Flatpak runtime.
- The `unsafe` counts of `wasmtime`, `mqtt-endpoint-tokio`, `axum-core` and `hyper-util`.
- The native code of `async-compression`'s back ends.

## nalgebra for the electrical analysis (ticket #195)

Read 2026-12-21. Sources: crates.io API (`/api/v1/crates/<name>[/<version>[/dependencies]]`, User-Agent `spwk-research`),
the repositories at the release tag through `gh api …/git/trees/<tag>?recursive=1` and
`raw.githubusercontent.com/<repo>/<tag>/<path>`, and docs.rs. No archive downloaded, nothing built.

**Method for `unsafe` and native code:** every `.rs` file under the crate's `src/` at the tag was fetched and counted
with regexes for `\bunsafe\b` (keyword occurrences: blocks, fns, impls, traits; not distinct sites), `asm!`,
`global_asm!`, `extern "C"` and `#[link`. Top-level file list checked for `build.rs`.

### Summary table

| Crate | Latest stable (date) | `rust-version` | Licence (crates.io / file) | `build.rs` | Native code | `unsafe` count | Pulled by nalgebra default? |
|---|---|---|---|---|---|---|---|
| `nalgebra` | 0.35.0 (2026-05-24) | 1.89.0 | Apache-2.0 / `LICENSE` (Apache 2.0 text) | none | none (0 `asm!`, `global_asm!`, `extern "C"`, `#[link`) | 567 in 182 files | — |
| `nalgebra-sparse` | 0.12.0 (2026-05-24) | not set | Apache-2.0 / `nalgebra-sparse/LICENSE` | none | none | 18 in 27 files | no (separate crate) |
| `nalgebra-macros` | 0.3.0 | not set | Apache-2.0 / `nalgebra-macros/LICENSE` | none | none (proc macro: `syn`, `quote`, `proc-macro2`) | 1 | yes (`macros`) |
| `simba` | 0.10.2 (2026-08-07) | not set (edition 2018) | Apache-2.0 / `LICENSE` | none | none | 21 in 19 files | yes |
| `matrixmultiply` | 0.3.11 (2026-07-14) | 1.75.0 | MIT/Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` | yes: `autocfg` rustc-version probe, sets `cfg(has_avx512)`; compiles/downloads nothing | none (SIMD via `core::arch` intrinsics) | 90 in 25 files | yes (`std`) |
| `wide` | 1.8.0 (2026-12-13) | 1.90 | Zlib OR Apache-2.0 OR MIT / `LICENSE-APACHE.txt`, `LICENSE-MIT.txt`, `LICENSE-ZLIB.txt` | none | **one inline `asm!`** (x86 SSE2 `pshufd` in `src/u32x4_backend.rs`, `options(pure, nomem, nostack)`) | 38 in 38 files | **yes** (via `simba/std`) |
| `safe_arch` | 1.2.0 (2026-08-14) | 1.89 | Zlib OR Apache-2.0 OR MIT | — | — | — | **no**: `wide` 1.8.0 no longer depends on it |
| `faer` (comparison) | 0.24.4 (2026-06-24) | 1.84.0 | MIT | — | via `pulp` build script `global_asm!` (per brief, not re-read) | ~1,200 (per brief) | — |

All licences are compatible with GPL-3.0-or-later (Apache-2.0 is compatible with GPL-3). Note: nalgebra's licence is
**Apache-2.0 only**, not BSD-3-Clause as older releases were; 04 §10 should state Apache-2.0 if it says otherwise.
No pre-release newer than any listed stable version; nothing yanked. None of these crates opens network connections;
`matrixmultiply`'s optional `threading` feature (off by default) would create threads and read `MATMUL_NUM_THREADS`.

### Default dependency tree of nalgebra 0.35.0

`default = ["std", "macros"]`; `std` enables `matrixmultiply`, `simba/std` and the `std` features of `num-traits`,
`num-complex`, `num-rational`, `approx`. Normal non-optional deps: `approx`, `num-complex`, `num-rational`,
`num-traits`, `simba`, `typenum` (all pure Rust).

Important detail: simba's `Cargo.toml` (commit 16a77ffd65, the untagged v0.10.2 release) has `std = ["wide/std"]`
**without `?`**, so enabling `simba/std` activates the optional dependency `wide`. Hence nalgebra's default build
compiles `wide` 1.8.0 (`wide = "1.5"` resolves to 1.8.0), including its single inline-assembler block on x86/x86-64.
`wide` depends only on `bytemuck` (feature `avx512_simd`). `matrixmultiply` pulls `rawpointer` and build-dep `autocfg`.

`nalgebra-sparse` 0.12.0 depends on `nalgebra = "^0.35"` **with default features**, so using it always brings
`std` → `simba/std` → `wide` (and the `asm!`).

### Can native code be avoided?

- `global_asm!`, C/C++, `-sys` crates, `links`, system libraries: **none** anywhere in this tree on Windows, Linux or
  macOS. The only assembler is one inline `asm!` instruction in `wide` (x86 only; aarch64 uses `core::arch`
  intrinsics).
- Minimal set without it: `nalgebra = { version = "0.35.0", default-features = false, features = ["alloc", "libm"] }`
  drops `std`, so neither `matrixmultiply` nor `wide` is compiled; `libm` routes float functions through the
  pure-Rust `libm` crate. `DMatrix`/`DVector` remain available with `alloc` (lib.rs gates `extern crate alloc` on
  `alloc` without `std`). Cost: no `matrixmultiply` GEMM (slower dense products), `no_std` crate root. **Not
  verified:** that dense LU/Cholesky on `DMatrix` compiles and behaves identically in this configuration (no build
  allowed). This configuration cannot be combined with `nalgebra-sparse`, which forces nalgebra defaults.
- Whether the single `pshufd` `asm!` counts as "native code" under 04 §11 is an owner call; it is Rust inline
  assembly, not a separate object, and not `global_asm!`.

### Solvers for a nodal analysis (thousands of nodes)

- **Dense (nalgebra core, `src/linalg/`):** `lu`, `full_piv_lu`, `cholesky`, `lblt` (symmetric indefinite),
  `qr`, `col_piv_qr`, `udu`, `svd` and others. For n ≈ 5,000, a dense `f64` matrix is ~200 MB and LU costs
  ~n³/3 ≈ 4·10¹⁰ flops: seconds per factorisation, too slow and memory-hungry for live checks with trains on the
  track, fine for a few hundred nodes.
- **Sparse (`nalgebra-sparse` 0.12.0):** `factorization/mod.rs` states that the only factorisation is
  `CscCholesky`; its rustdoc says it performs **no fill-in reduction**, expects "much too dense" factors and is
  "not currently recommended … for serious projects". **No sparse LU**, no AMD/COLAMD ordering, no iterative
  solvers; lib.rs lists limited sparse solvers as a known limitation. The legacy `nalgebra::sparse` module
  (feature `sparse`) has `CsMatrix` with a Cholesky and triangular solves only.
- Consequence: plain nodal conductance matrices (grounded, resistive) are symmetric positive definite and would fit
  Cholesky, but without ordering fill-in grows badly; modified nodal analysis with voltage sources (boosters,
  rails) is indefinite and needs LU. nalgebra does not cover this case for thousands of nodes.
- **faer 0.24.4** (docs.rs `faer::sparse::linalg`): modules `lu`, `cholesky`, `qr`, `amd`, `colamd`,
  `triangular_solve`, `solvers` — sparse LU and Cholesky with fill-reducing orderings, i.e. what the analysis
  needs. Its non-optional deps include `pulp` ^0.22.2, `gemm` ^0.19.0, `nano-gemm`, `dyn-stack`, `generativity`;
  the assembler concern from the brief (`pulp` build-script `global_asm!`, `private-gemm-x86`) stands and was
  not re-verified here.

### Recommendation for 04 §10/§11

1. nalgebra itself is clean (no build script, no FFI, no `global_asm!`), but its default tree contains one inline
   `asm!` in `wide`; record that in the §11 row or use the `alloc`+`libm` feature set.
2. nalgebra is **not sufficient alone** for M3: no usable sparse LU. Options for the owner: (a) accept faer with a
   §11 exception for `pulp`/`gemm` assembler; (b) nalgebra for dense small systems plus an own pure-Rust sparse LU
   with AMD ordering in a `spwk-` crate (more work, `unsafe_code = forbid` possible); (c) look for another pure-Rust
   sparse LU crate (not researched here).

### Not verified

- nalgebra builds and dense solvers in `default-features = false, features = ["alloc", "libm"]` (no build allowed).
- Whether `wide` versions below 1.8.0 lack the `asm!` (only 1.8.0 scanned).
- `unsafe` counts are keyword occurrences, not reviewed sites; what each block does was not audited beyond the
  top files (`base/matrix.rs`, `edition.rs`, `matrix_view.rs`, `storage.rs`: unchecked indexing, uninitialised
  storage, raw views).
- faer's `pulp` `global_asm!` and its `unsafe` count (taken from the brief).
- Open nalgebra issues of note (not read); maintenance signal: last release 2026-05-24, `simba` 2026-08-07.

# Toolchain and crates for M0 and M1 at source

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/64; kept on a research branch, never merged. Last reviewed: 2026-12-21.

## Question

Which stable Rust toolchain is current, and for every crate that M0 and M1 need (the stack, the docking and PDF
crates, zstd, the fuzzing tool, the Collection store), what are the latest stable version, the licence, native
code, `build.rs` behaviour and `unsafe` surface, read at the source?

Context: 05 M0a, 04 §10 and §11, `AGENTS.md` "Supply chain", O-76. @greluc decided on 2026-12-21 that the research
runs against Rust 1.101 beta and the pin moves to 1.101.0 stable once it is released.

## Method

- Toolchain: the stable and beta channel manifests at static.rust-lang.org and the Cargo changelog in the Cargo
  book, read on 2026-12-21; rustup's `beta` channel installed locally.
- A probe crate (not in this repository) lists the candidates of 04 §10 that M0 and M1 need, plus the open functions
  of that table (PNG encoding, JSON Schema validation, platform settings of O-83), with `eframe` limited to the
  features 04 §10 names. `cargo +beta generate-lockfile` resolved it to 578 packages; the sparse index entries of
  every locked version were read for `links`, `rust-version` and yanked status. Only the index was fetched: no crate
  archive was downloaded and nothing was built from it.
- Per direct crate, four subagents read crates.io and the crate's repository at the commit or tag of the release
  (licence files, `Cargo.toml`, `build.rs`, crate root, `unsafe` by text search). Their notes follow below; every
  source is named there with the date it was read.
- `Cargo.lock` lists optional dependencies even when no feature enables them (rust-lang/cargo#10801), and it covers
  every target at once; so the lock is a superset of what any one build compiles.

## Answer (short)

**Toolchain.** The stable channel is still 1.100.1 (manifest of 2026-11-27); the beta channel is
1.101.0-beta.7 (54a30a967, 2026-12-17; manifest of 2026-12-18). The Cargo book's changelog dates Cargo 1.101 to
2026-12-24 and lists "Stabilize `profile.trim-paths`" (cargo#17488) and that absolute paths of path dependencies no
longer affect the metadata hash under `trim-paths` (cargo#17624). Checked: a crate with `rust-version = "1.101"` and
`trim-paths = "all"` in its release profile builds on 1.101.0-beta.7 without `-Z` flags, and Cargo 1.100.1 refuses
it as unstable. That this crate's binary held no absolute path proves nothing, as the control build without
`trim-paths` held none either; the effect is shown by the second build of O-51 in M0b.

**Every resolved crate fits 1.101.** The highest `rust-version` in the lock is 1.96 (`parlance`, only through
eframe's `system_fonts` default); the stack's own floor is 1.95 (egui, eframe, egui_tiles). No locked version is
yanked.

**Versions against 04 §10.**

| Row | 04 §10 says | Latest stable (2026-12-21) | Note |
|---|---|---|---|
| `serde` | 1.0.229 | 1.0.230 (2026-12-08) | 1.0.229 is yanked |
| `kurbo` | 0.13.1 | 0.13.2 (2026-12-17) | adds `polycool` 0.4.0 (forbids `unsafe`) |
| `zip` | 9.9.0 | 9.10.0 (2026-12-18) | rust-version 1.89 |
| `tokio` | 1.54.1 | 1.55.0 (2026-12-20) | 1.54.2 fixed runtime panics; LTS line 1.53.x to September 2027 |
| `egui_kittest` | 0.38.0 | 0.38.1 | follows egui |
| `wgpu` | 30.0.2 | 31.0.1 exists | egui 0.38.1 requires ^30.0, so 30.0.2 stays |
| `zbus` (O-83) | – | 5.19.0; 6.8.0 exists | `accesskit_unix` requires ^5.19 |
| `windows` (O-83) | – | 0.62.2 in the stack; 0.101.0 is a stable release of windows-rs' unified numbering | `windows-sys` 0.61.2 suits `platform-native` |

Every other probe version is the latest stable release. No pre-release is newer except `winit` 0.31.0-beta.3 to
beta.5, which are not candidates.

**Native code.** No crate of the group compiles C or C++ with the planned features except these:

- `zstd-sys` 2.2.0+zstd.1.6.0: the register row of 04 §11 holds (libzstd 1.6.0, upstream tag v1.6.0, built with
  `cc`, `links = "zstd"`). Additions: on x86-64 Linux and macOS it also assembles `huf_decompress_amd64.S`; upstream
  is "BSD or GPLv2", and Spurwerk takes BSD-3-Clause; the BSD-2-Clause part is the legacy decoders, which `zstd`'s
  default `legacy` feature compiles, so `default-features = false`; `rust-backend` still needs
  `libzstd-rs-sys =0.0.1-prerelease.2`; `ZSTD_SYS_USE_PKG_CONFIG` switches silently to a system libzstd and stays
  unset in CI.
- `criterion` 0.8.2 (a test dependency): since 0.8.0 it always depends on `alloca` 0.4.0, whose `build.rs` compiles
  `alloca.c` with `cc`. Not in 04 §11; it needs a row with @greluc's approval, or another harness (criterion 0.7.0).
- `wayland-backend`: a C log shim, built only with its `log` feature; not confirmed whether anything enables it.
- `libfuzzer-sys` 0.4.13 (fuzz workspace): the register row holds, but the vendored C++ files carry
  `SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception`, while crates.io and its README say NCSA.

System bindings for the system-bindings row of 04 §11:

- Prebuilt import libraries: `windows_x86_64_msvc` and `windows_aarch64_msvc` 0.52.6 through `windows-targets`
  0.52.6, pulled in by winit 0.30.13 (`windows-sys` 0.52) and glutin; `windows.0.52.0.lib` is about 5.2 MB. Newer
  windows-rs crates use `raw-dylib` and ship no binaries.
- Loaded at run time on Linux: libwayland, libEGL (wgpu's default GLES backend through `khronos-egl`), libvulkan,
  libxcb, the libX11 family, libxkbcommon. RenderDoc only if already loaded.
- macOS: `objc2`/`objc-sys` link libobjc, Foundation and AppKit; no C is compiled. objc2's licence file says the
  crates derive from Apple SDK headers and calls their distribution "unclear".
- `x11-dl`'s `build.rs` writes the build machine's library paths into the binary, which concerns O-51.

**Things the dependency set must set explicitly** (input to the dependency-set ticket):

- `eframe` without defaults and with the list of 04 §10: its 0.38.1 defaults also add `links` (`webbrowser`),
  `system_fonts` (fontique, which loads libfontconfig) and `web_screen_reader`. With the list, no GL path of
  eframe's own and no system-font provider are compiled; `egui_glow` and glutin sit in the lock only through
  cargo#10801. `winit` then needs `wayland-dlopen` named, and `wayland-csd-adwaita` decided, or GNOME draws a plain
  frame without a title.
- `wgpu`'s default backends include GLES (glow, libEGL; `glutin_wgl_sys` on Windows).
- `zstd`, `zip`, `resvg`, `usvg`, `jsonschema` and `criterion` without defaults: `jsonschema` 0.67.0's defaults pull
  in `reqwest` 0.13, `rustls` 0.23 and `aws-lc-rs` (C); `resvg`/`usvg` defaults pull in fontdb, text and gzip
  (`svgz` without a size limit); `glam` with `std` and `f64`.
- `tokio-tungstenite` with `default-features = false, features = ["connect"]`; no TLS by default.
- `smithay-clipboard` 0.7.2, as egui pins it; 0.7.3 duplicates `smithay-client-toolkit` and `calloop`.
- The PDF row's open crates: `skrifa` 0.50.0 (egui pulls 0.49), `subsetter` 0.2.6 without defaults,
  `miniz_oxide` 0.9.1 or `flate2` with its pure-Rust backend, `png` 0.18.1, and JPEG passed through as `DCTDecode`
  with `zune-jpeg` 0.5.17 reading the header; the `image` crate is not needed for it.
- The data-root lock needs no crate: `std::fs::File::lock` is stable since Rust 1.89. Atomic save needs no
  `tempfile`.

**Licences.** Everything read is compatible with GPL-3.0-or-later. For `deny.toml` and the notices:
`tinystr` (through `unic-langid`) is Unicode-3.0; `intl_pluralrules` 7.0.2 builds CLDR 37 plural rules into code
and ships no licence text; winit and accesskit_winit are Apache-2.0 only; AccessKit carries Chromium-derived code
under BSD-3-Clause (`LICENSE.chromium`); `clipboard-win` is BSL-1.0, `libloading` ISC; `lyon*`, `rstar`,
`fluent-langneg` and `egui_tiles` ship no licence files in the published crate. `default_fonts` embeds Hack (whose
licence file also names the Bitstream Vera licence), Ubuntu-Light (Ubuntu Font Licence 1.0) and an MIT icon subset:
these font licences need @greluc's decision under ADR-0022 and entries in `deny.toml`.

**`unsafe`.** Forbidden in `pdf-writer`, `png`, `resvg`, `usvg`, `miniz_oxide`, `skrifa`, `naga`, `egui_tiles`,
`rstar`, `schemars`, `toml`, `kurbo`; denied in the egui workspace (about 40 justified sites). FFI-heavy: `wgpu-hal`
(about 1,400 blocks) and `winit` (about 730). SIMD: `glam` (about 890, the `f32` types), `tiny-skia` (about 134),
`sha2` (40). `anyhow` has a hand-written error vtable. Counts are text searches and miss macro-generated `unsafe`.

**Tools.** `cargo-fuzz` 0.13.2 and `cargo-cyclonedx` 0.5.10 are unchanged; `cargo-deny` 0.22.3 (rust-version
1.95.0); gitleaks v8.30.1, actionlint v1.7.12, zizmor v1.33.1.

## Not verified

- RustSec advisories for the locked versions (the `cargo-deny` pass in M0b).
- Whether the probe builds on 1.101.0-beta.7; only the lock and the declared versions were read.
- The UFL 1.0 and Bitstream Vera licences against GPL-3.0-or-later (gnu.org timed out), and whether
  `LICENSE.chromium` is inside the published AccessKit crates.
- The `wayland-backend` `log` feature, which crate enables `flate2`'s `zlib-rs` backend, the DX12 shader compiler
  loaded at run time, and whether `--cfg windows_raw_dylib` avoids the prebuilt import libraries.
- The CLDR licence terms behind `intl_pluralrules`, read only indirectly.
- Commits that have no tag (`alloca`, `zune-jpeg` 0.5.17, windows-rs 0.52.6) were read at the nearest available
  revision, as each group's notes say.

The notes of the four groups follow unchanged.

## Findings: UI stack (ticket #64, M0/M1 crates)

All facts read on 2026-12-21. Sources are numbered [S…] at the end. Probe lock: `probe/Cargo.lock`
(eframe without defaults, features `wgpu, wayland, x11, accesskit, clipboard, default_fonts`; note that
the probe also depends on `winit = "0.30"` and `wgpu = "30"` **with** their default features, so its
lock is a superset of what Spurwerk's feature list alone pulls in).

Method for `unsafe`: every `.rs` file under the crate's `src/` at the release tag read through
raw.githubusercontent.com, full-line comments dropped, then counted by regex: `unsafe {` blocks,
`unsafe fn`, `unsafe impl`, `unsafe trait`; crate-root `#![forbid/deny(unsafe…)]` read in `lib.rs`.
Counts include test modules and all platform modules, so they are upper bounds for one target.

### Table

| Crate | Probe | Latest stable (date) | Pre-releases newer | rust-version | Licence (crates.io / files at tag) | build.rs | Native code / system libraries | `unsafe` |
|---|---|---|---|---|---|---|---|---|
| eframe | 0.38.1 | 0.38.1 (2026-12-15) | none | 1.95 | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` at repo root, in `include` | none in repo [S2] | none own; Windows `windows-sys` 0.61.2, macOS `objc2*` | workspace lint `unsafe_code = "deny"`; 25 blocks, 1 fn (app icon, macOS, file storage, glow integration) |
| egui | 0.38.1 | 0.38.1 (2026-12-15) | none | 1.95 | same | none | none | deny; 0 blocks, 1 `unsafe fn` (`Id::from_high_entropy_bits`, not about memory) |
| egui-wgpu | 0.38.1 | 0.38.1 | none | 1.95 | same | none | via wgpu | deny; 6 blocks, 3 fns, 1 impl (`winit/topmost_visual.rs`, Windows) |
| egui-winit | 0.38.1 | 0.38.1 | none | 1.95 | same | none | via winit, arboard, smithay-clipboard | deny; 9 blocks, 2 fns (clipboard, macOS scroll, safe area) |
| epaint | 0.38.1 | 0.38.1 | none | 1.95 | MIT OR Apache-2.0 | none | none; pulls `vello_cpu` 0.4.0 → `fearless_simd` 1.3.0 (SIMD) | 0 |
| epaint_default_fonts | 0.38.1 | 0.38.1 | none | 1.95 | `(MIT OR Apache-2.0) AND OFL-1.1 AND Ubuntu-font-1.0` — see note 3 | none | font files embedded with `include_bytes!` | 0 |
| egui_tiles | 0.19.0 | 0.19.0 (2026-12-02) | none | 1.95.0 | MIT OR Apache-2.0 / root `LICENSE-*` of `rerun-io/egui_crates`, but the package `include` (`**/*.rs`, `Cargo.toml`, `README.md`) ships no licence file | none (only `egui_webview` in that repo has one) | none | `#![forbid(unsafe_code)]`, 0 |
| egui_kittest (dev) | 0.38.1 | 0.38.1 | none | 1.95 | MIT OR Apache-2.0 | none | none without its `wgpu`/`snapshot` features; `kittest` 0.5.0 MIT OR Apache-2.0, rust 1.95 | deny; 1 block |
| wgpu | 30.0.2 | **31.0.1** (2026-12-05) — not usable, see note 1 | none | 1.87.0 | MIT OR Apache-2.0 / `LICENSE.MIT`, `LICENSE.APACHE` at tag `v30.0.2` | `cfg_aliases` only [S5] | via wgpu-hal | 66 blocks, 68 fns, 6 impls (backend dispatch, raw handles) |
| wgpu-core | 30.0.2 | 31.0.1 | none | 1.87 | MIT OR Apache-2.0 | `cfg_aliases` only | none | 450 blocks, 87 fns, 21 impls (resource tracking, HAL calls) |
| wgpu-hal | 30.0.2 | 31.0.1 | none | 1.87 | MIT OR Apache-2.0 | `cfg_aliases` only | see note 4 (per backend) | 1413 blocks, 1039 fns, 101 impls, 1 trait — FFI to D3D12/Vulkan/Metal/GL |
| naga | 30.0.2 | 31.0.1 | none | 1.87 | MIT OR Apache-2.0 | `cfg_aliases` only | none | `#![forbid(unsafe_code)]`, 0 |
| renderdoc-sys | 1.1.0 | 1.1.0 (2024-03-02) | none | none set | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` (master; no tag for the -sys crate) | none; pre-generated `bindings.rs` | links nothing; wgpu-hal only attaches to an **already loaded** `renderdoc.dll` / `librenderdoc.so` (`RTLD_NOLOAD`, `open_already_loaded`) [S6] | bindings |
| winit | 0.30.13 | 0.30.13 (2026-03-02) | 0.31.0-beta.3/.4/.5 (not candidates) | 1.70.0 | **Apache-2.0** only / `LICENSE` (Apache 2.0) at `v0.30.13` | `cfg_aliases` only [S7] | see note 5 | 728 blocks, 121 fns, 70 impls (Win32, AppKit, X11/Wayland FFI); `deny(unsafe_op_in_unsafe_fn)` |
| wayland-sys | — | 0.31.11 (2026-03-31) | none | 1.71 | MIT | with `dlopen`: does nothing; otherwise `pkg-config` probes and links `wayland-client`/`-cursor`/`-egl` [S8] | libwayland, loaded at run time (dlopen on, note 5) | FFI |
| accesskit | 0.25.2 | 0.25.2 (2026-10-25) | none | 1.87 | MIT OR Apache-2.0 + Chromium BSD-3-Clause, note 6 | none | none | 0 |
| accesskit_winit | 0.34.3 | 0.34.3 (2026-12-06) | none | 1.87 | **Apache-2.0** only (its `Cargo.toml`) | none | none own | 4 blocks (android/ios/macos glue) |
| accesskit_windows | 0.35.3 | 0.35.3 | none | 1.87 | MIT OR Apache-2.0 (+ Chromium, note 6) | none | `windows` 0.62 (raw-dylib, no import libs): UI Automation over COM | 90 blocks (55 in tests), 1 fn, 4 impls |
| accesskit_macos | 0.27.3 | 0.27.3 | none | 1.87 | MIT OR Apache-2.0 (+ Chromium) | none | AppKit through `objc2` 0.5 / `objc2-app-kit` 0.2 | 65 blocks, 14 fns, 4 impls |
| accesskit_unix | 0.24.2 | 0.24.2 | none | 1.87 | MIT OR Apache-2.0 | none | none: pure-Rust D-Bus (`zbus` 5.19.0 MIT, `atspi` 0.29.0 Apache-2.0 OR MIT); spawns its own thread (`context.rs`, `thread::spawn`) running an `async-io` executor | 0 (also `accesskit_atspi_common` 0) |
| arboard | 3.7.0 | 3.7.0 (2026-10-15) | none | 1.71.0 | MIT OR Apache-2.0 / `LICENSE-MIT.txt`, `LICENSE-APACHE.txt` | none | Windows `clipboard-win` 5.5.0 (**BSL-1.0**) + `windows-sys`; macOS AppKit; Linux `x11rb` (pure-Rust connection) and `wl-clipboard-rs` 0.9.5 (via egui-winit's `wayland`) | 44 blocks, 7 fns, 2 impls (Windows, macOS) |
| image | 0.25.10 | 0.25.10 (2026-03-10) | none | 1.88.0 | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` | none | none in the features used (note 7) | 2 blocks, 4 fns |

All latest stable versions above are unyanked; every `rust-version` is at most 1.101.

### Notes

1. **wgpu ^30 confirmed.** crates.io dependency lists [S1]: `eframe` 0.38.1 → `wgpu ^30.0` (optional,
   no defaults), `egui-wgpu` 0.38.1 → `wgpu ^30.0`, `egui_kittest` 0.38.1 → `wgpu ^30.0` (optional);
   egui's workspace `Cargo.toml` at tag `0.38.1`: `wgpu = { version = "30.0", default-features = false,
   features = ["std"] }`, `winit = "0.30.13"`. wgpu 31.0.1 cannot be used with egui 0.38. egui's own
   lock holds wgpu at 30.0.0, `smithay-clipboard` at 0.7.2 and `flate2` at 1.1.9 (comments in the
   workspace manifest); the probe resolved wgpu 30.0.2 and smithay-clipboard 0.7.3.

2. **eframe 0.38.1 default features** (`crates/eframe/Cargo.toml` at tag `0.38.1`) [S2]:
   `accesskit, clipboard, default_fonts, links, system_fonts, wayland, web_screen_reader, wgpu,
   winit/default, x11`. So "keep the defaults" is **not** the same as the explicit list in 04 §10. The
   defaults add: `links` (→ `webbrowser` 1.2.4, opens URLs by starting the system browser);
   `system_fonts` (→ `egui_system_font_provider` → `fontique` 0.13 with `system` and
   `fontconfig-dlopen`, i.e. loads libfontconfig at run time and reads system fonts); `web_screen_reader`
   (wasm only); `winit/default` (`rwh_06, x11, wayland, wayland-dlopen, wayland-csd-adwaita`).
   With `default-features = false` plus the six features:
   - **No GL path from eframe:** `glow = ["dep:egui_glow", "dep:glow", "dep:glutin-winit", "dep:glutin"]`
     stays off; the `wayland`/`x11` features only touch them as weak features (`egui_glow?/…`,
     `glutin?/…`). They still appear in `Cargo.lock` because Cargo writes disabled weak optional
     dependencies into the lock ([rust-lang/cargo#10801](https://github.com/rust-lang/cargo/issues/10801), open) —
     not compiled. **But a GL path stays through wgpu:** `wgpu` → `egui-wgpu/default` →
     `wgpu/default` = `std, parking_lot, dx12, metal, gles, vulkan, wgsl, webgpu` (plus `webgl`,
     `metal`, `fragile-send-sync-non-atomic-wasm` from egui-wgpu's defaults). `gles` compiles wgpu-hal's
     GLES backend with `glow` 0.17.0, `khronos-egl` 6.0.0 (`dynamic`: libEGL loaded at run time),
     `wayland-sys` with `client, dlopen, egl`, and on Windows `glutin_wgl_sys` 0.6.1 (its `build.rs`
     generates WGL bindings with `gl_generator`; Apache-2.0). Dropping it would need
     `wgpu_no_default_features` and an own `wgpu` feature list — a decision for @greluc (GLES is the
     fallback on machines without Vulkan/D3D12, relevant to O-40).
   - **No system-font provider:** `system_fonts` is off; `egui_system_font_provider` and `fontique`
     are absent from the probe lock. (`fontdb`/`fontconfig-parser` in the lock come from `usvg`, not
     this group.)
   - **Side effect:** without `winit/default`, winit's `wayland-csd-adwaita` is off, so on a
     Wayland compositor without server-side decorations (GNOME) winit draws sctk's `FallbackFrame`
     (no title text) instead of the Adwaita frame (`src/platform_impl/linux/wayland/window/state.rs`
     at `v0.30.13`). `wayland-dlopen` is also not requested, but `wayland-backend/dlopen` is still on
     through `smithay-clipboard`'s default `dlopen` feature and wgpu-hal's `wayland-sys/dlopen`
     (feature unification). Recommend listing `winit = { version = "0.30.13", default-features = false,
     features = ["wayland-dlopen", …] }` explicitly so the run-time loading does not rest on another
     crate's defaults; whether to add `wayland-csd-adwaita` (pulls `sctk-adwaita` + `ab_glyph`) is a UI
     decision.

3. **Bundled fonts** (`crates/epaint_default_fonts` at tag `0.38.1`) [S3]. Always embedded with
   `default_fonts`: `Hack-Regular.ttf` (`Hack-Regular.txt`: MIT for Hack, DejaVu changes public
   domain, **Bitstream Vera License** for the Vera-derived glyphs), `Ubuntu-Light.ttf` (`UFL.txt`, Ubuntu
   Font Licence 1.0), `egui-icons.ttf` (five-glyph subset of emoji-icon-font, MIT, John Slegers).
   Only with `monochrome_emoji_fonts` (off): `NotoEmoji-Regular.ttf` (`OFL.txt`, OFL-1.1) and
   `emoji-icon-font.ttf` (MIT). The crates.io SPDX expression omits the Bitstream Vera licence.
   None of these is plainly MIT/Apache/BSD: UFL-1.0 and Bitstream-Vera need a licence decision
   for a GPL-3.0-or-later binary that embeds them (font data, not code) and entries in `deny.toml`
   (`Ubuntu-font-1.0`, `OFL-1.1`, a `clarify` for Bitstream-Vera). The alternative is
   `default_fonts` off and the app's own fonts (design system).

4. **wgpu-hal per backend** (`wgpu-hal/Cargo.toml` at `v30.0.2`) [S5]. No C/C++ is compiled and
   nothing is linked at build time except system import libraries; drivers are loaded at run time.
   - DX12 (Windows): `windows` 0.62 / `windows-core` (raw-dylib), `gpu-allocator` 0.28.0 (pure Rust,
     `d3d12`); D3D12/DXGI system DLLs. `static-dxc` (`mach-dxcompiler-rs`, prebuilt DXC) is an
     optional feature, off.
   - Vulkan (Windows, Linux): `ash` 0.38.0+1.3.281 (Vulkan loader via `libloading`), `gpu-allocator`.
   - Metal (macOS): `objc2-metal`, `objc2-quartz-core`, `raw-window-metal` 1.1.0; system frameworks.
   - GLES (Windows, Linux): note 2; libEGL / libGL / opengl32 loaded or linked as system libraries.
   - RenderDoc: on native, `wgpu`'s own `Cargo.toml` always enables `wgpu-core/renderdoc`
     → `renderdoc-sys` + `libloading` 0.8.9 (ISC); only attaches to an already loaded RenderDoc.

5. **winit 0.30.13 on Linux** [S7]: Wayland through `wayland-backend` 0.3.17 `client_system`
   (libwayland-client, dlopen as above). `wayland-backend`'s `build.rs` compiles two small C
   log shims with `cc` **only if its `log` feature is on** [S9]; whether any crate in our graph turns
   it on is not verified (needs `cargo tree -e features -i wayland-backend` in M0). X11: `x11-dl`
   2.21.0 (dlopen of libX11, libXcursor, libXrandr, libXi …; its `build.rs` links `libdl` and writes
   the build host's pkg-config `libdir` paths into the binary — a reproducibility concern for O-51)
   [S10], `x11rb` 0.13.2 with `dl-libxcb` (dlopen of libxcb), `xkbcommon-dl` 0.4.2 (dlopen of
   libxkbcommon). Windows: `windows-sys` **0.52.0** → `windows-targets` 0.52.6 →
   `windows_x86_64_msvc` / `windows_aarch64_msvc` 0.52.6, which ship a **prebuilt import library**
   (`lib/windows.0.52.0.lib`, 5,146,026 bytes at tag `0.52.0`; its `build.rs` adds the folder to the
   link search path) [S11]. macOS: `objc2` 0.5, `core-graphics` 0.23, AppKit.

6. **AccessKit Chromium code.** `accesskit/src/lib.rs`, `accesskit_consumer/src/{node,iterators}.rs`,
   `adapters/atspi-common/src/{adapter,node}.rs`, `adapters/macos/src/node.rs`,
   `adapters/windows/src/node.rs` say "Derived from Chromium's accessibility abstraction" under a
   BSD-style licence in `LICENSE.chromium` (BSD-3-Clause text, repository root, tag
   `accesskit_winit-v0.34.3` = commit `6d0a5fef…`, all adapter tags on the same commit) [S4]. The
   crates.io expressions do not mention it; BSD-3-Clause is GPL-compatible but needs its notice in
   the third-party notices.

7. **image 0.25.10 codecs.** Its default is `rayon` + all formats (avif via `ravif`/rav1e, exr,
   gif, jpeg, webp, …) [S12]; nobody in this group uses the default: `eframe` takes `image`
   with `default-features = false, features = ["png"]` (app icon); `arboard`'s `image-data` takes
   `png` + `bmp` on Windows, `tiff` on macOS, `png` on Linux, all without defaults. `moxcms` 0.8.2
   (ICC, BSD-3-Clause OR Apache-2.0) is a non-optional dependency of `image`. All pure Rust.

8. **Other licences worth a line in `deny.toml`:** `clipboard-win` BSL-1.0; `libloading` ISC;
   `moxcms` BSD-3-Clause OR Apache-2.0; `khronos-egl` uses the legacy expression `MIT/Apache-2.0`;
   `glow` `MIT OR Apache-2.0 OR Zlib`; `objc2-metal` `Zlib OR Apache-2.0 OR MIT`. All GPL-3.0-compatible.

9. **Duplicates in the probe:** `smithay-clipboard` 0.7.3 pulls `smithay-client-toolkit` 0.20 and
   `calloop` 0.14 beside winit's 0.19/0.13; egui pins 0.7.2 for that reason. Recommend
   `cargo update -p smithay-clipboard --precise 0.7.2` in M0's lock.

### Deviations from 04 §10 / §11

- §10 UI row: "Keep default features or list them explicitly" — the two are not equivalent
  (note 2): the defaults add `links`, `system_fonts`, `web_screen_reader` and `winit/default`.
  Choose the explicit list; decide on `winit/wayland-csd-adwaita` and `wayland-dlopen`.
- §10 Tests row: `egui_kittest` 0.38.0 → 0.38.1 (latest, 2026-12-15).
- §10 GPU row: still correct (30.0.2 latest of the 30 line; 31.0.1 excluded). Add: wgpu's default
  backends include GLES, so a GL path (glow, EGL, WGL) is compiled even with eframe's `glow` off.
- §11 "System bindings" row, to fill per crate: no crate of this group compiles C/C++ under our
  features, except the unverified `wayland-backend` log shim; prebuilt import libraries:
  `windows_x86_64_msvc` / `windows_aarch64_msvc` 0.52.6 (via winit 0.30.13's `windows-sys` 0.52);
  everything else links system import libraries via raw-dylib or loads at run time (libwayland,
  libEGL, libvulkan, libxcb, libX11 family, libxkbcommon, RenderDoc only if present; Windows
  D3D12/DXGI/opengl32/UIA; macOS Metal/AppKit frameworks).
- New licence items: font licences (note 3), Chromium BSD-3-Clause in AccessKit (note 6),
  BSL-1.0 `clipboard-win`.
- AccessKit on Linux starts a thread of its own (note in table) — compatible with "only the
  binary creates threads" only as a dependency's internal thread; worth naming in 04 §5.

### Not verified

- GPL compatibility of UFL-1.0 and the Bitstream Vera licence: gnu.org's licence list timed out.
- Whether `LICENSE.chromium` is inside the published AccessKit `.crate` files (docs.rs returned 429).
- Whether `wayland-backend`'s `log` feature (C shim) is enabled in our graph.
- Which DXC/FXC DLL wgpu's DX12 backend loads at run time; `khronos-egl`'s `build.rs`.
- `windows_*_msvc` 0.52.6 checked at tag `0.52.0` of windows-rs (no 0.52.6 tag); renderdoc-sys
  checked at `master` (no tag for 1.1.0).
- `cargo tree` could not run offline; feature activation is read from manifests, not from a resolve.

### Sources (all read 2026-12-21)

- [S1] crates.io API `https://crates.io/api/v1/crates/<name>` and `/<name>/<version>/dependencies` for every crate above.
- [S2] `https://github.com/emilk/egui/blob/0.38.1/crates/eframe/Cargo.toml`, `…/Cargo.toml` (workspace), `crates/{egui,egui-wgpu,egui-winit,epaint,egui_kittest,egui_system_font_provider}/Cargo.toml`, repository tree at `0.38.1` (no `build.rs`).
- [S3] `https://github.com/emilk/egui/tree/0.38.1/crates/epaint_default_fonts` (`Cargo.toml`, `src/lib.rs`, `fonts/*.txt`).
- [S4] `https://github.com/AccessKit/accesskit/tree/accesskit_winit-v0.34.3` (`adapters/*/Cargo.toml`, `LICENSE.chromium`, source headers); `accesskit-v0.25.2` for `accesskit/src`.
- [S5] `https://github.com/gfx-rs/wgpu/tree/v30.0.2` (`wgpu/Cargo.toml`, `wgpu-core/Cargo.toml`, `wgpu-hal/Cargo.toml`, `*/build.rs`, `wgpu-core/platform-deps/*/Cargo.toml`).
- [S6] `https://github.com/gfx-rs/wgpu/blob/v30.0.2/wgpu-hal/src/auxil/renderdoc.rs`; `https://github.com/ebkalderon/renderdoc-rs/tree/master/renderdoc-sys`.
- [S7] `https://github.com/rust-windowing/winit/tree/v0.30.13` (`Cargo.toml`, `build.rs`, `LICENSE`, `src/platform_impl/linux/wayland/window/state.rs`).
- [S8] `https://docs.rs/crate/wayland-sys/0.31.11/source/build.rs`.
- [S9] `https://docs.rs/crate/wayland-backend/0.3.17/source/build.rs` and `Cargo.toml.orig`; `https://docs.rs/crate/wayland-client/0.31.15/source/Cargo.toml.orig`; `https://github.com/Smithay/smithay-clipboard/blob/v0.7.3/Cargo.toml`.
- [S10] `https://docs.rs/crate/x11-dl/2.21.0/source/build.rs`.
- [S11] `https://github.com/microsoft/windows-rs/tree/0.52.0/crates/targets/x86_64_msvc`.
- [S12] `https://github.com/image-rs/image/blob/v0.25.10/Cargo.toml`; `https://github.com/1Password/arboard/blob/v3.7.0/Cargo.toml`; `https://github.com/rerun-io/egui_tiles/tree/egui_tiles-v0.19.0` (repository `rerun-io/egui_crates`); `https://github.com/rust-windowing/glutin/blob/v0.32.3/glutin_wgl_sys/build.rs`; `https://github.com/rust-lang/cargo/issues/10801`.

## Findings: geometry, model, serialisation, errors, i18n (map ticket #64)

All facts read on 2026-12-21. Sources:

- **crates.io:** `https://crates.io/api/v1/crates/<name>` and `/<name>/<version>`, with User-Agent `spwk-research`.
  They give `max_stable_version`, dates, `license`, `rust_version`, `yanked`, `lib_links` and default features.
- **Published commit:** the crate's `.cargo_vcs_info.json`, read through the docs.rs source view
  `https://docs.rs/crate/<name>/<version>/source/`. That gives the commit SHA and `path_in_vcs`. The file list
  of the published crate also comes from that view.
- **Repository at that commit:** `gh api repos/<repo>/git/trees/<sha>?recursive=1` and
  `https://raw.githubusercontent.com/<repo>/<sha>/<path>`. These gave `Cargo.toml`, `build.rs`, `src/lib.rs`,
  the licence files and every `.rs` file under `src/`.

**How `unsafe` was counted:** I fetched every `.rs` file under the crate's `src/` at the published commit and
dropped lines that start with `//`. Then I counted these regex matches: `unsafe {` (blocks), `unsafe fn` (fns)
and `unsafe impl` (impls). The counts are rough. They miss `unsafe` produced by macros and count code behind
`cfg` as well. The scripts and their raw output are in
a scratch folder outside the repository.

I downloaded no crate archives, cloned nothing, built nothing and installed nothing.

### Summary table

"Probe = latest" means the version in the probe `Cargo.lock` is `max_stable_version` on crates.io. None of these
versions is yanked. Unless the table says otherwise, the licence files are `LICENSE-MIT` and `LICENSE-APACHE`
(Apache-2.0) in the published crate.

| Crate | Latest stable (date) | Probe = latest | `rust-version` | Licence (crates.io / files) | `build.rs` | Native code | `unsafe` (blocks/fns/impls) |
|---|---|---|---|---|---|---|---|
| `lyon` | 1.0.19 (2026-03-08) | yes | none declared (edition 2018) | MIT OR Apache-2.0. The published crate has **no** licence files; the repo root at `56219c9` has `LICENSE-MIT` and `LICENSE-APACHE` | no | no | 0 (facade crate) |
| `lyon_tessellation` | 1.0.23 (2026-10-20) | yes | none | as `lyon` (no licence files in the crate) | no | no | 1 block (`stroke.rs`, `get_unchecked_mut`) |
| `lyon_path` | 1.0.19 (2026-03-08) | yes | none | as `lyon` | no | no | 7 blocks (`path.rs`, `commands.rs`: raw-pointer iterators over point slices) |
| `lyon_geom` | 1.0.20 (2026-10-20) | yes | none | as `lyon` | no | no | 0 |
| `lyon_algorithms` | 1.0.22 (2026-10-20) | yes | none | as `lyon` | no | no | 0 |
| `kurbo` | **0.13.2 (2026-12-17)** | yes | 1.85 | Apache-2.0 OR MIT | no | no | **forbidden**: `[workspace.lints] rust.unsafe_code = "forbid"`, and the crate uses `[lints] workspace = true` |
| `polycool` (new dependency of kurbo) | 0.4.0 | yes | 1.85 (workspace) | MIT OR Apache-2.0 (kurbo workspace) | no | no | forbidden (same workspace lints) |
| `glam` | 0.34.3 (2026-11-08) | yes | 1.85.0 | MIT OR Apache-2.0. `ATTRIBUTION.md`: code ported from DirectXMath (MIT) | no | no | **891/23/5**, almost all SSE2/NEON/wasm SIMD intrinsics (`src/sse2.rs`, `src/neon.rs`, `f32/sse2/*`, `f32/neon/*`, `swizzles/sse2/*`); 2 per scalar type for pointer casts; `rkyv` impls |
| `petgraph` | 0.8.3 (2025-09-30) | yes | 1.64 | MIT OR Apache-2.0 | no | no | 8/3/5: `unsafe trait IndexType` and its impls, unchecked indexing in `unionfind.rs`, two pointer blocks in `graph_impl` |
| `rstar` | 0.14.0 (2026-11-01) | yes | **1.90** | MIT OR Apache-2.0. The crate has no licence files; the repo root at `8094985` has both | no | no | `#![forbid(unsafe_code)]` |
| `winnow` | 1.0.5 (2026-11-05) | yes | 1.65.0 | **MIT only**: `LICENSE-MIT`, and `COPYRIGHT` (forked from nom; nom contributors keep their copyright) | no | no | 24/20/0: `Stream::next_slice_unchecked` and its implementations (`src/stream/*`) |
| `serde` | **1.0.230 (2026-12-08)** | yes | 1.71 | MIT OR Apache-2.0 | yes, see note | no | 0 (re-exports `serde_core`) |
| `serde_core` | 1.0.230 (2026-12-08) | yes | 1.71 | MIT OR Apache-2.0 | yes, see note | no | 2 blocks (`format.rs`, `ser/impls.rs`) |
| `serde_derive` | 1.0.230 (2026-12-08) | yes | 1.71 | MIT OR Apache-2.0 | yes (only `rustc-cfg` lines) | no | 0 (proc macro) |
| `serde_json` | 1.0.157 (2026-12-07) | yes | 1.71 | MIT OR Apache-2.0 | yes (sets `fast_arithmetic` from target arch and pointer width) | no | 12/1/0 (`raw.rs`, `read.rs`, `ser.rs`, `value/mod.rs`: UTF-8 unchecked and `RawValue` transmute) |
| `schemars` / `schemars_derive` | 1.2.3 (2026-10-12) | yes | 1.74 | **MIT only**: `LICENSE` ("Copyright (c) 2019 Graham Esau") | no | no | `#![forbid(unsafe_code)]` in both |
| `toml` | 1.2.3+spec-1.1.0 (2026-11-25) | yes | 1.85 | MIT OR Apache-2.0 | no | no | `#![forbid(unsafe_code)]`; also in `toml_writer`, `toml_datetime` and `serde_spanned`; `toml_parser` forbids it unless its `unsafe` feature is on, and `toml` does not enable that feature |
| `thiserror` | 2.0.21 (2026-09-23) | yes | 1.77 | MIT OR Apache-2.0 | yes, see note | no | 0 |
| `anyhow` | 1.0.105 (2026-11-23) | yes | 1.68 | MIT OR Apache-2.0 | yes, see note | no | 67/32/2: hand-written error vtable and pointer code (`error.rs`, `ptr.rs`) |
| `fluent-bundle` | 0.16.0 (2025-05-22) | yes | 1.67.0 | Apache-2.0 OR MIT | no | no | 0 |
| `fluent-syntax` | 0.12.0 | yes | 1.67.0 | Apache-2.0 OR MIT | no | no | 0 |
| `intl-memoizer` | 0.5.3 | yes | 1.67.0 | Apache-2.0 OR MIT | no | no | 0 |
| `fluent-langneg` | 0.14.2 exists (2025-10-23); **probe has 0.13.1** | **no**, because `fluent-bundle` 0.16.0 requires `^0.13` | none | Apache-2.0 OR MIT. The crate has no licence files; the repo root at `7fdc590` has both | no | no | 0 |
| `unic-langid` / `unic-langid-impl` | 0.9.6 (2025-05-09) | yes | none | MIT OR Apache-2.0 | no | no | `-impl`: 6/5/0 (`from_raw_unchecked` constructors, `likelysubtags`) |
| `tinystr` (from `unic-langid-impl`) | 0.8.5 (2026-10-22) | yes | 1.82 | **Unicode-3.0**: `LICENSE` ("UNICODE LICENSE V3") | no | no | 18/2/2 (ASCII byte tricks, `ULE` impls) |
| `intl_pluralrules` | 7.0.2 (2022-10-19) | yes | none (edition 2018) | **`Apache-2.0/MIT`** (old slash syntax). **No licence file** in the crate or anywhere in the repo at `d0715d5` | no | no | 1 block site in a macro in the generated `rules.rs` (`from_raw_parts_unchecked`), expanded for every locale |
| `sha2` | 0.11.3 (2026-11-30) | yes | 1.88 | MIT OR Apache-2.0 | no | **no**: no `asm` feature and no C or assembler files. Inline `core::arch::asm!` only in `loongarch64_asm.rs` | 40 blocks: SHA-NI/SSSE3 and AVX2 intrinsics on x86, SHA2/SHA3 on aarch64, loongarch asm, wasm simd128 |
| `digest` | 0.11.3 (2026-05-03) | yes | 1.85 | MIT OR Apache-2.0 | no | no | `#![forbid(unsafe_code)]` |
| `cpufeatures` (sha2, x86/aarch64 only) | 0.3.2 (2026-12-09) | yes | 1.85 | MIT OR Apache-2.0 | **yes**: runs `$RUSTC --print target-features` and writes `feature_cfg.rs` to `OUT_DIR` | depends on `libc` (bindings only) on aarch64 Linux, Apple and Android; calls `getauxval` / `sysctlbyname` there | 6 blocks (`cpuid` on x86, libc calls on aarch64) |

None of these crates has a `links` key (`lib_links` is empty on crates.io for every row). None bundles C, C++,
assembler files or prebuilt objects, and no `build.rs` downloads anything or compiles C. **No §11 row is needed
for this group.** On aarch64 Linux and macOS, `cpufeatures` links to the system C library through `libc` (no
`-sys` crate). Every declared `rust-version` is at most 1.101; the highest is `rstar` at 1.90.

### Notes

**`build.rs` files.** I read them in full at the published commits.

- `serde` and `serde_core` run `$RUSTC --version`. From the minor version they emit `rustc-cfg` and
  `rustc-check-cfg` lines, and they write a small generated module into `OUT_DIR`.
- `thiserror` and `anyhow` do the same. They also **compile a probe file** (`build/probe.rs` and
  `src/nightly.rs`) with `$RUSTC`, honouring `RUSTC_WRAPPER`, to detect the nightly-only
  `error_generic_member_access`. On stable Rust the probe fails and nothing is enabled.
- None of these scripts makes a network call, compiles C or links anything. They do run the compiler at build
  time. That matters for reproducible-build reviews, not for licences.

**glam and SIMD.**

- The `unsafe` code is in the SIMD back ends for the `f32` `Vec3A`/`Vec4`/`Mat*`/`Quat` types: SSE2 on x86,
  NEON on aarch64, simd128 on wasm. The `f64` types the model uses (`DVec2`, `DVec3`) are scalar; the 2
  `unsafe` blocks in each such file are pointer casts like `as_ref`.
- The `scalar-math` feature switches the SIMD paths off.
- Defaults are `std` and `all-types`, which covers every float, integer and size type.
- Recommendation: `default-features = false, features = ["std", "f64"]`. Whether `f32` itself sits behind a
  feature I did not check in the code; the `[features]` table has no `f32` entry.

**sha2 and native code.**

- `sha2` 0.11 has **no** `asm` feature. Its features are `alloc`, `oid` (both default) and `zeroize`.
- Back ends are chosen at run time through `cpufeatures`, or with `--cfg sha2_backend=…`. On x86-64 they are
  `x86_sha` (SHA-NI) and `x86_avx2` (SHA-512); on aarch64 they are `aarch64_sha2` and `aarch64_sha3`.
- All of it is Rust intrinsics or inline `asm!` (loongarch only). Nothing is compiled from outside Rust.
- 04 §10 places `sha2` under M4 (`spwk-link`). It has no M0/M1 consumer in this group unless the Project file
  needs a hash.

**i18n data and licences.**

- `intl_pluralrules` 7.0.2: `src/rules.rs` is generated from CLDR and states `CLDR_VERSION = 37`. The
  embedded data is CLDR plural rules turned into Rust functions.
  - The crate ships no licence text at all, neither the MIT/Apache texts nor a Unicode notice.
  - Its crates.io expression `Apache-2.0/MIT` is the deprecated slash form; cargo-deny reads it as
    `Apache-2.0 OR MIT`.
  - The data's own terms are **unverified**. CLDR 37 (2020) was published under Unicode's data licence of that
    time, which I take to be Unicode-DFS-2016, but I did not read that at unicode.org.
  - The release is from 2022 and has not been updated since.
  - Recommendation: name Unicode as data source in the third-party notices, and add a `[[licenses.clarify]]` or
    an explicit note in `deny.toml` for `intl_pluralrules`.
- `unic-langid-impl` 0.9.6 ships `data/cldr-misc-full/` in the published crate: CLDR 44.0.1 `likelySubtags`
  JSON with Unicode License V3, whose `package.json` says `Unicode-DFS-2016`. It also ships the generated
  `src/likelysubtags/tables.rs` (542,646 bytes).
  - These are compiled **only with the `likelysubtags` feature**, which `fluent-langneg` enables only through
    its `cldr` feature.
  - `fluent-bundle` 0.16.0 enables neither, so no likely-subtags data goes into the binary with the default
    setup.
- `tinystr` 0.8.5 is **Unicode-3.0** and is always compiled in through `unic-langid-impl`.
  - Unicode-3.0 is permissive (copyright and permission notice must accompany copies), so it fits
    GPL-3.0-or-later.
  - It is not plain MIT or Apache, so `deny.toml` must allow `Unicode-3.0` and the notices must carry it.

**Other licence points.**

- `winnow` and `schemars` are MIT only (not dual). That is compatible.
- Some published crates ship no licence files although crates.io names MIT OR Apache-2.0: `lyon*`,
  `fluent-langneg`, `rstar`. The texts are at the repository root at the published commits. Notices must
  take the texts from there.

**Default features worth trimming.**

- `petgraph`: defaults are `std`, `graphmap`, `stable_graph` and `matrix_graph`. Choose the graph types
  actually used.
- `glam`: as above.
- `toml`: defaults are `std`, `serde`, `parse` and `display`, which is fine for read and write. `parse` pulls
  in `winnow` without default features.
- `serde_json`: the only default is `std`. `preserve_order` would add `indexmap` and `foldhash`.
- `schemars`: defaults are `derive` and `std`, which is fine.
- `anyhow`, `thiserror`, `serde`, `kurbo`, `lyon`: defaults are fine; nothing in them opens a network
  connection or brings native code.

**Probe side note (outside this group).** `thiserror` 1.0.69 is also in the probe lock. It comes from
`calloop` 0.13.0, `ndk` 0.9.0 and `smithay-client-toolkit` 0.19.2 (the windowing stack).

### Changes to 04 §10 / §11

1. **`serde` 1.0.229 is yanked** (crates.io `/serde/1.0.229`: `yanked: true`, published 2026-07-18). Replace
   it with **1.0.230** (2026-12-08). `serde_core` and `serde_derive` are also 1.0.230.
2. **`kurbo` 0.13.1** (2026-05-13) → **0.13.2** (2026-12-17). 0.13.2 depends on `polycool` 0.4.0 from the same
   workspace, which forbids `unsafe`.
3. The `rstar` row could note `rust-version` 1.90.
4. The `winnow` and `schemars` rows could note that they are MIT only.
5. The i18n row "CLDR plural rules through `intl_pluralrules`" holds, with these additions:
   - The data is CLDR **37**, from a release dated 2022.
   - `intl_pluralrules` ships no licence texts.
   - `tinystr` brings in **Unicode-3.0**.
   - `fluent-langneg` stays at 0.13.1 because `fluent-bundle` pins `^0.13`.
6. **§11:** nothing to add for this group.

### Not verified

- CLDR 37's licence terms at unicode.org. I inferred them; I did not read them.
- That the probe actually **builds** on 1.101.0-beta.7. I only read the lock file and the declared
  `rust-version`s; I compiled nothing.
- The `unsafe` counts are regex counts and miss macro-generated `unsafe`. The comments in glam's swizzle files
  were not inspected one by one.
- Whether glam's `f32` types can be switched off by a feature.
- `lyon_extra`: it is only optional or a dev-dependency and is not in the probe lock, so I did not check it.
- `heapless` 0.9.4, `ordered-float`, `num-traits`, `smallvec`, `arrayvec`, `float_next_after`, `hashbrown`,
  `indexmap`, `fixedbitset`, `memchr`, `itoa`, `zmij`, `ref-cast`, `dyn-clone`, `self_cell`, `rustc-hash`,
  `type-map`, `hybrid-array`, `block-buffer`, `crypto-common`, `const-oid`, `typenum`: transitive dependencies
  pulled in by this group. Not read; they belong in the lockfile-wide cargo-deny pass.

## Findings: containers, compression, export (ticket #64)

All facts read on 2026-12-21. Sources: crates.io API `https://crates.io/api/v1/crates/<name>` (versions, features,
licence, `rust_version`) and `/<name>/<version>/dependencies`; repository files at the commit named in the crate's
`.cargo_vcs_info.json` (read through docs.rs source view `https://docs.rs/crate/<name>/<version>/source/`), fetched
with `gh api repos/<owner>/<repo>/contents/<path>?ref=<sha>` and `raw.githubusercontent.com/<owner>/<repo>/<sha>/<path>`.

**`unsafe` method:** the file list of `src/` at that commit (`git/trees/<sha>?recursive=1`), each `.rs` file fetched
raw and counted with regexes `unsafe\s*\{`, `unsafe (extern "…")? fn`, `unsafe impl`, plus a search for
`#![forbid/deny(unsafe_code)]`. Counts include test modules and doc examples inside `src/`; they are rough.

### Commits read

| Crate @ version | Repository @ commit (tag) |
|---|---|
| zip 9.10.0 | zip-rs/zip2 @ `22c7dea8` (tag `v9.10.0`) |
| zstd 0.14.5, zstd-safe 8.4.0, zstd-sys 2.2.0+zstd.1.6.0 | gyscos/zstd-rs @ `3ba9bc99` (tag `zstd-sys-2.2.0`; no tag for zstd 0.14.5 / zstd-safe 8.4.0, same commit) |
| bundled libzstd | facebook/zstd submodule @ `916e8e70` = tag `v1.6.0` (release 2026-11-23) |
| pdf-writer 0.16.0 | typst/pdf-writer @ `7177ebad` (`v0.16.0`) |
| subsetter 0.2.6 | typst/subsetter @ `c3f23c67` (`v0.2.6`) |
| skrifa 0.50.0, read-fonts 0.47.0 | googlefonts/fontations @ `73fab693` |
| ttf-parser 0.25.1 | harfbuzz/ttf-parser tag `v0.25.1` |
| miniz_oxide 0.9.1 | Frommi/miniz_oxide @ `4e582392` (no `0.9.1` tag on GitHub) |
| flate2 1.1.11 | rust-lang/flate2-rs @ `cd065291` (`v1.1.11`) |
| png 0.18.1 | image-rs/image-png @ `2a3f9802` (no `v0.18.x` tag on GitHub, newest tag `v0.18.0-rc.3`) |
| image 0.25.10 | image-rs/image @ `76e57184` (`v0.25.10`) |
| zune-jpeg 0.5.17 | `.cargo_vcs_info.json` names `eea06300`, which **does not exist** in etemesi254/zune-image; counted at `dev` HEAD `b7d7638c` (2026-12-20), whose `Cargo.toml` says 0.5.17 |
| resvg / usvg 0.51.0 | linebender/resvg @ `b923c756` (`v0.51.0`) |
| tiny-skia 0.12.0 / 0.11.4 | linebender/tiny-skia @ `e48b9027` (`v0.12.0`) / `ce3fe9ba` (`v0.11.4`) |
| fontdb 0.24.0 | RazrFalcon/fontdb @ `ecb707e6` (`v0.24.0`) |
| jsonschema 0.67.0 | Stranger6667/jsonschema @ `fbaca1d8` (`rust-v0.67.0`) |
| boon 0.6.1 | santhosh-tekuri/boon tag `v0.6.1` |

### Table

`rv` = `rust-version` (all ≤ 1.101; "–" = none declared, edition 2018/2021). No pre-release newer than the latest stable
exists for any crate below unless named. Licence = crates.io SPDX; files = licence files at the commit.

| Crate | Latest stable (date) | Probe = latest? | rv | Licence (files) | `build.rs` | Native code | `unsafe` | Defaults / recommendation |
|---|---|---|---|---|---|---|---|---|
| `zip` | 9.10.0 (2026-12-18) | yes | 1.89 | MIT (`LICENSE`) | none | none; `libc` (unix), `nix` (macOS/BSD), `windows-sys` (Windows) bindings | 92 blocks, 6 fns, 7 impls: `libc` `*at` calls for safe extraction (`read/extract.rs` 64), `NonZero::new_unchecked` (`datetime.rs`), a private `Pod` trait for header blocks (`format/blocks.rs`), `unsafe fn` APIs | defaults = aes-crypto, bzip2, deflate64, deflate (zopfli + flate2/zlib-rs), lzma, ppmd, time, zstd, xz. Use `default-features = false`, no features: `CompressionMethod::Stored` needs none; without `time`, `DateTime::default_for_write()` is 1980-01-01 00:00 (ADR-0005); `auto_large_file` gives ZIP64 only where needed. `getrandom` 0.4 (no defaults) stays a mandatory dependency (ZipCrypto header in `write.rs`) |
| `zstd` | 0.14.5 (2026-11-24) | yes | 1.64 | BSD-3-Clause (`LICENSE`) | none | via `zstd-sys` | 4 blocks, 1 fn, 1 impl (`stream/raw.rs`) | defaults = legacy, arrays, zdict_builder → use `default-features = false` (see zstd-sys). The 0.13 line is maintained in parallel (0.13.6, same day); crates.io's `newest_version` shows 0.13.6, but 0.14.5 is `max_stable_version` |
| `zstd-safe` | 8.4.0 (2026-11-24) | yes | 1.64 | BSD-3-Clause (`zstd-safe/LICENSE`) | yes: only sets `cfg feature="std"` on wasm/hermit | via `zstd-sys` | 183 blocks, 27 fns, 32 impls (FFI wrappers; 30 in `tests.rs`, 36 in `seekable.rs`) | as zstd |
| `zstd-sys` | 2.2.0+zstd.1.6.0 (2026-11-24) | yes | 1.64 | `BSD-3-Clause AND BSD-2-Clause` (`LICENSE` = BSD-3 of the binding; `LICENSE.BSD-2-Clause` covers only the legacy decoders in `zstd/lib/legacy/`; upstream `zstd/LICENSE` BSD and `zstd/COPYING` GPL-2.0 shipped) | yes: compiles libzstd 1.6.0 from `zstd/lib/{common,compress,decompress}` (+ `dictBuilder` with `zdict_builder`, + `legacy` with `legacy`) with `cc`; `-fvisibility=hidden`; optional cmake, pkg-config, bindgen. No download | `links = "zstd"`; bundled C, plus the assembler file `huf_decompress_amd64.S` on x86-64 **except Windows** (Windows and arm64 build with `ZSTD_DISABLE_ASM`). `ZSTD_SYS_USE_PKG_CONFIG` in the build environment switches to a system libzstd | 3 blocks, 15 fns (bindings) | defaults = legacy, zdict_builder. Spurwerk needs neither: with `default-features = false` the BSD-2-Clause legacy code is not compiled. `rust-backend` → `libzstd-rs-sys =0.0.1-prerelease.2` (latest 2026-06-01; no stable release, `max_stable` 0.0.0) |
| `pdf-writer` | 0.16.0 (2026-12-14) | yes | 1.88.0 | MIT OR Apache-2.0 (`LICENSE-MIT`, `LICENSE-APACHE`) | none | none | `#![forbid(unsafe_code)]` | no features; deps bitflags, itoa, memchr, ryu |
| `subsetter` | 0.2.6 (2026-06-04) | not in probe | 1.85 | MIT OR Apache-2.0 (`LICENSE-*`, `NOTICE`: code adapted from ttf-parser, MIT) | none | none | `#![deny(unsafe_code)]`, 0 | default `variable-fonts` pulls `skrifa ^0.42`, `write-fonts ^0.48`, `kurbo` → a **third skrifa line** next to 0.49 (egui) and 0.50 (usvg). Without it: only `rustc-hash`. Recommend `default-features = false` unless variable fonts are needed |
| `skrifa` | 0.50.0 (2026-11-10) | yes (+0.49.0 via epaint) | 1.85 | MIT OR Apache-2.0 (`LICENSE-*`) | none | none | `#![forbid(unsafe_code)]` | defaults std, autohint_shaping |
| `read-fonts` | 0.47.0 (2026-11-10) | yes (+0.46.0 via harfrust 0.15/skrifa 0.49) | 1.85 | MIT OR Apache-2.0 | none | none | `#![forbid(unsafe_code)]` | default std |
| `ttf-parser` | 0.25.1 (2024-11-29) | yes (via owned_ttf_parser) | 1.63.0 | MIT OR Apache-2.0 (`LICENSE-*`) | none | none | `#![forbid(unsafe_code)]` | no release for two years |
| `miniz_oxide` | 0.9.1 (2026-03-13) | yes (+0.8.9 via png) | – (ed. 2021) | MIT OR Zlib OR Apache-2.0 (`LICENSE`, `LICENSE-MIT.md`, `LICENSE-APACHE.md`, `LICENSE-ZLIB.md`) | none | none | `#![forbid(unsafe_code)]` | default with-alloc; only dep `adler2`. 0.8.6 yanked |
| `flate2` | 1.1.11 (2026-11-06) | yes | 1.67.0 | MIT OR Apache-2.0 (`LICENSE-*`) | none | only with `zlib`/`zlib-ng`/`cloudflare_zlib` (C) | 26 blocks, 8 fns, 2 impls: `ffi/c.rs` (C backends only), `mem.rs` (buffer handling) | default `rust_backend` = miniz_oxide 0.9 (pure Rust) + `runtime_detection`. 1.1.6/1.1.7 yanked. `zlib-rs` (Rust port, Zlib licence) is in the probe lock with flate2 as its only dependant; who enables `flate2/zlib-rs` was not determined |
| `png` | 0.18.1 (2026-02-14) | yes | 1.73 | MIT OR Apache-2.0 (`LICENSE-*`) | none | none | `#![forbid(unsafe_code)]` | no default features; deps fdeflate 0.3.7 (`forbid(unsafe)`), flate2, **miniz_oxide ^0.8** (so two miniz_oxide versions). Encoder has `add_itxt_chunk`; `Info::utf8_text` takes `ITXtChunk` with public `language_tag` and `translated_keyword` (ADR-0013 rule 12) |
| `image` | 0.25.10 (2026-03-10) | yes (via eframe, `png` only) | 1.88.0 | MIT OR Apache-2.0 | none | `avif-native` (dav1d, C) and `nasm` only if enabled | 4 blocks, 4 fns | defaults = rayon + 15 formats (avif via ravif, exr, tiff, webp …). Not needed for PDF: use `png` and pass JPEG through |
| `zune-jpeg` | 0.5.17 (2026-12-16) | yes (via resvg `raster-images`, tiff) | 1.77.1 | MIT OR Apache-2.0 OR Zlib (`LICENSE-MIT`, `LICENSE-APACHE`, `LICENSE-ZLIB`) | none | none | `forbid(unsafe_code)` only when features `x86` and `neon` are off; with defaults ≈152 blocks, 66 fns (SIMD in idct, colour conversion, upsampling) | defaults x86, neon, std; `default-features = false, features = ["std"]` gives a forbid-unsafe build. Pre-releases 0.5.16-rc1…rc3 are older. Its vcs commit is not on GitHub |
| `resvg` | 0.51.0 (2026-12-07) | yes | 1.89.0 | Apache-2.0 OR MIT (`crates/resvg/LICENSE-*`) | none | none (unless fontdb system fonts, see below) | `#![forbid(unsafe_code)]` | defaults svgz, text, system-fonts, memmap-fonts, raster-images. For icons: `default-features = false` (drops flate2, fontdb, harfrust/skrifa, gif/webp/zune-jpeg). Mandatory: tiny-skia 0.12 (with its defaults incl. `png`), svgtypes, `pico-args` |
| `usvg` | 0.51.0 (2026-12-07) | yes | 1.89.0 | Apache-2.0 OR MIT | none | none | `#![forbid(unsafe_code)]` | defaults svgz, text, system-fonts, memmap-fonts, writer → `default-features = false`. Limits: `Options::max_depth` (`DEFAULT_MAX_DEPTH` 1024) and `Error::ElementsLimitReached`. `svgz` gunzips without a size limit |
| `tiny-skia` | 0.12.0 (2026-02-02) | yes; 0.11.4 (2024-02-04) also in lock via `sctk-adwaita` 0.10.1 (winit Wayland decorations) | – (ed. 2021 / 2018) | BSD-3-Clause (`LICENSE`: Google 2011 + Reizner 2020) | none | none | 0.12.0: 134 blocks, 1 fn, 16 impls; 0.11.4: 131/0/16 — SIMD wrappers in `src/wide/` (SSE2, wasm simd128, NEON) and `bytemuck::Pod` impls; `tiny-skia-path` 0.12: 3 blocks | defaults std, simd, png-format |
| `fontdb` | 0.24.0 (2026-07-29) | yes (via usvg defaults) | 1.71 | MIT (`LICENSE`) | none | **no libfontconfig**: feature `fontconfig` uses `fontconfig-parser` 0.5.9 (MIT, pure Rust) to read fontconfig's XML on unix-not-macOS; Windows/macOS scan fixed font folders | 2 blocks, 1 fn: `memmap2` mapping of font files (`memmap`) | defaults std, fs, memmap, fontconfig. Not needed for icons |
| `jsonschema` | 0.67.0 (2026-12-20; weekly releases) | yes | 1.85.0 | MIT (crate `LICENSE` symlinks to root `LICENSE`) | none | defaults: `resolve-http` → `reqwest` 0.13 + `rustls` 0.23, `tls-aws-lc-rs` → `rustls/aws-lc-rs` (aws-lc-sys, C) — **confirmed** | 0 in `src/` (2 matches are doc text); sub-crates not counted | `default-features = false`: no network, no TLS; remaining deps ahash, fancy-regex, regex, referencing (no network without `retrieve-async`), uuid-simd, num-bigint, email_address … Keep `resolve-file` off (load schemas explicitly); `idna` only for `idn-hostname` format |
| `boon` (alternative) | 0.6.1 (2025-01-07) | not in probe | – (ed. 2021) | MIT OR Apache-2.0 (`LICENSE-*`) | none | none | 1 block (`validator.rs`) | no features, no network deps; README: drafts 4–2020-12 (default 2020-12), format assertions opt-in. Release cadence slow |
| `jsonschema-valid`, `valico` | 0.5.2 (2023-11-08), 4.0.0 (2023-05-13) | – | – | MPL-2.0, MIT | – | – | not read | stale; not recommended |

### Notes

- **zstd and 04 §11.** Register row holds: libzstd 1.6.0 (submodule = upstream tag `v1.6.0`), bundled and compiled
  with `cc`. Additions: (1) on Linux/macOS x86-64 it also assembles `huf_decompress_amd64.S`; (2) upstream files are
  dual-licensed "BSD-style or GPLv2, at your option" (header of `lib/zstd.h`, `LICENSE`, `COPYING`); Spurwerk takes
  the BSD-3-Clause option, which GPL-3.0-or-later accepts; (3) the BSD-2-Clause part is only the legacy decoders, not
  built with `default-features = false`; (4) `rust-backend` still needs `libzstd-rs-sys =0.0.1-prerelease.2`, no
  stable release; (5) a build-environment variable (`ZSTD_SYS_USE_PKG_CONFIG`) silently swaps in the system
  library — CI should leave it unset.
- **zip and 04 §10.** Row says 9.9.0; latest is 9.10.0 (2026-12-18), `rust-version` 1.89, edition 2024. Defaults
  confirmed heavy (incl. zstd and AES); `default-features = false` with no features covers the ADR-0005 profile.
- **PDF row (ADR-0034).** Candidates verified: font reading `skrifa` 0.50.0 (forbid unsafe, already in the tree
  through usvg and egui 0.49), subsetting `subsetter` 0.2.6 without `variable-fonts`, stream compression
  `miniz_oxide` 0.9.1 directly (forbid unsafe) or `flate2` with its default `rust_backend` (same engine), raster
  `png` 0.18.1 (forbid unsafe) for PNG input; JPEG can be embedded as `DCTDecode` without decoding, reading only the
  header (`zune-jpeg` without `x86`/`neon` is forbid-unsafe). `image` is not needed.
- **PNG row.** `png` 0.18.1 fits `export-image`: forbid unsafe, no native code, iTXt with language tag.
- **SVG icons row.** Native code: none with `default-features = false`; with defaults, `fontdb` reads fontconfig's
  config files but links nothing. Limits: max depth and element limit exist in usvg; recommend no `svgz`.
- **Duplicates in the probe lock:** miniz_oxide 0.8.9 + 0.9.1 (png pins ^0.8), skrifa 0.49 + 0.50 and read-fonts
  0.46 + 0.47 (egui vs usvg), tiny-skia 0.11.4 + 0.12.0 (sctk-adwaita vs resvg).

### Not verified

- Who enables `flate2/zlib-rs` in the probe lock (no `cargo tree`; brief forbids builds and `--offline` failed).
- zune-jpeg 0.5.17's own commit `eea06300` is absent from GitHub; its `unsafe` count is from `dev` HEAD `b7d7638c`.
- `unsafe` in jsonschema's sub-crates (`jsonschema-value`, `referencing`, `uuid-simd`, `ahash`) and in `zlib-rs`,
  `fontconfig-parser`, `harfrust`, `write-fonts` was not counted.
- docs.rs rate-limited (HTTP 429) part of the source browsing; facts above rest on GitHub at the vcs commit.
- No build was run, so which object files actually link on each platform is from reading `build.rs`, not observed.

## Findings: runtime, platform bindings, test and build tools (ticket #64)

All facts read on 2026-12-21. Sources: crates.io API (`/api/v1/crates/<name>`, `/<name>/<version>`,
`/<name>/<version>/dependencies`, User-Agent `spwk-research`), and the crates' repositories at the release tag through
`gh api repos/<owner>/<repo>/contents/<path>?ref=<tag>` and `raw.githubusercontent.com/<owner>/<repo>/<tag>/<path>`.
Reverse dependencies from the probe `Cargo.lock` (`probe\Cargo.lock`, resolved 2026-12-21, Rust 1.101.0-beta.7).

**`unsafe` method:** list every `.rs` file under the crate's `src/` with the git-trees API at the tag, fetch each from
raw.githubusercontent.com, skip lines that start with `//`, count lines matching `unsafe {` (blocks), `unsafe fn`
(fns), `unsafe impl` (impls). Rough counts; macros that expand to `unsafe` are not counted. Crate-root attributes
read in `lib.rs`.

No pre-release is newer than any version below: for every crate, crates.io `max_version` equals
`max_stable_version`. Nothing below is yanked. Every `rust-version` is ≤ 1.95, so all fit Rust 1.101.

### 1. Runtime and WebSocket

| Crate | Latest stable (date) | Probe | rust-version | Licence (crates.io / file at tag) | build.rs | Native code | `unsafe` |
|---|---|---|---|---|---|---|---|
| `tokio` | **1.55.0** (2026-12-20) | 1.55.0 | 1.85 | MIT / `tokio/LICENSE` (MIT) at `tokio-1.55.0` | none | none bundled; Windows calls through `windows-link` 0.101 (raw-dylib, no import libs); Unix through `libc` | 757 blocks, 217 fns, 120 impls in 384 files (runtime internals, intrusive lists, oneshot, timers); root has `#![deny(unsafe_op_in_unsafe_fn)]`, no forbid |
| `tokio-tungstenite` | 0.30.0 (2026-07-11) | 0.30.0 | 1.85 | MIT / `LICENSE` (MIT text, © Abramov, Galakhov) at `v0.30.0` | none | none | 0 in 6 files |
| `tungstenite` | 0.30.0 (2026-07-11) | 0.30.0 | 1.85 | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` at `v0.30.0` | none | none | 4 blocks + 1 fn: `align_to_mut::<u32>` for frame masking, `from_utf8_unchecked` after validation |

- **tokio vs 04 §10 (1.54.1):** 1.55.0 is newer (one day old). In between, 1.54.2 (2026-12-11) fixed several runtime
  panics-in-waker paths; 1.54.0 is yanked. 1.55.0 changelog: `full` no longer enables `parking_lot` (enabling it raises
  the MSRV to 1.95); Windows networking now uses in-tree `windows-bindgen` bindings instead of `windows-sys`. LTS lines
  per README at the tag: 1.51.x until March 2027, 1.53.x until September 2027 (latest 1.53.4, 2026-12-11, MSRV 1.71).
  Tokio has no default features; the probe's set `rt-multi-thread, net, sync, time, macros` pulls `mio`, `socket2`,
  `libc`, `windows-link`. Recommend 1.55.0 (or 1.53.x LTS if the owner prefers LTS), features listed explicitly.
- **tokio-tungstenite defaults** = `connect, handshake` (`connect` → `stream`, `tokio/net`, `handshake`).
  **No TLS by default**: `native-tls`, `native-tls-vendored` (OpenSSL vendored on Linux), `rustls-tls-native-roots`,
  `rustls-tls-webpki-roots` are all opt-in. `tungstenite` defaults = `handshake` (`data-encoding, http, httparse,
  sha1`); it always pulls `rand` 0.10 (mask keys), `bytes`, `log`, `thiserror`. Recommendation for the JMRI backend:
  `tokio-tungstenite = { version = "0.30.0", default-features = false, features = ["connect"] }` (equals the default
  today, but pins it against a future default change); never enable `native-tls*` (OpenSSL, native code). If `wss://`
  is ever needed, the `rustls-tls-native-roots` path goes through the O-14 crypto-provider exception.

### 2. Platform bindings

| Crate | Latest stable (date) | Probe | Pulled in by (probe lock) | rust-version | Licence | build.rs | Native code |
|---|---|---|---|---|---|---|---|
| `windows` | **0.101.0** (2026-11-30) | 0.62.2 and 0.101.0 | 0.62.2 ← `accesskit_windows` 0.35.3, `wgpu-hal` 30.0.2, `gpu-allocator` 0.28.0; 0.101.0 ← only the probe's own `windows = "*"` | 0.101: 1.85; 0.62.2: 1.82 | MIT OR Apache-2.0 / `crates/libs/*/license-mit`, `license-apache-2.0` at tag `101` | none in `windows`, `windows-core`, `windows-link`, `windows-sys` at `101` | raw-dylib imports through `windows-link` (no import libraries) |
| `windows-sys` | 0.101.0 (2026-11-30) | 0.52.0, 0.59.0, 0.61.2, 0.101.0 | 0.52 ← `winit` 0.30.13, `glutin` 0.32.3; 0.59 ← `rustix` 0.38.44 (Unix-only paths); 0.61.2 ← `eframe`, `egui-winit`, `arboard`, `mio`, `socket2`, `tempfile`, `zbus`, … (and `msi-path-guard`, §11); 0.101 ← `async-io`, `polling`, `async-signal`, `os_pipe`, `zip` 9.10.0 | 0.61.2: 1.71; 0.101: 1.85 | MIT OR Apache-2.0 | none | 0.61/0.101: raw-dylib via `windows-link` 0.2.1 / 0.101.0; **0.52/0.59: `windows-targets` 0.52.6** (below) |
| `windows-targets` 0.52.6 + `windows_x86_64_msvc` / `windows_aarch64_msvc` 0.52.6 | 0.53.5 / 0.53.1 (2025-10-06) | 0.52.6 | `windows-sys` 0.52 and 0.59 | 1.56 | MIT OR Apache-2.0 | `windows_x86_64_msvc/build.rs` (8 lines, tag `0.58.0`): adds `lib/` to the native link search path | **Prebuilt import library** `windows.0.52.0.lib` (≈5.2 MB) in `crates/targets/x86_64_msvc/lib/`; used unless the build sets `--cfg windows_raw_dylib` (`crates/libs/targets/src/lib.rs` at `0.58.0`) |

- **What is 0.101?** A normal stable release (GitHub release `101`, 2026-11-30, `prerelease=false`): windows-rs moved
  all its crates to one shared version number, so `windows`, `windows-sys`, `windows-core`, `windows-link` … jumped
  from 0.62/0.61/0.2 to 0.101.0. Release notes: both umbrella crates now need Rust 1.85; `windows` and `windows-sys`
  keep the previous metadata baseline. It is not tied to Rust 1.101.
- **Which line the stack uses:** `accesskit_windows` 0.35.3 requires `windows ^0.62.0`, `windows-core ^0.62.0`;
  `wgpu-hal` 30.0.2 also uses 0.62.2. So `windows` 0.62.2 stays in a Spurwerk Windows build regardless; 0.101.0 only
  appears if Spurwerk depends on `windows` itself. Recommendation: for `platform-native` (known-folder API) use the raw
  `windows-sys` (0.61.2, already shared with eframe, mio and `msi-path-guard`) rather than `windows`; do not add a third
  `windows` line.
- **Register (§11) impact:** the "prebuilt import libraries" in the system-bindings row are concretely
  `windows_x86_64_msvc` / `windows_aarch64_msvc` 0.52.6 via `windows-targets` 0.52.6, reached through `winit` 0.30.13
  (and `glutin`). Every newer windows-rs crate uses raw-dylib and ships no binary. Option to drop the prebuilt `.lib`:
  `--cfg windows_raw_dylib` in `RUSTFLAGS` (not tested here).

| Crate | Latest stable (date) | Probe | Pulled in by | rust-version | Licence | build.rs | Native code | `unsafe` |
|---|---|---|---|---|---|---|---|---|
| `zbus` | **6.8.0** (2026-12-19) | 5.19.0 (2026-08-09) | `accesskit_unix` 0.24.2 (`zbus ^5.19`, no defaults), `atspi-*` | 5.19: 1.87; 6.8: 1.89 | MIT / `zbus/LICENSE` (MIT text) at `zbus-5.19.0` | none | pure-Rust D-Bus; no system library | 51 blocks + 2 fns in 75 files: 26 in `win32.rs` (Windows only), 14 in `connection/socket/unix.rs` (fd passing, credentials) |
| `objc2` | 0.6.5 (2026-10-05) | 0.5.3 and 0.6.5 | 0.6.5 ← `eframe`, `egui-winit`, `wgpu-hal`, `arboard`, `glutin`; 0.5.3 ← `winit` 0.30.13, `accesskit_macos` 0.27.3 | 1.71 | MIT (crate); repo `LICENSE.md` at `objc2-0.6.5` | cfg detection only (`target_abi_macabi`, `target_simulator`) | links system `libobjc` (dylib) and the `Foundation` framework (`src/lib.rs` l. 228–234); the C exception helper is behind the optional `exception` feature, not enabled in the probe | FFI by nature; no `forbid`/`deny` |
| `objc-sys` | 0.3.5 (2024-05-21) | 0.3.5 (via `objc2` 0.5.3) | `objc2` 0.5.3 | 1.60 | MIT | `links = "objc_0_3"`; build.rs links `libobjc` dylib; compiles `extern/exception.m` with `cc` only under feature `unstable-exception` (probe lock: no `cc` dependency, so not compiled) | system `libobjc` | FFI |
| `objc2-app-kit` | 0.3.2 (2025-10-04) | 0.2.2 and 0.3.2 | 0.3.2 ← `eframe`, `egui-winit`, `arboard`, `glutin`; 0.2.2 ← `winit`, `accesskit_macos` | 1.71 | Zlib OR Apache-2.0 OR MIT | none | links the AppKit framework (generated bindings) | FFI by nature |

- **zbus 5 vs 6:** `accesskit_unix` 0.24.2 (latest, 2026-12-06) requires `zbus ^5.19`, so the stack uses zbus 5.
  zbus 6.8.0 is a new major with a reworked feature set (`default-rt`, `zruntime`, `windows-sys ^0.101`). If
  `platform-native` talks to the Flatpak portal over D-Bus itself, use zbus 5.19 to share one copy with AccessKit.
  `accesskit_unix` defaults to its `async-io` executor; `accesskit_winit` has a `tokio` feature that switches it to
  tokio (an option, not a recommendation).
- **objc2 licence note (flag):** repo `LICENSE.md` says `objc2`, `block2`, `objc2-foundation`, `objc2-encode` are MIT
  and the other crates Zlib OR Apache-2.0 OR MIT, and adds that the framework crates are derived from Apple SDK headers,
  that it is "unclear" whether distributing such derived works is allowed, and that using them needs Xcode, whose
  licence the user has already accepted. All SPDX identifiers are GPL-3.0-compatible; the Apple-SDK remark is worth a
  line in 06 §7 / the register when macOS builds are set up.
- **Two generations on macOS:** `objc2` 0.5/0.6 and `objc2-app-kit` 0.2/0.3 both build, because `winit` 0.30.13 and
  `accesskit_macos` 0.27.3 are still on the old line. Nothing to choose; it shrinks when winit moves.
- `objc2-app-kit` defaults enable almost the whole AppKit surface; if Spurwerk ever depends on it directly, use
  `default-features = false` with the needed `NS…` features.

### 3. Test crates

| Crate | Latest stable (date) | Probe | rust-version | Licence | build.rs | Native code | `unsafe` | Defaults |
|---|---|---|---|---|---|---|---|---|
| `proptest` | 1.12.0 (2026-10-10) | 1.12.0 | 1.88 | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` at `v1.12.0` | none | none (`x86` crate only with opt-in `hardware-rng`) | 5 blocks (RNG, panic hook); root `#![forbid(future_incompatible)]`, no unsafe forbid | `std, fork, timeout, bit-set` → `rusty-fork`, `tempfile` |
| `insta` | 1.49.0 (2026-10-03) | 1.49.0 | 1.66.0 | **Apache-2.0** only / `insta/LICENSE` (Apache 2.0) at `1.49.0` | none | none | 1 block (`settings.rs`) | `colors` (`console`); always pulls `similar`, `once_cell`, `tempfile`. Formats (`json`, `yaml`, `toml`, `ron`, `csv`, `redactions`, `filters`, `glob`) are opt-in |
| `criterion` | 0.8.2 (2026-02-04) | 0.8.2 | 1.86 | Apache-2.0 OR MIT / `LICENSE-APACHE`, `LICENSE-MIT` at `criterion-v0.8.2` | none | **yes, via `alloca` 0.4.0** (below) | 6 blocks + 1 fn (stats sampling) | `rayon, plotters, cargo_bench_support` |
| `rayon` (via criterion) | 1.12.0 (2026-04-14); `rayon-core` 1.13.0 | same | 1.80 | MIT OR Apache-2.0 | `rayon-core`: `links = "rayon-core"` with an empty build.rs (uniqueness only) | none | not counted | – |
| `tempfile` | 3.27.0 (2026-03-11) | 3.27.0 | 1.63 | MIT OR Apache-2.0 / `LICENSE-MIT`, `LICENSE-APACHE` at `v3.27.0` | none | none | 3 blocks in `src/file/imp/windows.rs` | – |

- **criterion native code (deviation from §11):** since 0.8.0 `criterion` depends unconditionally on
  `alloca = "0.4"` for `cfg(any(windows, unix))` (crates.io dependency list for 0.8.0–0.8.2; 0.7.0 has none); it is
  used in `src/routine.rs` l. 258 to vary stack placement between iterations. `alloca` 0.4.0 (MIT, 2023-08-03,
  repo `playXE/alloca-rs`, no tags, read at `HEAD`, whose `Cargo.toml` says 0.4.0) has a `build.rs` that compiles
  `alloca.c` with `cc` (`-flto` when `CC=clang`). So `criterion` 0.8.x brings C code into the benchmark build. It is a
  dev-dependency only, never shipped, but under AGENTS.md "Supply chain" it needs a §11 row and @greluc's approval —
  or an alternative (e.g. criterion 0.7.0, or another harness), to be decided.
- Recommended feature sets: `criterion = { version = "0.8.2", default-features = false, features =
  ["cargo_bench_support"] }` (drops `rayon` and `plotters`; add `html_reports`/`plotters` only if reports are wanted);
  `proptest` defaults are fine (fork/timeout isolate panics); `insta` with the formats the snapshot tests use
  (likely `json` and `redactions`), `colors` may stay.

### 4. Tools (not linked into the app)

| Tool | Latest stable (date) | 04 §10/§11 says | rust-version | Licence | Notes |
|---|---|---|---|---|---|
| `cargo-fuzz` | 0.13.2 (crates.io 2026-06-09; GitHub release 2026-06-09) | 0.13.2 | not set | MIT OR Apache-2.0 | unchanged |
| `libfuzzer-sys` | 0.4.13 (2026-06-04) | 0.4.13 | not set | crates.io `(MIT OR Apache-2.0) AND NCSA`; README "All files in the `libfuzzer` directory are licensed NCSA" | build.rs (feature `link_libfuzzer`, default) compiles every `libfuzzer/*.cpp` with `cc` (C++) into `libfuzzer.a` and links `stdc++`, or links a prebuilt lib from `CUSTOM_LIBFUZZER_PATH`; vendored from LLVM commit `a47b42eb9f9b…` (`update-libfuzzer.sh`); no download at build time; no `links` key |
| `cargo-deny` | 0.22.3 (2026-12-03) | no version stated | 1.95.0 | MIT OR Apache-2.0 | – |
| `cargo-cyclonedx` | 0.5.10 (crates.io 2026-11-06; GitHub release `cargo-cyclonedx-0.5.10` 2026-11-10) | 0.5.10 | 1.86.0 | Apache-2.0 | unchanged |
| gitleaks | v8.30.1 (2026-03-21) | fixed version, not stated | – | MIT (GitHub repo licence) | binary release |
| actionlint | v1.7.12 (2026-03-30) | not stated | – | MIT (GitHub repo licence) | – |
| zizmor | v1.33.1 (2026-11-22) | not stated | – | MIT (GitHub repo licence) | – |

- **libfuzzer-sys licence (correction for §11):** the C++ files themselves carry
  `SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception` ("Part of the LLVM Project, under the Apache License v2.0
  with LLVM Exceptions", e.g. `libfuzzer/FuzzerLoop.cpp` l. 1–5 at tag `0.4.13`), while crates.io and the README say
  NCSA. LLVM relicensed; the file headers are authoritative for what is compiled. Both are GPL-3.0-compatible; the §11
  row should name `Apache-2.0 WITH LLVM-exception` as read in the files (NCSA per crate metadata).

### 5. Extra questions

- **`std::fs::File::lock` for the data-root lock (§8.1 "One instance"):** stable since **Rust 1.89.0**
  (`#[stable(feature = "file_lock", since = "1.89.0")]` on `lock`, `lock_shared`, `try_lock`, `try_lock_shared`,
  `unlock` and `TryLockError`, `library/std/src/fs.rs` at tag `1.100.1`). Docs: exclusive lock; no other handle in any
  process may lock; released when the file (and handles duplicated or inherited from it) is closed or `unlock` is
  called — i.e. at process end, as §8.1 needs. Implemented as `flock(LOCK_EX[|LOCK_NB])` on Unix and `LockFileEx`
  (`LOCKFILE_EXCLUSIVE_LOCK`) on Windows; on Windows the file must not be opened append-only. `try_lock` returns
  `TryLockError::WouldBlock` for "already running". **No extra crate (fs2, fs4, fd-lock) is needed** with MSRV 1.101.
  Caveats in the docs: the lock "may be advisory or mandatory", platform behaviour "may change"; behaviour on network
  file systems is not covered (not verified).
- **`tempfile`:** in the probe it is reached only through `proptest` (feature `fork`), `rusty-fork`, `insta` (all
  dev-dependencies) and `uds_windows` ← `zbus` on Windows; zbus is Linux-only in this stack (via `accesskit_unix`), so
  on all three platforms `tempfile` is a test-only dependency. Spurwerk does not need it directly: a write-then-rename
  save can use `File::create_new` (stable since 1.77.0, same `fs.rs`), `sync_all` and `fs::rename`. Adding it for
  `NamedTempFile::persist` is a design choice, not a necessity; if added, it is MIT OR Apache-2.0, pure Rust, 3
  `unsafe` blocks (Windows).

### Deviations from 04 §10 / §11

1. `tokio` 1.54.1 → **1.55.0** (2026-12-20); 1.54.0 yanked; LTS 1.53.x (1.53.4) is an alternative.
2. `criterion` 0.8.2 is current, but **pulls C code** (`alloca` 0.4.0 compiles `alloca.c` with `cc`); not in §11.
3. `libfuzzer-sys` 0.4.13 licence in the files is `Apache-2.0 WITH LLVM-exception`, not only NCSA.
4. System-bindings row: the prebuilt import libraries are `windows_x86_64_msvc`/`windows_aarch64_msvc` 0.52.6 via
   `windows-targets` 0.52.6 ← `windows-sys` 0.52 ← `winit` 0.30.13; the 0.61/0.62/0.101 windows-rs crates use
   raw-dylib and ship no binaries. `windows` 0.101.0 is stable (unified versioning) but the stack uses 0.62.2.
5. `zbus` 6.8.0 exists; AccessKit stays on 5.19. `objc2` licence note about Apple SDK derivation.
6. Unchanged: `tokio-tungstenite` 0.30.0, `proptest` 1.12.0, `insta` 1.49.0, `cargo-fuzz` 0.13.2,
   `libfuzzer-sys` 0.4.13, `cargo-cyclonedx` 0.5.10.

### Not verified

- RustSec advisories for these crates (left to `cargo-deny` / the advisory group).
- `unsafe` counts are line-based heuristics; `objc2`, `objc2-app-kit`, `windows*` and `rayon` were not counted.
- `alloca` has no git tags; its source was read at `HEAD`, assumed to match the published 0.4.0.
- The `windows_aarch64_msvc` 0.52.6 contents were not listed (assumed analogous to `x86_64_msvc`).
- Whether `--cfg windows_raw_dylib` builds the winit 0.30.13 stack cleanly (not built).
- Licences of gitleaks, actionlint, zizmor taken from GitHub's repository licence detection, not from the files.
- `File::lock` semantics on NFS/SMB data roots.

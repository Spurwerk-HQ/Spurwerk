# Video decoding, recording containers and codec patent terms

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/185; kept on a research branch, never merged. Last reviewed: 2026-12-20.

## Question

What can decode H.264, H.265 and MJPEG, and write recordings, in a Rust desktop app under
GPL-3.0-or-later on Windows, macOS and Linux (x86-64 and arm64), and on what terms? For each option:
licence compatibility with GPL-3.0-or-later (ADR-0004), native code and the row it would need in 04 §11,
platform coverage, effect on reproducible builds (R-SEC-12), and published figures for decode latency and
CPU load. The options asked about: pure-Rust decoders and MJPEG or JPEG decoding; OpenH264 from source and
as Cisco's binary; FFmpeg and GStreamer through their Rust bindings; the platform decoders (Media
Foundation, VideoToolbox, VA-API) and what reaches them from the Flatpak; the patent pools of H.264/AVC
and HEVC for a decoder and an encoder; MP4 and Matroska writers in Rust, and whether a recording can
store the camera's stream without decoding and re-encoding it.

Context: @greluc decided on 2026-12-20 that Spurwerk supports third-party IP and WLAN cameras on the
layout and on trains at priority S, with live view, the train camera next to its throttle, snapshots and
recordings. ADR-0004; 04 §10, §11; R-SEC-2; R-SEC-12; ADR-0014 (Flatpak); ADR-0041 rule 1 (HEIC). Input
to [Video decoding and recording: library, codecs and container](https://github.com/Spurwerk-HQ/Spurwerk/issues/187).

This is not legal advice. The patent sections report what the licensors' pages state; whether and how
they apply to a free GPL program distributed without charge is not stated on any page read.

## Answer (short)

- **Pure-Rust decoders now exist for both codecs**, all less than a year old: `rust_h264` 0.6.1 and
  `rust_h265` 0.4.1 (MIT OR Apache-2.0, one author), and `rusty_h264` 0.19.0 (BSD-2-Clause) and
  `rusty_h265` 1.0.0 (Apache-2.0) from one organisation. Each states conformance-suite results and
  performance within about 2× of FFmpeg's software decoder. `rusty_h264`'s default `asm` feature compiles
  OpenH264's NASM kernels on x86-64; the other three have no C and no assembler. MJPEG is a sequence of
  JPEG frames: `zune-jpeg` 0.5.17 (MIT OR Apache-2.0 OR Zlib, pure Rust) decodes them.
- **OpenH264** (Cisco, BSD-2-Clause, v2.7.0 of 2026-10-22) states only Constrained Baseline support in its
  README; IP cameras commonly send Main or High (not verified per camera). Cisco pays the AVC royalties
  only for its own binary, and only if the binary is downloaded separately to the user's device and the
  user can switch it off. Built from source, the distributor bears the licence fees (Cisco's FAQ).
- **FFmpeg** (9.1 of 2026-11-20, LGPL-2.1-or-later, GPL with `--enable-gpl`) and **GStreamer** (1.28.10 of
  2026-12-10, LGPL) are large native frameworks. `ffmpeg-sys-next`'s `build` feature runs `git clone` of
  FFmpeg in its build script. FFmpeg publishes no Windows or macOS binaries; GStreamer's Rust bindings
  need GStreamer installed, on Windows and macOS from GStreamer's own installers.
- **Platform decoders:** Windows' Media Foundation includes an H.264 decoder (Baseline, Main, High up to
  level 5.1); its HEVC decoder ships as the Store app "HEVC Video Extensions". VideoToolbox gives macOS
  hardware decoding. VA-API on Linux depends on the GPU driver.
- **Flatpak:** the Freedesktop 26.08 runtime's own FFmpeg is built with `--disable-decoder="h264,hevc,…"`.
  Its extension `org.freedesktop.Platform.codecs-extra` (FFmpeg 8.1.4 with `--enable-gpl`, libx264,
  libx265, libde265) is declared without `no-autodownload`, so Flatpak installs it with the runtime. Mesa's
  VA-API drivers in the GL extension are built with `video-codecs=all_free`; a "Mesa (Extra)" variant has
  `all`.
- **Patent pools:** Via LA's AVC/H.264 programme charges per unit of encoder or decoder: $0 for the
  first 100,000 units a year (one legal entity per group), then $0.20, then $0.10 above 5 million.
  HEVC has two pools, both now administered by Access Advance: HEVC Advance ("All HEVC Software" $0.80 /
  $0.40 per copy in its in-compliance rates of 2025, royalty due on a *Sale*) and the former Via LA HEVC/VVC
  programme ($0 for 100,000 units, then $0.30 / $0.20). No page read addresses free software distributed
  without charge.
- **Recording without re-encoding is possible:** `retina` 0.4.22 (RTSP client, MIT OR Apache-2.0) delivers
  the camera's encoded H.264, H.265 and MJPEG frames, and its `mp4` example writes them into an `.mp4`
  unchanged. Pure-Rust MP4 writers exist (`muxide` 0.5.0, `mp4-atom` 0.17.1); Matroska writers are young
  (`containr` 0.1.2, "in development"; `mkv-element` 0.4.0). Stream copy needs no encoder.

| Option | Latest stable (date) | Licence | GPL-3.0-or-later | Native code | Platforms | Reproducible build (R-SEC-12) | Patent position |
|---|---|---|---|---|---|---|---|
| `rust_h264` (H.264) | 0.6.1 (2026-11-03) | MIT OR Apache-2.0 | Yes | None; SIMD in Rust (`std::arch`) | All five targets (pure Rust) | Cargo only | AVC pool terms apply to the distributor |
| `rusty_h264` (H.264) | 0.19.0 (2026-12-20) | BSD-2-Clause | Yes | Default `asm`: OpenH264's NASM kernels, x86-64 only; none with `--no-default-features` | All five | With `asm`: NASM in the build environment | AVC pool terms apply |
| `rust_h265` (HEVC) | 0.4.1 (2026-11-03) | MIT OR Apache-2.0 | Yes | None | All five | Cargo only | Two HEVC pools |
| `rusty_h265` (HEVC) | 1.0.0 (2026-12-05) | Apache-2.0 | Yes | None; `unsafe` SIMD in `rusty_h265-accel` | All five | Cargo only | Two HEVC pools |
| `zune-jpeg` (MJPEG frames) | 0.5.17 (2026-12-16) | MIT OR Apache-2.0 OR Zlib | Yes | None | All five | Cargo only | Not checked |
| `openh264` + `openh264-sys2`, feature `source` | 0.9.10 (2026-11-10); bundles OpenH264 at commit `1bca623` | BSD-2-Clause | Yes | OpenH264 C++ compiled by `build.rs` with `cc`; NASM objects if `nasm` is found | All five compiled; arm64 targets not unit-tested by the crate | C++ compiler; output differs with or without `nasm` | Cisco's coverage does **not** apply |
| Cisco's OpenH264 binary, feature `libloading` | v2.7.0 (2026-10-22) | BSD-2-Clause, plus Cisco's binary licence | Loading a BSD library: yes | Prebuilt shared library, loaded at run time; SHA-256 list in the crate | Windows x86-64 and arm64, macOS arm64, Linux x86-64 and arm64 | Not in our artefact; must be downloaded separately | Covered by Cisco's AVC licence if its conditions are met |
| FFmpeg via `ffmpeg-next` / `ffmpeg-sys-next` | 9.1.0 / 9.1.1 (2026-11-11); FFmpeg 9.1 (2026-11-20) | Bindings WTFPL; FFmpeg LGPL-2.1-or-later, GPL-2.0-or-later with `--enable-gpl`, "nonfree" not redistributable | Yes, except a nonfree build | FFmpeg in C and assembler; system library, or `build` feature that clones and compiles FFmpeg | Linux system packages; no official Windows or macOS binaries; Flatpak through codecs-extra | `build`: network clone in `build.rs`; system link: outside the artefact | No patent licence; FFmpeg's legal page warns of fees |
| GStreamer via `gstreamer` | 0.25.4 (2026-09-21); GStreamer 1.28.10 (2026-12-10) | Bindings MIT OR Apache-2.0; GStreamer LGPL | Yes; GStreamer asks GPL apps to decide on proprietary plugins | Whole framework; system install or GStreamer's installers | Linux system or Flatpak runtime; Windows `.msi`, macOS `.pkg` from GStreamer | Third-party binaries in the Windows and macOS artefacts | H.264 and HEVC plugins sit in "ugly", "bad" or libav |
| Media Foundation via `windows` | 0.101.0 (2026-11-30) | MIT OR Apache-2.0 (bindings) | Yes | OS component; bindings with import libraries (04 §11 row 2) | Windows; H.264 built in, HEVC through the Store app | No effect | The OS vendor's decoder; we ship none |
| VideoToolbox via `objc2-video-toolbox` | 0.3.2 (2025-10-04) | Zlib OR Apache-2.0 OR MIT | Yes | System framework | macOS | No effect | The OS vendor's decoder |
| VA-API via `cros-codecs` / `cros-libva` | 0.0.6 (2025-06-18) / 0.0.13 (2024-12-06) | BSD-3-Clause | Yes | Links the system `libva` | Linux with a VA-API driver; also V4L2 stateless (`v4l2` feature) | No effect | Driver's codec build (Mesa `all_free` excludes them) |

## Findings

All facts were checked on 2026-12-20 at the sources listed under "Sources", for the versions named.
Crate versions, dates, licences, features and dependencies come from the crates.io API.

### 1. Pure-Rust decoders

**`rust_h264` 0.6.1** (first published 2026-04-05; repository created 2026-02-02, 11 stars)

- MIT OR Apache-2.0; MSRV 1.89; no required dependencies.
- Profiles: Baseline, Main, High, High 10 and High 4:2:2, 8 and 10 bits, 4:2:0 and 4:2:2. Not supported:
  4:4:4, lossless, SP/SI slices, FMO and arbitrary slice order (`DecodeError::Unsupported`).
- Conformance: 199 of 204 JVT vectors pass, "the same as FFmpeg"; output byte-identical to FFmpeg on its
  test streams.
- SIMD kernels for NEON (aarch64) and SSE2/SSSE3/AVX2 (x86-64); `portable-simd` needs nightly.
- `ThreadedDecoder` pipelines whole pictures across threads. Fuzzing and the amount of `unsafe` are not
  stated; benchmark figures are in `BENCHMARK.md`, which was not read.

**`rust_h265` 0.4.1** (first published 2026-04-22, same author, 1,127,598 downloads, mostly through
`heif-oxide`)

- MIT OR Apache-2.0; no dependencies. Main and Main 10 "complete"; range extensions to 12 bits in 4:2:0
  and 4:4:4; not 4:2:2 or monochrome.
- JCT-VC HEVC_v1: 147 of 147 vectors pass; 34 RExt vectors in supported formats pass.
- `unsafe` only in `src/shared.rs` (picture tables for threads). No hand-written SIMD.
- Stated speed: single-threaded 8-bit about 1.5–1.6× slower than single-threaded FFmpeg, 10-bit 1.3–1.5×
  faster; with 4 threads on 1080p fixtures 2.5–3.8× faster. Four cargo-fuzz targets (nightly).

**`rusty_h264` 0.19.0 and `rusty_h264-decoder` 0.19.0** (first published 2026-06-27, 27 releases since;
Remade With Rust, Mata Network)

- BSD-2-Clause. The codec crates are `#![forbid(unsafe_code)]`; `unsafe` sits in `rusty_h264-accel`.
- The crate description says "no assembler", but the default feature `asm` pulls in `rusty_h264-accel`,
  whose description reads "openh264 BSD-2 SIMD asm kernels … vendored (x86-64; needs nasm)"; it compiles
  to an empty library elsewhere. `--no-default-features` gives pure Rust.
- Profiles: Constrained Baseline, B slices, "most of High", interlaced and High 10 marked done; 4:2:2 and
  sub-8×8 partitions in `P_8x8` open; FMO and SP/SI not planned.
- Conformance: the README's headline says 130 of 135 JVT streams match, but its own table says "77 match,
  58 refused, 0 wrong"; the two disagree.
- Speed: single core at 720p, about 1.6–1.8× slower than FFmpeg's `h264` (130 versus 211 Mpx/s on
  Main/CABAC); CPU not named. Fuzzing found three denial-of-service bugs, now regression-tested.

**`rusty_h265` 1.0.0** (first published 2026-09-06; repository created the same day, 4 stars)

- Apache-2.0; no dependencies apart from `rusty_h265-accel` (the only crate with `unsafe`; runtime-dispatched
  AVX2, scalar twin per kernel) and an optional benchmark crate. No NASM, FFI or build script.
- Main, Main 10, Main Still Picture and range extensions to 12 bits in 4:0:0, 4:2:0, 4:2:2 and 4:4:4.
  JCT-VC HEVC_v1: 147 of 147 byte-identical by MD5.
- Single-threaded only; speed relative to FFmpeg 8.1.2 single-threaded: 0.80× on mainstream 720p 8-bit
  inter, 0.94× at 10 bits. Multi-threaded decoding is a roadmap item. Its hardening table shows 27 of 36
  items complete; the README still names version 0.6 in its text.

**Others.** crates.io lists more new pure-Rust H.264 and HEVC decoders (`h264r-decoder`, `nanocodec-h264`,
`oxideav-h265`, `zvidlib-hevc-decoder` and others), most with a few hundred downloads; they were not read.
`h264-reader` 0.10.0 and `scuffle-h264` / `scuffle-h265` parse bitstream syntax only.

**MJPEG and JPEG.** `zune-jpeg` 0.5.17 (MIT OR Apache-2.0 OR Zlib, 211 million downloads) is a pure-Rust
JPEG decoder with `x86` and `neon` SIMD features on by default; `jpeg-decoder` 0.3.2 (2025-06-21) is the
older image-rs decoder. A snapshot of an MJPEG camera can store the camera's JPEG frame unchanged.

**HEIC (ADR-0041).** Pure-Rust HEIC decoders now exist as well: `heif-oxide` 0.3.0 (MIT OR Apache-2.0,
HEVC through `rust_h265`), `zune-heic` 0.5.1 (MIT OR Apache-2.0 OR Zlib, own HEVC decoder) and
`heic-decoder` 0.1.1 (MIT OR Apache-2.0). `heic` 0.2.1 is `AGPL-3.0-only OR LicenseRef-Imazen-Commercial`,
which ADR-0004 rule 9 denies.

### 2. OpenH264

- **Project** (README, `master`): BSD licence. Encoder and decoder: "Constrained Baseline Profile up to
  Level 5.2". x86 with MMX/SSE, ARMv7 and AArch64 with NEON, C fallbacks; NASM 2.10.06 or later for the
  assembler code. Latest release v2.7.0, published 2026-10-22 (GitHub API); the GitHub release carries no
  binaries, which come from Cisco's download host.
- **Cisco's binary licence** (`BINARY_LICENSE.txt`): Cisco's AVC/H.264 patent licence from MPEG LA covers
  the binary "at no cost to you" only if (paraphrased) the binary is downloaded separately to the end
  user's device and not integrated with third-party software before download; the user can enable,
  disable and re-enable it; the software shows "OpenH264 Video Codec provided by Cisco Systems, Inc."
  where the user controls it; and the EULA or licence notices reproduce these terms. The grant covers
  personal consumer use or other uses without remuneration.
- **FAQ:** Cisco covers "the licensing fees for its own binary module"; products "must download it at the
  time the product or project is installed"; a team building from source "is responsible for paying all
  applicable license fees". Whether a later download, started by the user, satisfies "at the time … is
  installed" is not stated.
- **`openh264` / `openh264-sys2` 0.9.10** (BSD-2-Clause, MSRV 1.85):
  - Feature `source` (default) compiles the bundled OpenH264 (commit `1bca623…`, not matched to a release
    tag here) with `cc`, and with `nasm-rs` where a NASM configuration exists for the target and `nasm` is
    present; otherwise it builds without assembler. An environment variable switches NASM off.
  - Feature `libloading` loads Cisco's library at run time. The crate carries `hashes-2.7.0.txt` with the
    SHA-256 of every Cisco binary of 2.7.0 (Windows x86, x86-64 and arm64; macOS x86-64 and arm64; Linux
    x86, x86-64, arm and arm64; Android; iOS) and offers a constructor that accepts only a well-known blob.
  - Platform table: x86-64 Windows, Linux and macOS compiled and unit-tested; `aarch64-pc-windows-msvc`,
    `aarch64-unknown-linux-gnu` and `aarch64-apple-darwin` compiled only.
  - Published figures (Ryzen 9 7950X3D, Windows 11, one thread, `ns/iter` of a decode bench): 1920×1080
    5.70 ms without NASM, 2.80 ms with NASM; 512×512 CABAC 1.10 / 0.53 ms. The crate's bench decodes a
    CABAC stream, while OpenH264's README names Constrained Baseline only; which profiles the decoder
    accepts in practice was not checked.
- **Flatpak:** the 26.08 platform metadata declares no OpenH264 extension (see §5).

### 3. FFmpeg and GStreamer

**FFmpeg 9.1 "Gauss"** (2026-11-20). FFmpeg "only provides source code"; Windows and macOS builds are
third-party. Its legal page: LGPL 2.1 or later; optional GPL parts make the whole GPL; `--enable-nonfree`
is to be avoided. LGPL checklist: no `--enable-gpl` or `--enable-nonfree`, dynamic linking, source for the
exact binaries with the configure line, no GPL libraries such as libx264. On patents the authors "are not
lawyers"; for commercial products they warn that MPEG LA "is vigilant and diligent about collecting".

- `ffmpeg-next` 9.1.0 and `ffmpeg-sys-next` 9.1.1 (both 2026-11-11, WTFPL). The README calls the crate
  "in maintenance mode" and lists support "from 3.4 til 8.0", although the crate's 9.1 version tracks
  FFmpeg 9.1 by its versioning rule.
- `ffmpeg-sys-next`'s build script finds FFmpeg through `pkg-config`, `vcpkg` or `FFMPEG_DIR`; its `build`
  feature runs `git clone https://github.com/FFmpeg/FFmpeg` and compiles it, with features for GPL,
  version 3, nonfree, x264, x265, OpenH264, VA-API, VideoToolbox and others.
- `rsmpeg` 0.18.0 (MIT, FFmpeg 8.0) and `rusty_ffmpeg` 0.17.0 (MIT, FFmpeg 8.1) are alternative bindings.
- The Freedesktop SDK's FFmpeg element marks 17 CVEs as fixed in its FFmpeg 8.1.4 (2 of 2025 and 15 of
  2026), a measure of the C decoders' exposure to untrusted input (R-SEC-2).

**GStreamer 1.28.10** (2026-12-10; 1.29 is the development series). Its licensing FAQ: core and plugins
LGPL; plugins "with known patent issues" go into gst-plugins-ugly, new plugins start in gst-plugins-bad.
For GPL applications it says developers must "make an active decision on whether you want your
application to be used together with proprietary plugins", by choosing LGPL, MPL or BSD, or by adding a
GPL exception for plugins.

- `gstreamer` 0.25.4 (MIT OR Apache-2.0, MSRV 1.92) needs GStreamer and gst-plugins-base 1.14 or later.
  Linux uses the distribution's packages; on macOS and Windows the README recommends GStreamer's official
  `.pkg` / `.msi` binaries (runtime and devel), matched to MSVC or MinGW on Windows.

### 4. Platform decoders

- **Media Foundation H.264 decoder** (page updated 2024-06-20): Baseline, Main and High up to level 5.1,
  4:2:0 or monochrome, 48×48 to 4096×2304; DXVA 2 for Main-compatible streams; `CODECAPI_AVLowLatencyMode`
  since Windows 8; minimum client Windows 7, desktop apps only; DLL `Msmpeg2vdec.dll`.
- **Media Foundation H.265 decoder** (page updated 2021-01-07): Main, Main Still Picture and Main10, 4:2:0;
  DX11 and DX12 DXVA; `CODECAPI_AVLowLatencyMode`; minimum client Windows 10; DLLs `hevcdecoder.dll` and
  `hevcdecoder_store.dll`. The Store lists the app "HEVC Video Extensions"; its page did not render for an
  automated read, so its price and its hardware requirement are not verified.
- **VideoToolbox:** "a low-level framework that provides direct access to hardware encoders and
  decoders", with `VTDecompressionSession`; `VTIsHardwareDecodeSupported` (macOS 10.13 and later) tells
  whether a codec decodes in hardware. Apple states no profile list on the pages read.
- **VA-API:** `cros-codecs` 0.0.6 (ChromeOS, BSD-3-Clause) decodes through VA-API (`vaapi` feature, with
  `cros-libva`) or V4L2 stateless (`v4l2` feature), for Linux only. Mesa's `video-codecs` build option
  defaults to `all_free`; its text says distributions "might want to consult their legal department"
  before enabling more, and lists `h264dec` and `h265dec` as separate choices.
- None of the three publishes decode-latency or CPU figures on the pages read.

### 5. What reaches the Flatpak (Freedesktop runtime 26.08, branch `release/26.08`)

- `components/ffmpeg.bst`, "Base ffmpeg we ship in the SDK, no patented codecs": decoders from Fedora's
  allowed list plus `--disable-decoder="h264,hevc,vc1,vvc"`. `mjpeg` is among its decoders.
- `extensions/codecs-extra/ffmpeg.bst`: the same FFmpeg (8.1.4) with `--enable-encoders --enable-decoders
  --enable-libx264 --enable-libx265 --enable-gpl`; the extension also carries libde265, libheif and
  GStreamer's x264 plugin, installed under `/usr/lib/<triplet>/codecs-extra`.
- The platform metadata declares `org.freedesktop.Platform.codecs-extra` without `no-autodownload`, and
  `flatpak-metadata(5)` defines that key as whether to download the extension automatically with its
  runtime; so it is installed with the runtime. `GST_PLUGIN_SYSTEM_PATH` includes its GStreamer folder.
- GPU drivers: `org.freedesktop.Platform.GL` (Mesa, `-Dgallium-va=enabled`, `video_codecs: all_free`) and
  a "Mesa (Extra)" build with `video_codecs: all` whose metainfo says it "includes extra video codecs";
  `org.freedesktop.Platform.VAAPI.Intel` (download-if `have-intel-gpu`) and `VAAPI.nvidia`. The app
  reaches them through `--device=dri`, which ADR-0014 already grants.

### 6. Patent pools

**H.264/AVC — Via LA** (programme page; patent list updated 2026-11-01): a unit is a decoder, an encoder
or a product with one of each; per year $0 for units 1–100,000 ("available to one legal entity in an
affiliated group"), $0.20 for 100,001–5,000,000, $0.10 above; enterprise cap $9.75 million a year since
2017. End users of OS-incorporated codecs may use them for personal, consumer and internal business
purposes. The page names no expiry and no count of remaining patents, and points to the licence agreement
as the only definitive terms. It does not address software distributed without charge.

**HEVC — HEVC Advance (Access Advance)**, Program Overview July 2025 (the page now links a July 2026
edition, not read):

- Licenses decoders and encoders in "Consumer HEVC Products, whether made available in devices, software
  or through Cloud Based Services"; royalty due "upon the Sale" where a listed patent is in force in the
  country of manufacture or sale; licences are granted "to parties that Sell" such products.
- "Royalties are due for HEVC Software Sold separately from a device". In-compliance rate with trademark
  discount for "All HEVC Software": $0.80 (Region 1) / $0.40 (Region 2); standard rate $1.067 / $0.533;
  $25,000 annual credit; caps exclude "certain HEVC Software".
- Not licensed: transmission of HEVC content by non-physical means, and products for encoding commercial
  content except recording devices such as cameras.
- The 2025-07-21 announcement: a 25 % rate adjustment for new licensees from 2026-01-01; licensees who
  joined by 2025-12-31 keep their rates through 2030.

**HEVC — former Via LA HEVC/VVC programme**, acquired by Access Advance on 2025-12-15 and run by Video
Codec Licensing LLC (patent list updated 2026-10-01): $0 for units 1–100,000 a year (one legal entity per
group), then $0.30 (R1) / $0.20 (R2); enterprise cap $30 million; coverage from 2013-05-01.

**Encoders.** Both pools license encoders on the same terms as decoders. A recording written by stream
copy contains the camera's bitstream and involves no encoder; re-encoding would add one (and x264 or
x265 under the GPL, in codecs-extra).

### 7. Recording: MP4 and Matroska writers, stream copy

| Crate | Latest stable (date) | Licence | What it does |
|---|---|---|---|
| `retina` | 0.4.22 (2026-11-12) | MIT OR Apache-2.0 | RTSP client: H.264 (RFC 6184), H.265 (RFC 7798), MJPEG (RFC 2435), AAC, Opus, G.711, ONVIF metadata; RTP over TCP interleaved complete, UDP "experimental"; "In production use in Moonfire NVR", "lightly / unevenly tested", depacketizers fuzzed in CI; MSRV 1.96; depends on `tokio` |
| `muxide` | 0.5.0 (2026-10-19) | MIT OR Apache-2.0 | Pure-Rust MP4 muxer for already-encoded H.264 and H.265 (Annex B), AV1, VP9, AAC, Opus; fragmented MP4 and fast-start; no MJPEG; default feature `cli` pulls in `clap` |
| `mp4-atom` | 0.17.1 (2026-11-04) | MIT OR Apache-2.0 | Low-level encoder and decoder of ISO BMFF boxes "without validation or interpretation" |
| `containr` | 0.1.2 (2026-12-07) | Apache-2.0 | MP4/MOV and Matroska/WebM demuxer and muxer, own EBML code, "no C library"; stream copy into Matroska with `avc1` / `hvc1`; non-seeking Matroska output; "In development", first published 2026-11-05 |
| `mkv-element` | 0.4.0 (2026-03-02) | MIT | Matroska/WebM element reader and writer, 6,584 downloads |
| `broadcast-matroska` | 0.2.1 (2026-12-17) | MIT OR Apache-2.0 | EBML and Matroska element syntax, sans-IO reader and writer, first published 2026-12-04 |
| `shiguredo_mp4` | 2026.5.0 (2026-08-28) | Apache-2.0 | MP4 library, no dependencies; not read further |
| `mp4` | 0.14.0 (2023-08-01) | MIT | No release for over three years |
| `webm` | 2.2.1 (2026-08-25) | MPL-2.0 | Not read; WebM itself carries VP8, VP9 and AV1, not H.264 or HEVC |

- **Stream copy works:** `retina`'s `examples/client/src/mp4.rs` ("Proof-of-concept `.mp4` writer")
  writes the depacketized frames of an `h264`, `h265` or `jpeg` stream into `mdat`, with the parameters
  in a `moov` at the end; it points to Moonfire NVR for a tested writer with `moov` first and fragmented
  MP4. Neither decoding nor encoding takes place.
- **Writing as the stream arrives:** `retina`'s example writes `moov` only when the recording ends.
  `muxide` writes fragmented MP4, and Matroska's Segment and Cluster may have unknown size (RFC 9559
  §5.1, "unknownsizeallowed: True"), so both can be written without seeking back. How a player handles a
  file cut off by a crash was not checked for either. RFC 9559 refers the codec IDs to the separate
  Matroska codec specification, which was not read.
- **Snapshots** need one decoded frame and an image writer (PNG is planned in 04 §10), or, for MJPEG, the
  camera's JPEG frame as it is.

## Differences from the plan

- **04 §10** has no row for video decoding, an RTSP client or an MP4 or Matroska writer; 04 §6.1 has no
  row for a video container (R-IO-13 needs one before a writer is written).
- **04 §11 and ADR-0041 rule 1** expect a *native* HEIC decoder. Pure-Rust HEVC and HEIC decoders now
  exist (`rust_h265`, `rusty_h265`, `heif-oxide`, `zune-heic`, `heic-decoder`), so the HEVC patent
  question remains while the native-code row may not be needed. The same decoder could serve camera HEVC
  and HEIC photos.
- **Supply chain (AGENTS.md):** Cisco's route needs the binary downloaded separately to the user's device,
  which meets "no automatic download of code" and the privacy gate (a new destination, Cisco's download
  host); `ffmpeg-sys-next`'s `build` feature downloads in `build.rs`, which the supply-chain rules read
  for before a dependency is accepted.
- **R-SEC-12:** OpenH264 from source changes its output with the presence of `nasm`; `rusty_h264`'s default
  `asm` feature needs NASM too. A reproducible build would pin NASM or switch it off.
- **Flatpak (ADR-0014):** the Flatpak gets H.264 and HEVC decoding from the runtime's codecs-extra extension
  without Spurwerk shipping a decoder; the AppImage, DEB, RPM, MSI and macOS packages do not, so the
  packages would differ unless the app carries its own decoder.
- **02's "video through an external encoder, never linked"** (camera paths in 3D, R-SCN-6) points the same
  way as stream copy: recording needs no encoder.
- **Data flows (04 §9.3):** cameras on the LAN and on trains are new destinations of the privacy gate; not
  part of this ticket.

## Not verified

- Whether the AVC and HEVC pools treat a free GPL program distributed without charge as a royalty-bearing
  unit or "Sale"; the AVC and HEVC licence agreements themselves; the HEVC Advance July 2026 overview and
  its 2026 software rate; patent expiry dates in any country. This needs legal review, not research.
- Whether a download that the user starts after installation meets Cisco's "at the time … installed".
- Which H.264 profiles OpenH264 2.7.0 actually decodes beyond Constrained Baseline, and which profiles
  typical IP cameras send.
- The Store page of "HEVC Video Extensions" (price, hardware requirement) and Media Foundation on Windows
  arm64; VideoToolbox's supported profiles.
- The Intel and NVIDIA VA-API extensions' codec builds; the branch name of "Mesa (Extra)"; Mesa's mapping
  of `all_free` to codecs.
- GPL compatibility of WTFPL from the FSF's licence list (the page answered with HTTP 429); libva's licence.
- Benchmarks were read as published, not run; `rust_h264`'s `BENCHMARK.md`, `zune-jpeg`'s SIMD code and
  `unsafe` surface, and the internals of `muxide`, `containr` and `mp4-atom` were not read.
- No build was run for any target, inside the Freedesktop SDK or on the AppImage build host.

## Sources

All read on 2026-12-20.

- crates.io API: `https://crates.io/api/v1/crates/<name>` and `/<version>/dependencies` for every crate named.
- rust_h264 README: https://github.com/roticv/rust_h264 (branch `trunk`)
- rust_h265 README: https://github.com/roticv/rust_h265 (branch `trunk`)
- rusty_h264 README: https://github.com/remade-with-rust/rusty_h264
- rusty_h265 README: https://github.com/Remade-With-Rust/rusty_h265
- OpenH264 README and RELEASES: https://github.com/cisco/openh264; releases API: https://api.github.com/repos/cisco/openh264/releases/latest
- OpenH264 binary licence: https://www.openh264.org/BINARY_LICENSE.txt; FAQ: https://www.openh264.org/faq.html
- openh264-rs README, `openh264-sys2/build.rs`, `src/lib.rs`, `src/blobs/hashes-2.7.0.txt`, `upstream/VERSION`: https://github.com/ralfbiedert/openh264-rs
- FFmpeg legal: https://ffmpeg.org/legal.html; download: https://ffmpeg.org/download.html
- rust-ffmpeg README: https://github.com/zmwangx/rust-ffmpeg; rust-ffmpeg-sys `build.rs`: https://github.com/zmwangx/rust-ffmpeg-sys
- GStreamer licensing FAQ: https://gstreamer.freedesktop.org/documentation/frequently-asked-questions/licensing.html; releases: https://gstreamer.freedesktop.org/releases/
- gstreamer-rs README (docs.rs): https://docs.rs/crate/gstreamer/latest
- Media Foundation H.264 decoder: https://learn.microsoft.com/en-us/windows/win32/medfound/h-264-video-decoder
- Media Foundation H.265 decoder: https://learn.microsoft.com/en-us/windows/win32/medfound/h-265---hevc-video-decoder
- VideoToolbox: https://developer.apple.com/documentation/videotoolbox and `VTIsHardwareDecodeSupported(_:)`
- Mesa `meson.options`: https://gitlab.freedesktop.org/mesa/mesa (branch `main`)
- Freedesktop SDK, branch `release/26.08`: `elements/components/ffmpeg.bst`, `elements/include/ffmpeg.yml`, `elements/extensions/codecs-extra/*`, `elements/extensions/mesa/*`, `elements/flatpak-images/platform.bst`: https://gitlab.com/freedesktop-sdk/freedesktop-sdk
- flatpak-metadata(5): https://github.com/flatpak/flatpak/blob/main/doc/flatpak-metadata.xml
- Via LA AVC/H.264: https://www.via-la.com/licensing-programs/avc-h-264/
- Via LA HEVC/VVC: https://www.via-la.com/licensing-programs/hevc-vvc/
- HEVC Advance: https://accessadvance.com/licensing-programs/hevc-advance/; Program Overview July 2025: https://accessadvance.com/wp-content/uploads/2021/06/HEVC-Advance-Program-Overview-July-2025.pdf; pricing through 2030: https://accessadvance.com/2025/07/21/access-advance-announces-hevc-advance-and-vvc-advance-pricing-through-2030/
- retina README and `examples/client/src/mp4.rs`: https://github.com/scottlamb/retina
- muxide README: https://github.com/Michael-A-Kuykendall/muxide; mp4-atom README: https://github.com/kixelated/mp4-atom; containr README: https://github.com/ml-rust/containr
- RFC 9559 (Matroska, October 2024): https://www.rfc-editor.org/rfc/rfc9559.html

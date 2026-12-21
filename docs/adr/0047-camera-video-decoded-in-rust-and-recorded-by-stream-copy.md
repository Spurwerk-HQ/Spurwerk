# ADR-0047 — Camera video decoded in Rust and recorded by stream copy

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-21.

- **Status:** Proposed. Decided by @greluc on 2026-12-21; accepted once the
  [camera decoding spike](https://github.com/Spurwerk-HQ/Spurwerk/issues/200) has chosen the
  decoders and the MP4 writer; the
  [patent position](https://github.com/Spurwerk-HQ/Spurwerk/issues/207) was decided by @greluc on
  2026-12-21 (O-93, rule 7) on the reading of the
  [patent licence agreements](https://github.com/Spurwerk-HQ/Spurwerk/issues/201)
- **Date:** 2026-12-21
- **Deciders:** @greluc
- **Related:** R-HW-26 to R-HW-28, R-SEC-2, R-SEC-12, R-SAFE-11 · O-52 · O-93 · ADR-0004 ·
  ADR-0011 · ADR-0013 · ADR-0041 · ADR-0044 · ADR-0051 · [04](../plan/04-architecture.md) §6.1, §10, §11 ·
  [research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/video-decoding-and-recording/docs/research/video-decoding-and-recording.md) ·
  [patent research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/avc-hevc-patent-licences/docs/research/avc-hevc-patent-licences.md)

## Context

ADR-0044 lets the desktop app show third-party cameras that send H.264, H.265 or MJPEG over
RTSP 1.0 or HTTP, and record them, and leaves the decoder, the recording writer and their patent
position to an ADR of their own.

The research on branch `research/video-decoding-and-recording` (never merged, every source read on
2026-12-20, nothing built or run) found:

- Pure-Rust decoders exist for both codecs, all under a year old: `rust_h264` 0.6.1 and
  `rust_h265` 0.4.1 (MIT OR Apache-2.0, one author), `rusty_h264` 0.19.0 (BSD-2-Clause; its
  default `asm` feature compiles NASM kernels) and `rusty_h265` 1.0.0 (Apache-2.0). Each states
  conformance results and a speed within about twice that of FFmpeg's software decoder.
  `zune-jpeg` 0.5.17, already chosen for JPEG headers (04 §10), decodes MJPEG frames.
- OpenH264 states only Constrained Baseline; Cisco pays the AVC royalties only for its binary
  downloaded separately to the user's device. FFmpeg and GStreamer are large native frameworks
  without a patent licence. The platform decoders cover Windows and macOS, while Mesa's VA-API
  drivers leave out H.264 and HEVC.
- The AVC pool charges nothing for the first 100,000 units a year; HEVC Advance charges per copy
  "upon the Sale", the former Via LA HEVC/VVC programme nothing for the first 100,000 units. No
  page read says how a free program distributed without charge is treated. (Corrected
  2026-12-21: the patent research below found documents that do.)
- The patent research on branch `research/avc-hevc-patent-licences` (never merged, every source
  read on 2026-12-21, not legal advice) found:
  - In all three pools the distributor is the licensee, not the user. The only AVC agreement text
    available, a copy of 2007, counts copying and transfer as a "Sale" without a price; the
    current AVC agreement and both HEVC agreements were not available without a request form or
    a signed licence. Access Advance's FAQ answers for software free to download that HEVC
    software downloaded by users "in general" needs a licence, with unnamed exceptions.
  - AVC and the former Via LA HEVC/VVC programme charge nothing for 100,000 units a year, for one
    legal entity per group, within a signed licence; HEVC Advance has no free tier and lists
    software at $1.00 a copy in Region 1 in its July 2026 overview. No document names free
    software or a natural person; the 2007 AVC text defines a legal entity as a corporation,
    company, partnership "or other entity".
  - HEVC Advance estimates its last Main and Main 10 patents to expire on 2034-01-06 in Germany
    and the EU and 2036-07-25 in the US; the AVC and former Via LA lists give no dates, and their
    newest sampled patents run to about 2037.
  - No pool treats still images apart: a HEIC decoder (ADR-0041 rule 1) is an HEVC decoder.
  - Firefox and Fedora rely on Cisco distributing its OpenH264 binary; VideoLAN holds software
    patents inapplicable to VLC under French and European law; the Freedesktop SDK leaves the
    H.264 and HEVC decoders out of its base FFmpeg; of the four pure-Rust decoders only
    `rusty_h265` mentions patents and makes "no licensing representation".
- `retina` 0.4.22 delivers a camera's encoded frames, which a recording can store unchanged in
  MP4 (`muxide` 0.5.0 writes fragmented MP4, `mp4-atom` 0.17.1 serialises boxes); Matroska
  writers in Rust are still in development. No encoder is needed.

## Decision

1. **Decoding in Rust.** The desktop app decodes camera video with pure-Rust decoders on every
   target, without native code, platform decoders, FFmpeg, GStreamer or a downloaded codec. It
   decodes H.264, H.265 and MJPEG (ADR-0044 rule 1), MJPEG with `zune-jpeg`. The H.264 and H.265
   decoders are chosen by the camera decoding spike from `rust_h264` and `rusty_h264` without
   default features, and from `rust_h265` and `rusty_h265`, each read again at source. H.265
   decoding sits behind a Cargo feature `hevc` (rule 7).
2. **Recording by stream copy.** A recording stores the camera's encoded stream unchanged in
   fragmented MP4 (ISO/IEC 14496-12 with 14496-15 for H.264 and H.265; MJPEG as JPEG samples),
   written fragment by fragment so that an interrupted recording stays playable. Spurwerk
   contains no video encoder. The spike chooses the writer and checks its output with a
   validator; its row goes into the format register.
3. **Start of a recording.** For every open camera the frames since the last key frame are held
   in memory, bounded by the limits of rule 5, and a recording starts with that key frame.
4. **Isolation.** Each camera decodes on a thread of its own (ADR-0044 rule 6). A panic of a
   decoder is caught at that thread's boundary, so release builds keep `panic = "unwind"`; a frame
   that exceeds its time budget counts as a hang. Either marks the camera as lost and retries it
   as ADR-0044 rule 5 says. Nothing of this touches the emergency-stop path or the operation
   runtime.
5. **Limits (R-SEC-2).** Before a frame reaches a decoder, its size is checked from the parameter
   sets or the JPEG header: H.264 up to level 5.2 (at most 9,437,184 luma samples, 4096 × 2304)
   and H.265 up to level 5.1 (at most 8,912,896); an MJPEG or JPEG picture at most 9,437,184
   samples and 8 MiB. A
   stream beyond these is refused with a message. These values are settings that can only be made
   stricter.
6. **Fuzzing.** Every decoder and the parsing of parameter sets and JPEG headers get fuzz targets
   through our own wrapper (ADR-0018), as do the depacketised frames the writer receives.
7. **Patents (O-93).** The reading of the pools' documents is recorded under Context; they neither
   settle nor exempt a free GPL program distributed by an individual. On it @greluc decided on
   2026-12-21:
   - Spurwerk takes no patent licence, and the project neither requests the pools' agreements nor
     asks the pools.
   - Before the first release whose artefacts contain the H.264 decoder, @greluc obtains legal
     advice on four questions: whether an individual distributing free copies is a licensee or
     "Legal Entity", whether a free download is a "Sale" under the current agreements, whether the
     listed patents can be enforced in Germany, and whether a pool licence fits GPL-3.0 §§ 11 and 12.
     No such release appears before that advice; a release with MJPEG only may.
   - H.265 decoding is the Cargo feature `hevc`, which no release artefact contains. CI builds and
     tests it; the user guide says how to build Spurwerk with it. A release with H.265 needs a new
     decision under O-93.
   - Without `hevc`, an H.265 camera is recognised and its panel says in text that this build does
     not show H.265 and that the camera can be switched to H.264 or MJPEG; it shows no picture and
     records nothing. HEIC photos follow ADR-0051.
   - The release notes and the user guide state which codecs a build contains, that the project
     holds no patent licence for H.264 or HEVC and that HEVC is left out for that reason, without
     judging whether a user needs a licence.
8. **Performance.** The performance target of a camera view (latency from a frame's arrival to its
   presentation, frame rate and CPU with several cameras) is set from the spike's measurements in
   the reference profile, as a requirement measured by the method of O-52.

## Consequences

- One decoding path on all five targets, built by Cargo alone, reproducible (R-SEC-12) and
  fuzzable; no new row in 04 §11 and no new data flow.
- No hardware decoding: several 4K cameras cost CPU, which the spike measures; if the target cannot
  be met, a new ADR reconsiders platform decoders.
- The chosen decoders are young and few hands maintain them; they are read again at every update.
- A recording plays in common players because it keeps the camera's codec; a recording of an
  H.265 camera needs a player with HEVC.
- Releases show H.264 and MJPEG cameras only; an H.265 camera needs switching or a build with
  `hevc`. The first release with H.264 waits for legal advice, which M5's acceptance names.
  Waiting for the patents to expire is no option before 1.0: HEVC Advance estimates its last Main
  and Main 10 patents to 2034 in Germany and the EU and 2036 in the US.
- CI builds and tests the camera code with and without `hevc`; the H.265 decoder keeps its fuzz
  targets.

## Alternatives considered

- **Platform decoders with a Rust fallback** — rejected: three bindings with `unsafe` surface, HEVC
  on Windows only through a Store app, and Linux would still need the Rust decoders.
- **FFmpeg or GStreamer** — rejected: large native frameworks, no official Windows or macOS
  binaries of FFmpeg, GStreamer's own installers, no patent licence.
- **Cisco's OpenH264 binary** — rejected: a code download to the user's device and a new
  destination, Constrained Baseline only, no HEVC.
- **H.264 and MJPEG only, without H.265 code** — rejected: the H.265 decoder stays chosen,
  measured and tested, so that a later decision under O-93 can ship it without new work.
- **H.265 shipped but switched off** — rejected: a switched-off decoder in an artefact is still
  distributed.
- **MJPEG only before legal advice** — rejected: most IP cameras send H.264 or H.265 over RTSP.
- **Legal advice now, or asking the pools** — rejected by @greluc: nothing ships a decoder before
  M5, and a request makes the project known to the licensors without settling the question.
- **Re-encoding recordings** — rejected: it needs an encoder with native code and its own patent
  fees.
- **Matroska** — rejected: its Rust writers are still in development, and QuickTime does not play
  it.
- **Starting a recording at the next key frame** — rejected: the recording would begin up to a
  key-frame interval after the user asked for it.
- **A decoder process per camera** — rejected: a helper program in every package and frames over
  shared memory, for faults that the thread boundary, the time budget and the size checks contain.

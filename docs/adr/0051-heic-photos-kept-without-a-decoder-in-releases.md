# ADR-0051 — HEIC photos kept without a decoder in releases

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-21.

- **Status:** Accepted on 2026-12-21 by @greluc, decided under O-93; it supersedes the sentences
  of ADR-0041 rule 1 on how HEIC is read
- **Date:** 2026-12-21
- **Deciders:** @greluc
- **Related:** R-COL-1 · R-SEC-2 · O-87 · O-93 · ADR-0029 · ADR-0041 · ADR-0047 ·
  [04](../plan/04-architecture.md) §6.1, §10, §11 · [05](../plan/05-roadmap.md) M6 ·
  [patent research](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/avc-hevc-patent-licences/docs/research/avc-hevc-patent-licences.md)

## Context

ADR-0041 rule 1 lets the Collection accept HEIC photos and read them with a decoder chosen before
M6, pure Rust first. HEIC stores HEVC images in HEIF (ISO/IEC 23008-12). Photos travel both ways
between Spurwerk and Depot (O-87), so a HEIC photo from a phone can arrive from Depot as well as
from an import.

The patent research of 2026-12-21 found that no HEVC pool treats still images apart: a HEIC
decoder is an HEVC decoder under the same terms as camera video. Under O-93 @greluc decided that
no release artefact contains HEVC decoding; it is the Cargo feature `hevc` (ADR-0047 rule 7).

ADR-0041 rule 2 already removes a photo's metadata without decoding or encoding its image data.
In HEIF, Exif and XMP metadata are items of their own beside the coded image items.

## Decision

1. **Accepted in every build.** The Collection accepts HEIC (`image/heic`) up to 20 MiB per photo,
   from an import and from Depot, in every build.
2. **Kept without a decoder.** ADR-0041 rule 2 applies unchanged: the metadata items are removed
   at the level of the HEIF container, the coded image is kept as it is, and the photo is stored
   and sent as written after the removal. No HEVC decoder is needed for this.
3. **Preview only with `hevc`.** A build with the Cargo feature `hevc` decodes HEIC for previews,
   with the decoder chosen before M6 as ADR-0041 rule 1 says (pure Rust first, native only with its
   row in 04 §11 and @greluc's approval). A build without it shows a placeholder that says in text
   that this build does not show HEIC photos and that the photo is kept unchanged.
4. **Untrusted input.** The HEIF container parser that removes metadata works under the limits of
   ADR-0041 rule 5 and has its own fuzz target, in every build.
5. **Checked in M6.** Before M6 it is checked with real photos from current phones that the
   metadata items can be removed without decoding and the result stays valid HEIF. If it cannot,
   a new decision under O-93 is made before HEIC is accepted.

## Consequences

- HEIC photos from phones and from Depot reach the Collection and go back to Depot without loss,
  and without an HEVC decoder in any release.
- A release shows no picture of a HEIC photo; the user sees the placeholder or opens the photo with
  the operating system's program.
- The HEIF writer of the format register (04 §6.1) is needed in every build; the HEIC decoder only
  with `hevc`.
- A later decision under O-93 that ships HEVC brings previews to releases without changing the
  stored photos.

## Alternatives considered

- **Refuse HEIC in releases** — HEIC photos from Depot could not enter the Collection, and the user
  would convert every phone photo first.
- **Decode HEIC in releases while camera HEVC stays out** — the same HEVC patents apply to both.
- **Convert HEIC to JPEG on import** — needs the same decoder (ADR-0041).

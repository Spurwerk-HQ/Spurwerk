# ADR-0060 — Analysis of the WinTrack plan format before 1.0

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-24.

- **Status:** Accepted on 2026-12-24 by @greluc. It is the ADR that ADR-0021 rule 1 asks for, and
  for the analysis of this one format it is an exception from that rule's wait for O-21 and 1.0;
  its rule 3 superseded in its date and its wait for O-21 by
  [ADR-0062](0062-import-of-wintrack-plans-in-m1a-without-the-legal-review.md)
- **Date:** 2026-12-24
- **Deciders:** @greluc
- **Related:** R-IO-8a · R-IO-17 · R-LIB-1 · R-SEC-2 · O-21 · ADR-0004 · ADR-0007 · ADR-0020 ·
  [ADR-0021](0021-specifications-and-rule-sources-of-others.md)

## Context

R-IO-8a imports WinTrack plans (`.tra`), but WinTrack publishes no plan format. ADR-0021 rule 1
therefore puts any import of the format after O-21, an accepted ADR and 1.0. Whether the import is
feasible at all was open.

@greluc asked for an example importer on 2026-12-24 and allowed the analysis as a spike, on his own
plan files only. The spike read 25 published layout suggestions for Tillig's H0 Elite track, all with
the format version 7.1 in their settings:

- Every file is read completely: written again from the model, each is identical byte for byte.
- Every one of the 10,934 objects is imported. All 7,171 joints are stored on both sides; 11 of them
  gap by more than 1.5 mm, 4.9 mm at most, and one has a height step, of 12 mm.
- A plan stores one endpoint per piece. The others follow from the neighbours' positions, or for cut
  flex track from the plan itself. Free stalls of turntables stay unresolved, 247 in five plans.
- Library articles appear only as numbers. For Tillig's H0 Elite track the number is the article
  number less 80,000: flex track cut in the plans names its article (85125), and the radii derived
  from the plans (366, 425, 484 and 543 mm) are those on
  [Tillig's page](https://www.tillig.com/eng/Elite_Gleissysteme.html) (checked 2026-12-24).
- The 3,515 buildings, trees and other library objects have a position but neither name nor shape in
  the file. Only the program's own library holds those, and it is not read.

## Decision

1. The format is analysed from plan files alone. WinTrack is never decompiled or disassembled, and
   its article library, a database of its maker, is neither read nor copied.
2. Until the product import is built, the result is an example crate, a spike under
   `spike/wintrack-import/` that no product crate uses. Plan files are never committed; its tests
   write synthetic plans and use the user's own only through `SPWK_REAL_LAYOUTS`.
3. The import in the product stays after 1.0 and still waits for O-21. It becomes an importer behind
   the extension point of ADR-0007, with a preview (R-IO-17), limits and a fuzz target.
4. An article number inferred from a library number is a suggestion that the user confirms in the
   preview; a piece without a match is imported as free track.
5. A library object without a name is imported as a marker at its position and listed in the preview.

## Consequences

- R-IO-8a is known to be feasible, and its open part is small: O-21, and plans of other versions.
- The spike has seen format version 7.1 only. Whether WinTrack 9.0 and later write the same format is
  **unverified**; other versions may fail or need work, and the reader rejects what it does not know.
- Some fields stay undecoded and are kept as bytes: the settings block, the view state, four flags
  and the filler after an object's heights.
- The geometry learnt from a plan covers only the articles whose neighbours reveal it.
- Reading undocumented data carries a legal rest risk that O-21 has not settled.

## Alternatives considered

- **Waiting until after 1.0, as ADR-0021 says** — safest, but leaves the feasibility of a requirement
  of priority S open for years.
- **Reading WinTrack's article library for names and shapes** — would resolve every object, but the
  library can carry the database right (O-21), and users without WinTrack do not have it.
- **DXF exported by WinTrack** — documented, but it needs the program and loses articles, joints and
  heights.

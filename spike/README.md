# Spikes

Example and trial code that answers a question of the plan. No product crate uses it; each spike's
result goes as text into the register row or ADR it answers.

| Spike | Question | Answers |
|---|---|---|
| [`import-xtrackcad/`](import-xtrackcad/) | Can XTrackCAD layouts and parameter files be imported with every track piece connected? | R-IO-1, R-IO-2, R-IO-17 |

## import-xtrackcad

A library with an example program, meant as the starting point of the crate `import-xtrackcad`
([04](../docs/plan/04-architecture.md) §3):

- `import_layout` reads a layout (`.xtc`, or the archive `.xtce`) into an `ImportPlan`: layers, track
  with ends, paths and turnout positions, joints, heights, drawings and labels.
- `import_library` reads a parameter file (`.xtp`) into Catalogue entries: track articles,
  structures and vehicles.
- `match_articles` finds the article of each track piece by manufacturer, number and scale, and
  compares the shape.
- `ImportSummary` and the findings are the preview of R-IO-17. Whatever is left out is a finding with
  its line in the file; damage to one object does not stop the import.

Everything a caller sees is in Spurwerk's conventions: millimetres, degrees counter-clockwise from the
x axis, y up, ends numbered from 0.

From `spike/import-xtrackcad`:

```powershell
cargo test --locked
```

```powershell
cargo run --locked --example inspect -- "<layout or parameter file>" --scales "<installation>\xtrkcad.xtq" --params "<installation>\params" --svg plan.svg
```

`SPWK_REAL_LAYOUTS` names a folder with your own layouts or parameter files for the opt-in test
`real_files`. Such files never enter the repository; `tests/data` holds synthetic ones under our
licence.

### Modules

| Module | Content |
|---|---|
| `source` | The file as it states itself: inches, compass angles, XTrackCAD's indices |
| `convert` | From `source` to `ImportPlan` and `CatalogueImport`; the only place that converts units |
| `plan`, `catalogue`, `geometry` | The results in Spurwerk's terms; at adoption, the types of the domain crates take their place |
| `matching`, `summary`, `finding` | The preview |
| `archive`, `text`, `limits` | Untrusted input: archive, encoding, bounds |
| `scales` | Scale and gauge from the user's own `xtrkcad.xtq`, because a layout only names its scale |

### Result

Run on 2026-12-24 against 354 layouts of the owner and the 46 layouts and 351 parameter files of an
installed XTrackCAD 5.3.1:

| | Layouts of the owner | Installed layouts | Installed parameter files |
|---|---|---|---|
| Files read | 354 of 354 | 46 of 46 | 351 of 351 |
| Track pieces | 99,700 | 8,164 | 5,593 |
| Paths that meet their ends | 117,446 | 9,537 | 10,118 |
| Broken paths | 6 | 0 | 5 |
| Joints | 101,859 | 8,494 | – |
| Joined ends that do not name each other | 0 | 0 | – |
| Joined ends more than 0.1 inch apart | 12 | 116 | – |
| Damaged entries | 0 | 0 | 9 |

The damaged entries hold typing errors, such as `0..000000`. In 13 paths the direction of an
end contradicts the track in the file itself. In the installed layouts, 2,840 of the 3,566 pieces with
an article number match an installed article with the same shape, 76 one with another shape and 650
none. The same layout saved in format version 10 and by 5.3.1 in version 12 gives the same drawing and
summary.

### The format, as observed

Learnt from the project wiki and from the files, not from XTrackCAD's source code. Versions 7, 10 and
12 occur in the files; 8, 9 and 11 are accepted but untested.

- **Basics:** lengths in inches, y up; angles in degrees clockwise from north. The angle of an end is
  the direction in which a train leaves the piece. Older files mix UTF-8 with lines in Windows-1252.
- **End of a record:** an indented `END` up to version 10, `END$SEGS` in version 12, which closes the
  file with `END$TRACKS`. Some parameter files do not indent their records.
- **Texts:** a doubled quote stands for a quote; `\n` occurs in version 10 already.
- **Notes:** up to version 10, the text of a `NOTE` follows on lines of its own up to an indented
  `END`. A `CAR` may have such a text too, before its ends.
- **Visibility:** bit 1 (value 2) shows a track; version 7 writes −1.
- **Ends:** `T` (joined, with the index of the neighbour) or `E` (open); `T4` and `E4` in version 12.
  The low three bits of the elevation mode are 0 none, 1 height set, 2 computed, 3 grade, 4 ignored,
  5 station.
- **`JOINT`:** the cubic parabola offset = l³ / (6 · R · L), to the right of its axis or, negated, to
  the left. A cubic Bézier curve represents it exactly.
- **`CORNU`:** the `W3` segments are the curve; the arcs between `SUBSEGS` and `SUBSEND` only
  approximate it.
- **Paths:** `P` counts all segments from 1, drawing included. 0 separates stretches that do not
  touch, and a sign tells only the direction. A path may stop within the piece: a buffer stop, a catch
  point.
- **Layers:** objects may use layers that the file does not define.

### Before adoption

- **Edits:** the result becomes the edits of the extension interface
  ([`edits.wit`](../docs/spec/extension/1.0.0-draft.1/wit/edits.wit)). Three things have no place
  there yet: free track with more than one path, which R-IO-17 needs for a turnout without a Catalogue
  article; the colour of a drawing, which the importer drops; and a turntable.
- **Third-party data:** a turnout or building in a layout holds geometry copied from a parameter file. A Project
  embeds it where no article matches ([ADR-0061](../docs/adr/0061-a-project-embeds-the-geometry-of-an-imported-layout.md)).
  `match_articles` covers track only, so matching buildings is still to be written.
- **Turntables** (`TURNTABLE`) keep their ends, but not their pit; the finding "no path" marks them.
- **Not imported:** `CARPROTO`, and the control elements (`BLOCK`, `SWITCHMOTOR`, `SIGNAL`, `SENSOR`,
  `CONTROL`). Vehicles in a layout are only counted, because they belong to the Collection.
- **Not tested with real files:** `.xtce`, quoted notes of version 12, and the record `BEZIER`. They
  follow the wiki and are covered by synthetic files only.
- **Untrusted input:** a property test damages the synthetic files; the fuzz targets that R-SEC-2 asks
  for are still to be written. Joining two pieces costs the product of their numbers of ends, so the
  crate needs a limit for the ends of one object.

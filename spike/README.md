# Spikes

Example and trial code that answers a question of the plan. No product crate uses it; each spike's
result goes as text into the register row or ADR it answers.

| Spike | Question | Answers |
|---|---|---|
| [`import-xtrackcad/`](import-xtrackcad/) | Can XTrackCAD layouts and parameter files be imported with every track piece connected? | R-IO-1, R-IO-2, R-IO-17 |
| [`wintrack-import/`](wintrack-import/) | Can WinTrack plans be imported completely? | R-IO-8a, [ADR-0060](../docs/adr/0060-analysis-of-the-wintrack-plan-format-before-1-0.md) |

## import-xtrackcad

A library with an example program, meant as the starting point of the crate `import-xtrackcad`
([04](../docs/plan/04-architecture.md) §3):

- `import_layout` reads a layout (`.xtc`, or the archive `.xtce`) into an `ImportPlan`: layers with
  colour and links, track with ends, paths and turnout positions, joints, heights, turntables with
  their pit, drawings with colours, areas, line widths and line types, labels with their look and
  attachments, and the user's vehicles as candidates for the Collection.
- `import_library` reads a parameter file (`.xtp`) into Catalogue entries: track articles,
  structures with their pier heights, and vehicles.
- `match_articles` finds the article of each track piece by manufacturer, number and scale, and
  compares the shape.
- `ImportSummary` and the findings are the preview of R-IO-17. Whatever could not be read or taken over
  is a finding with its line in the file; damage to one object does not stop the import. What is left
  out on purpose is counted by kind as an `Omission`.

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
| `plan`, `catalogue`, `vehicle`, `style`, `geometry` | The results in Spurwerk's terms; at adoption, the types of the domain crates take their place |
| `matching`, `summary`, `finding`, `omission` | The preview |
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
| Vehicles | 180,229 | 317 | 6,468 |

The damaged entries hold typing errors, such as `0..000000`. In 13 paths the direction of an
end contradicts the track in the file itself. In the installed layouts, 2,840 of the 3,566 pieces with
an article number match an installed article with the same shape, 76 one with another shape and 650
none. The same layout saved in format version 10 and by 5.3.1 in version 12 gives the same drawing and
summary.

### The format, as observed

Learnt from the project wiki, the manual installed with XTrackCAD and the files, not from its source
code. Versions 7, 10 and 12 occur in the files; 8, 9 and 11 are accepted but untested.

Corrected 2026-12-25: this describes the spike. The importer of the application also follows the
source repository of XTrackCAD, which shows that versions 7 and 8 have no heights in the heads of
their records ([02](../docs/plan/02-tool-survey.md) §1.1).

- **Basics:** lengths in inches, y up; angles in degrees clockwise from north. The angle of an end is
  the direction in which a train leaves the piece. Older files mix UTF-8 with lines in Windows-1252.
- **End of a record:** an indented `END` up to version 10, `END$SEGS` in version 12, which closes the
  file with `END$TRACKS`. Some parameter files do not indent their records.
- **Texts:** a doubled quote stands for a quote; `\n` occurs in version 10 already.
- **Notes:** up to version 10, the text of a `NOTE` follows on lines of its own up to an indented
  `END`. A `CAR` may have such a text too, before its ends.
- **Visibility:** a sum of 2 visible, 4 no sleepers, 8 on a bridge and 16 on roadbed; version 7
  writes −1 for a visible track.
- **Colours:** red · 65,536 + green · 256 + blue. Some parameter files set a higher byte, which has no
  meaning.
- **Line widths:** inches; 0 is the thinnest line, and a negative value a heavy line that does not grow
  with the zoom.
- **Texts in drawings:** the font size is in points, of which 144 are an inch on the layout. A text is
  turned clockwise, as turned texts beside turned track in the installed layouts show.
- **Areas:** `F` is a filled polygon, `G` a filled circle, `Y` a polygon without filling, of type 2 an
  open line. The third field of a corner is 0 sharp, 1 smooth or 2 rounded. As the manual describes
  them, both are Bézier curves: a smooth corner runs from the middle of one side to the middle of the
  other with both control points at the corner; a rounded one starts and ends half the shorter side
  away from the corner, with its control points half-way to it. The ends of an open line stay sharp.
- **Line types:** the third field of `DRAW` and the lowest three bits of the same field of `STRUCTURE`,
  for all lines of the object: 0 solid, 1 dashed, 2 dotted, 3 dash-dot, 4 dash-dot-dot. The wiki ends
  there; 5 and 6 occur in the installed layouts and are read as centre and phantom line, after the
  order of the names in the program's texts. No source states the lengths of the dashes. On track,
  the field holds the line width and whether the label is shown.
- **Benchwork:** the last field of `B` holds the profile from bit 24 (0 rectangular; 1 and 2 read as L-
  and T-girder, unverified), the nominal width from bit 17 and height from bit 9 in inches, and the
  position in the lowest bits (0 on edge, 1 flat).
- **`TURNTABLE`:** centre and radius of the pit in inches, then the end the bridge points to, from 0.
- **`CAR`:** the title holds manufacturer, prototype, description, article number, railway, reporting
  mark and number between tabs. After the measures come colour, purchase price, value, condition and
  the dates of purchase and service as `YYYYMMDD`; the currency is not named. Five fields at the end
  place a vehicle on the track.
- **`NOTE` in version 12:** type 0 is a text, 1 a web address and 2 a file path, each with a title.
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
- **Layers:** objects may use layers that the file does not define. `LAYERS LINK` counts the linked
  layers from 1, while every other record counts them from 0.
- **Layer settings:** since version 5.3 of the program, the name of a layer is followed by whether it
  inherits the settings of the layout, a number for the scale, the smallest radius, the largest grade
  in percent, and length, width and spacing of the sleepers. The wiki gives only the names; inches are
  assumed for the lengths. All 22 layers with these fields inherit, so their values have no effect and
  a layer with settings of its own is covered by a synthetic file only.

### Left out on purpose

Decided by @greluc on 2026-12-24. The example names each of these in its preview.

| Data | Reason |
|---|---|
| Computed heights, grades and ignored heights | Spurwerk computes them itself |
| Scale of the overview map, active layer, layers hidden on that map, and a layer's settings file, colour flags and missing button | They concern the program, not the layout |
| The scale of a layer that does not inherit it | The file holds a number, and no document says which scale it means |
| Colour and line width of track, position and display of an article's label | The design tokens decide how track looks (R-UI-14) |
| Position of a vehicle on the track | Later, with the operation of the layout |
| Colour and coupler mounting of a vehicle | They describe XTrackCAD's symbol |
| Input of the turnout designer (`U`) | The calculated geometry is imported |
| `CARPROTO` | Later; the entries hold a drawing of the prototype |
| Control elements (`BLOCK`, `SWITCHMOTOR`, `SIGNAL`, `SENSOR`, `CONTROL`) | Later; none of the files read has one |

`CARPROTO` and the control elements are findings with their line.

### Before adoption

- **Edits:** the result becomes the edits of the extension interface
  ([`edits.wit`](../docs/spec/extension/1.0.0-draft.1/wit/edits.wit)). These have no place there
  yet: free track with more than one path, which R-IO-17 needs for a turnout without a Catalogue
  article; colour, area, line width and line type of a drawing; the timber of benchwork; size,
  direction and frame of a label, and its link or document; colour, links, module flag, limits and
  sleeper measures of a layer; roadbed, bridge and missing sleepers of a track piece; and a
  turntable.
- **Third-party data:** a turnout or building in a layout holds geometry copied from a parameter file. A Project
  embeds it where no article matches ([ADR-0061](../docs/adr/0061-a-project-embeds-the-geometry-of-an-imported-layout.md)).
  `match_articles` covers track only, so matching buildings is still to be written.
- **Vehicles** belong to the Collection, so the import offers them and the user chooses. Their
  purchase data never enters a Project. The same vehicle may stand in many layouts, and nothing
  recognises such duplicates yet.
- **Documents of notes:** only the file name is kept, never the path, and the finding asks the user to
  attach the file.
- **Not tested with real files:** `.xtce`, quoted notes of version 12 with their links and
  documents, the record `BEZIER`, girder profiles, and layers with settings of their own. They
  follow the wiki and are covered by synthetic files only.
- **Untrusted input:** a property test damages the synthetic files; the fuzz targets that R-SEC-2 asks
  for are still to be written. Joining two pieces costs the product of their numbers of ends, so the
  crate needs a limit for the ends of one object.

## wintrack-import

A library and a command-line program that import WinTrack plans (`.tra`) of format version 7.1:

- `Plan::parse` reads a file without losing a byte; what is not understood stays as undecoded bytes.
- `ArticleShapes::learn` derives the endpoints of library articles from the joints in the plans.
- `Layout::from_plan` yields layers, track pieces with endpoints, heights and joints, drawings and
  placed library objects, and lists every open issue for a preview (R-IO-17).
- `render_svg` draws the result as a check.

From `spike/wintrack-import`:

```powershell
cargo test --locked
```

```powershell
cargo run --locked -- "<file or folder>" --svg out
```

`SPWK_REAL_LAYOUTS` names a folder of your own plans for the opt-in test, which checks that each plan
is written again byte for byte. Plans never enter the repository.

### The format, as observed

Learnt from plan files only (ADR-0060 rule 1). Numbers are little-endian; a text is Windows-1252
after its length in one byte, or after `ff` in two.

| Part | Content |
|---|---|
| Preview | Frame size 200, width, height (a byte each); 200 × 200 pixels, one bit each |
| Objects | `03`, number of objects (`u16`), then the objects as an MFC archive of the class `CGleis` |
| View state | `a0`, number of layers 99, five undecoded bytes |
| Layers | Visible (`u8`), length (`u8`), four undecoded bytes, name |
| Settings | 2,320 bytes, undecoded except for the format version at offset 10 |
| Definitions | The articles that exist only in the plan, ended by the number 0 (`u16`) |
| Trailer | The number 12,349,876 and the offset of the definitions (`u32` each) |

An object holds, in this order:

| Field | Type | Meaning |
|---|---|---|
| Article | `u16` | Number in the program's library, or of a definition in the plan |
| Position, direction | 3 × `f32` | Millimetres, x right and y up; radians, counter-clockwise, into the piece |
| Anchor | `u8` | The endpoint at the position |
| Layer | `u8` | Zero-based |
| Flags | `u8` | Bit 0: hidden track; bits 1, 2, 4 and 5 undecoded |
| Undecoded | `u8` | Always `50` |
| Height | `i16` | Millimetres, at endpoint 0 |
| Far height or grade | `i16` | Two endpoints: height of endpoint 1; more: grade from endpoint 0 in ‰ |
| Undecoded | 14 bytes | |
| Connections | `u16` each | Per endpoint the one-based number of the connected object, 0 if open; the list ends at the tag of the next object |

A definition holds its number, three names (the second is the article number), two undecoded bytes,
three `f32` (the second is the track length), a description, the drawing and the number of endpoints.
Four kinds of drawing are known: cut flex track, straight lines around their centre, freehand lines
and labels.

### Limits

- Only format version 7.1 was available; anything unknown is rejected with the offset.
- Buildings, trees and other library objects have a position but no name or shape in the file.
- Free turntable stalls have no position.
- The SVG image is a check, not a drawing of the articles: curves are approximations, a turntable or
  traverser shows every known way across it, not the position of its bridge, and a piece with four
  endpoints is drawn as a double slip. A plan does not say which ways a piece has, so article 85395,
  sold as a single slip (nine pieces in plans 003, 010 and 015), shows one curve too many.
- There is no fuzz target; the tests cover every truncated file and changes of every single byte.

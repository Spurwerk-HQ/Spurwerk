# Spikes

Example and trial code that answers a question of the plan. No product crate uses it; each spike's
result goes as text into the register row or ADR it answers.

| Spike | Question | Answers |
|---|---|---|
| [`wintrack-import/`](wintrack-import/) | Can WinTrack plans be imported completely? | R-IO-8a, [ADR-0060](../docs/adr/0060-analysis-of-the-wintrack-plan-format-before-1-0.md) |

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

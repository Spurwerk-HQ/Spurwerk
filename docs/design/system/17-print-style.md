# Print style

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-30.

How printed plans, lists, templates and every exported PDF and image look. They use a print style
of their own, not the screen theme (ADR-0010 rule 11). Sources: R-UI-7, R-IO-5, R-IO-12, R-IO-13,
R-BLD-5, R-BLD-12, ADR-0013, the [synthesis](../research/05-synthesis.md) §2.3 item 7, and part 01
§3.3 of the research.

For browser publications offer both A4 orientations via keyboard. Use portrait by
default with 20 mm margins. For landscape keep 20 mm on each side and 15 mm at the
top and bottom. Preserve the format and scale of existing drawings, templates and
labels (ADR-0073).

## 1. Decision

Apply ADR-0072 to fixed documents. Offer Dark, Light, Dark high contrast and Light high
contrast independently of the application theme. Default to Dark on screen and Light on
paper. Use Flieder's document palette, Noto Sans and a single column for prose. Start new
prose documents at A4 portrait with 20 mm margins. Keep the orientation, physical scale, dimension
marks and reference length of existing drawings. Never shrink a full-size template to fit.

Keep line styles and labels when colour is unavailable. The technical plate on white below
also defines the separate monochrome proof. Layer and polarity colours are optional.

## 2. Tokens

The following technical inks are independent of personal theme packs.

| Token | Value | Used for | Contrast on `print.paper` |
|---|---|---|---|
| `print.paper` | `#FFFFFF` | The page | – |
| `print.ink` | `#000000` | Text, track, outlines, symbols | 21.0 |
| `print.ink-secondary` | `#555555` | Supporting text, dimension lines, benchwork | 7.4 |
| `print.grid` | `#C8C8C8` | Grid and cutting aids, without a minimum | 1.6 |
| `print.polarity-a` | `#B4560F` | Polarity A, a colour addition | 4.9 |
| `print.polarity-b` | `#0B7A84` | Polarity B, a colour addition, dashed | 5.0 |
| `print.error` | `#B00020` | Error symbols of findings | 7.3 |
| `print.warning` | `#8A5A00` | Warning symbols of findings | 5.9 |

Measured on 2026-12-09 like [03](03-colour-and-themes.md) §11. Text is always `print.ink` or
`print.ink-secondary`, so every text pair meets 4.5:1; the colours of the additions are used for
lines and symbols only and meet 3:1.

## 3. Lines and type

- Print lengths are in millimetres and type sizes in points, not in dip.
- No line is thinner than 0.25 mm, so that it survives every printer; track lines are 0.5 mm, and
  the line widths of states keep their order from the screen ([03](03-colour-and-themes.md) §8).
- Patterns are the screen's `pattern.dash` and `pattern.dot`; on paper, dash and gap keep their
  proportion to the line width.
- Set Noto Sans body text at 12 pt with 18 pt leading. Use Noto Sans Mono for numbers.
  Use SemiBold for table headings, section headings (16 pt) and titles (20 pt). Allow at
  least 8 pt for fitted technical labels. Preserve geometry at 1:1.

Use Flieder's document headings and table palette for the chosen edition.
Give each cell 8 pt of horizontal and 6 pt of vertical padding. Use a 0.75 pt
rule between rows (about 0.265 mm). Keep a section heading, column headings
and first row together. Repeat the column headings on subsequent pages.

A calibrated drawing reserves 14 mm above the drawing field for one line
of 20 pt SemiBold on 30 pt and a 3 mm gap. The line and gap occupy 13.5833 mm.
Keep the drawing origin and the remaining tolerance. A legend included in
the drawing budget follows immediately. Use ordinary title spacing for lists.

## 4. Without colour

With the colour switched off, or on a printer without colour:

- polarity A prints as a solid line in `print.ink` and polarity B as a dashed one, with "A" and "B"
  in the legend;
- layer colours print as `print.ink`, and layers are told apart by their names in the legend;
- every state, finding and overlay keeps its pattern, symbol or label, so nothing is lost.

The print preview shows the output as it will print (R-UI-7).

## 5. Page furniture

- A title block on every page: Project name, document kind, scale or "1:1", page number of the
  total, date, paper size.
- Scaled plans carry a scale bar; 1:1 templates carry the test ruler, alignment marks and glue
  overlaps of R-BLD-5.
- A legend on every page that uses a pattern, symbol or colour addition.
- No user names, host names or absolute local paths on the page or in the metadata (privacy gate);
  the PDF names Spurwerk and its version as the producer in its metadata only.

## 6. Accessible documents

Every PDF is tagged with its structure, reading order, language and the alternative texts of its
figures from the `en-GB` and `de-DE` catalogues, and passes the PDF/A-4, PDF/UA-2 and WTPDF checks
of ADR-0013. A photo or other image of the user's carries the alternative text the user stored with
it, suggested from the model where the model knows what it shows, or is marked decorative and
written as an artifact (ADR-0013 rule 10). Before writing, the export dialog lists what the export
check finds, a missing title or language and a figure without an alternative text, each with its
fix; a PDF is written only when none is open, an SVG or PNG also with open findings (rule 9). An
SVG carries the title, the language and the alternative texts, a PNG the title and the alternative
text (rule 12). Colour never carries a meaning alone (R-UI-5).

## 7. Tests

- The contrast check runs over the print tokens.
- Every document kind is rendered without colour and checked that its states stay apart.
- The validators of ADR-0013 run on every document kind.

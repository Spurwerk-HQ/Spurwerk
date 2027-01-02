# Print style

> **Doc type:** Living spec — version 1e. Last reviewed: 2027-01-02.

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

The export dialog offers **Document colours** after orientation. PDF, SVG and PNG
use the same edition as the preview. File export starts in Dark. Choose Light for
printing. For a monochrome proof choose Light with high contrast, switch off
layer colours and omit the images attached to notes in a PDF. A technical drawing
occupies a white plate within the page in all four editions,
so polarity, dimensions and calibrated ink retain their meaning. The desktop currently
exports files. It does not send print jobs to a printer.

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
- Patterns are those of the drawing objects ([14](14-plan-canvas.md) §2); on paper as on the screen,
  dash and gap keep their proportion to the line width.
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
- layer colours print as `print.ink`. Where a plan shows several layers, each has a number in a thin
  frame, colour or not: at every connected run of its track and at every line, rectangle, ellipse and
  path drawn on it, and in the legend beside its name. A drawing object in a colour of its own has no
  number, since its colour says nothing about its layer;
- every state, finding and overlay keeps its pattern, symbol or label, so nothing is lost.

The print preview shows the output as it will print (R-UI-7). It stands in the dialog that asks what
is exported and how ([12](12-components-containers.md) §3) and shows one whole page on `print.paper`
with a border in `border.control`, in every screen theme. A choice below it leads to the other pages.
Its role is `GraphicsDocument`, its name "Preview of page 1 of 3" and its description the
alternative texts of the figures on the page. A scale that needs more
than one page says so, "1:5 on 7 pages", and is offered only for a format that holds several; at first
the largest of one page is chosen. Where even the smallest scale needs too much paper, an error says so
in place of the page. A format of pixels has a
choice of its size, "3,508 × 2,480 pixels", with 300 pixels per inch first. A format without pages, such as
CSV, has a hint there. Below it, a format for the track plan that keeps less than the Project holds lists
what this Project loses in it, each kind on a line of its own with its number, before the file is chosen
(R-IO-3); what the Project does not have is not named. Under the choice of the format, and of the data
inside a PDF, a file for spreadsheets with texts that such a program could execute as formulas names the
first three of them, the number of the others and the advice to import their columns as text. It is a
warning only: the file holds these texts unchanged. An image of the user's shows its frame until it is
decoded.

The first fields of the dialog mend what the export check finds: the title that the Project lacks, and
for each image without a description a field "Description: Image to note 3: Depot" with a check box
that marks it as decoration. The language of the file is always chosen, at first that of the window. An
action that a finding prevents leaves the dialog open and puts the focus on the first of these fields,
which says what is missing. What is entered goes into the Project by commands that can be undone, so
that no later export asks again.

A translated title that would wrap above a calibrated plan requires a separate
“Short sheet title”. Offer the Flieder editor and a localised correction before
the choices. Measure its text in the document font for the chosen paper.
Show a preview as soon as the line fits. Enter submits through the default
action, Escape first restores the last committed text. Leave the file chooser
closed while the title does not fit. Use the short title only for the sheet in
this export. Keep the full name in the file metadata. Do not edit the Project
or reuse the sheet title for a parts list.

## 5. Page furniture

- A title block on every page: Project name, document kind, scale or "1:1", page number of the
  total, date, paper size.
- Scaled plans carry a scale bar; 1:1 templates carry the test ruler, alignment marks and glue
  overlaps of R-BLD-5.
- A track plan larger than its paper is split into parts, one on each page, after an overview of the
  whole plan with the edges and numbers of the parts. Each part is captioned "Part 2 of 6, row 1, column
  2", has a thin frame and overlaps the next by 10 mm. In the middle of an overlap stand two crosses
  that lie on those of the next part when the sheets are glued, the first with the number of that part.
  Parts that would show nothing are left out. Dimensions stand on the overview only. Each part holds
  only the track and the lines that reach it. A plan has at most 100 parts and, on all of its pages
  together, 2,000,000 points of lines and edges and letters; one that needs more parts in every scale,
  or has more points in the chosen one, is not drawn, and the dialog says so in place of
  the preview.
- An article of another tool has a letter behind its number, "G2 (A)", and the legend names the tool and
  the collection behind each letter in a row of its own.
- An article that is missing on the computer prints as a crossed square of 3 mm with its number and
  dashed lines to its joints, and the legend explains it.
- Hidden track prints dashed, and a bridge as a thin line 1 mm to either side of the track; the legend
  explains both.
- A legend on every page that uses a pattern, symbol or colour addition.
- Keep the 15 mm free edge on every side of existing technical plans.
- On a track plan a joint is a thin mark across the track, and an insulated one adds a thick mark
  beside it over each rail that is interrupted. The grid is the Project's, in steps of 2, 5, 10 and
  so on where its lines would stand closer than 5 mm.
- Drawing objects of the plan have fine lines in the colour of their layer, dimension lines in
  `print.ink-secondary`; their words are `print.ink` or `print.ink-secondary`, in their size to
  scale but never below 8 pt. One with a look of its own ([14](14-plan-canvas.md) §2) keeps it: its
  colour, for words too and darkened to 4.5:1 on `print.paper`, its width to scale but at least 0.25 mm,
  its pattern, and its area as a tint of three tenths below the track. A heavy line is 0.5 mm wide. A marker is a small diamond with a
  dot in `print.ink`, which the legend explains. A note is a small cross with a number, and the texts of the notes follow
  the legend as a numbered list. The images of the notes follow it, unless the user leaves them out, each
  below a line such as "Image to note 3: Depot", never enlarged below 4 pixels per millimetre and at
  most 40 % of a page high. A file that holds one page leaves the notes out, because their list may need
  more pages.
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

A list can carry its data as a CSV or JSON file inside the PDF, which is then PDF/A-4f (rule 3). The
dialog offers this only where a format for the data exists, with "None" at first.

## 7. Tests

- The contrast check runs over the print tokens.
- Every document kind is rendered without colour and checked that its states stay apart.
- The validators of ADR-0013 run on every document kind.

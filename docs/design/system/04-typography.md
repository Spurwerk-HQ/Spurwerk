# Typography

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-29.

Typefaces, text styles and how text scales. Sources: the [synthesis](../research/05-synthesis.md)
§2.5 and part 03 §6 of the research.

## 1. Typefaces

| Face | Used for | Release, as checked on 2026-12-09 |
|---|---|---|
| Noto Sans | All UI text | `NotoSans-v2.015`, 2024-11-20, in `notofonts/latin-greek-cyrillic` |
| Noto Sans Mono | Numbers that change in place or stand in columns, IDs, addresses, CV values, codes | `NotoSansMono-v2.014`, 2023-09-30, in the same repository |

- Decided by @greluc on 2026-12-09 (O-82). Both are under the SIL Open Font Licence 1.1 without a
  Reserved Font Name, so they may be bundled with the program, subset and embedded in PDFs
  (part 03 §6.2 of the research); they are bundled under rule 2 of ADR-0022, with their rows in
  the register of cleared sources (06 §7).
- The app bundles its faces instead of using the platform's, so that the layout and the
  smallest-window test ([05](05-layout-and-density.md) §7) hold on every platform.
- Noto has separate families for Arabic, Hebrew, the CJK scripts and others; a language pack for
  one of those scripts brings the matching Noto family, which then shares the design (O-28,
  04 §7.6).

## 2. Weights and styles

- Two weights: Regular (400) and SemiBold (600). Emphasis is SemiBold, never colour alone.
- No italic and no light weights in the UI.
- The app bundles four files: Noto Sans Regular and SemiBold, Noto Sans Mono Regular and SemiBold.
  They may be subset to the scripts that the bundled language packs need. They are the hinted
  TrueType files of the two releases, unchanged, in `crates/theme/fonts/` with their `OFL.txt`.

## 3. Type scale

| Token | Face | Weight | Size (dip) | Line height (dip) | Used for |
|---|---|---|---|---|---|
| `type.caption` | Noto Sans | 400 | 12 | 16 | Supporting text, status bar, hints |
| `type.caption-strong` | Noto Sans | 600 | 12 | 16 | Column headers, small group labels |
| `type.body` | Noto Sans | 400 | 14 | 20 | Lists, inspector values and messages |
| `type.body-strong` | Noto Sans | 600 | 14 | 20 | Group headings in panels, emphasis |
| `type.subtitle` | Noto Sans | 600 | 16 | 24 | Section headings in dialogs and pages |
| `type.title` | Noto Sans | 600 | 20 | 28 | Window, dialog and page titles |
| `type.number` | Noto Sans Mono | 400 | 14 | 20 | Numbers beside `type.body` text |
| `type.number-caption` | Noto Sans Mono | 400 | 12 | 16 | Numbers beside `type.caption` text |
| `type.safety` | Noto Sans | 600 | 20 | 28 | Labels of the emergency-stop and track-power controls |
| `type.speed` | Noto Sans Mono | 600 | 32 | 40 | The speed readout of a throttle |

- Use the [density-specific label size](05-layout-and-density.md#2-density-and-targets)
  for ordinary actions, searches and selectors. Apply text scaling once. Preserve the
  separate safety and status roles.
- Nothing is larger than `type.title` except `type.speed`. `type.safety` has the size of
  `type.title` but is a token of its own, so that the safety labels never shrink with the titles
  of a theme ([16](16-safety-controls.md) §9).
- Every line height is a multiple of the base unit of 4 dip, so that a regular control of 36 dip holds one
  line of `type.body` with 8 dip above and below ([05](05-layout-and-density.md) §2).
- Apply the normal-text thresholds even to headings. Every text pair is
  held to 4.5:1 ([02](02-design-tokens.md) §4).

## 4. Numbers

- Every number that changes in place or stands in a column is set in Noto Sans Mono: addresses,
  CVs, speed steps, coordinates, grades, lengths in tables, times. Whether Noto Sans has tabular
  figures is **unverified** (part 03 §6.2), and a monospaced face needs no OpenType feature.
- Numbers in a column align at the end of the column, or at the decimal separator where they have
  one.
- A number in running text, such as "3 turnouts", stays in Noto Sans.
- Noto Sans Mono's zero differs from the capital O and its 1 from l and I, as part 03 §6.1 asks;
  the tests of `ui-kit` compare them as drawn, in both weights.

## 5. Text floor

No text is smaller than 12 dip at a UI scale of 100 %. Part 03 §6.1 of the research proposes a
floor set as an x-height angle at a stated viewing distance; the viewing distance is still open
(synthesis §3), and 12 dip is the floor until it is set.

## 6. Scaling

- **UI scale** (R-UI-4): the user's own scale from 80 to 200 % scales every length and every text
  style.
- **Platform text scaling** (R-UI-26, O-78): text follows the platform's text-scaling setting
  between the text floor (§5) and the platform's maximum, which part 02 §6.1 of the research
  records as 225 % on Windows and 300 % on GNOME. It multiplies with the UI scale. A factor below
  100 %, which GNOME offers down to 50 %, makes text smaller, but no text gets smaller than the
  floor (ADR-0012 rule 5).
- **Text alone:** the platform's factor scales text, not the other lengths. Under X11 and
  XWayland, GNOME also hands every app the factor it starts with as its display scale
  (`Xft.dpi`), which would scale the whole UI and, below 100 %, put text under the floor; the app
  divides that factor out of the display scale and applies the current factor to text alone, as
  under Wayland and on Windows (O-83).
- Controls grow with their text: a control's height is its line height plus its padding, never a
  fixed number. A label that does not fit wraps; where it cannot wrap it is cut with an ellipsis
  and shows its full text in a tooltip and in its accessible name.
- The heights of controls and dense rows grow by as much as a line of body text, and the widths of
  dialogs by the platform's factor as far as the window has room. Symbols and distances keep their
  size; the UI scale changes them.
- The text cursor has the colour of `text.primary` and is at least as wide as the platform reports.

## 7. Setting text

- Text starts at the leading edge (the left in left-to-right scripts, the right in right-to-left
  scripts) and is never justified.
- Help texts and messages wrap at about 80 characters.
- No text in capitals only, no letter spacing on body text, no text on images.

## 8. Checks for the M0 spike and M1

- Whether egui renders Noto Sans with correct hinting at 12 and 14 dip on each platform.
- Whether egui applies OpenType features (part 03 §6.1). Answered 2026-12-09 for egui 0.38.0:
  only a font's default features apply and none can be selected; variation axes such as the
  weight can be set per font or per text section (O-28).
- The zero and the 1, l and I of Noto Sans Mono (§4). Answered 2026-12-23 with egui 0.38.1: they
  differ in Regular and SemiBold.
- Which platform settings for text eframe passes on (O-34, O-37). Answered 2026-12-09 for eframe
  0.38.0: none; neither text scaling nor the text cursor width reaches egui, so the app reads them
  itself (O-34, O-83). Corrected 2026-12-20: under GNOME on X11 and XWayland the factor at start
  reaches egui as the scale of the whole UI, which the app divides out (§6, O-83).

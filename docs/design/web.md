# The website, specifications and user guide

> **Doc type:** Living spec — current. Last reviewed: 2026-12-29.

The pages of [spurwerk.org](../site/README.md) and the [offline guide](../user/README.md)
share one reading layout. The [Flieder 0.2.0 handbook](https://github.com/greluc/flieder/blob/v0.2.0/brand/handbook.md)
and [web styles](https://github.com/greluc/flieder/tree/v0.2.0/web) supply the colours, type,
native controls, focus and motion. The [licence register](../plan/06-licence-analysis.md)
records the revision. The build supplies the default theme tokens and the same local Noto Sans and
Noto Sans Mono files as the app (ADR-0019). Keep the licences for
Flieder, Noto and Tabler Icons with the guide and link all three in the chapter footer.

## Reading and navigation

- Start with a skip link, a named navigation area and one main heading. Set the language and
  direction of the document. Put the approved [logo](system/18-brand.md) on its own tile
  with the required clear space. Keep the wide violet field for the masthead. Lead with
  Spurwerk and credit greluc inline in the footer.
- Start at the reading edge. Use 16 units at narrow widths and 32 where space permits. Body
  text uses 1 rem with 1.55 line spacing. Keep long passages near 66 characters per line.
  Use SemiBold for headings and Mono for code. Underline links. Mark the current page with
  both a visible indicator and `aria-current`.
- At 320 CSS pixels the guide has one column and a Chapters button. Add a contents column
  from 840 units. Keep chapters available without scripts. Preserve the chapter and section
  when switching the guide language. Allow wide tables to scroll locally and keep their headers.
- Use the native controls in Flieder. Give pointer targets at least 36 units and gaps of 8.
  Use 48 and 12 on touch, mixed and unknown input. The public pages offer no compact
  setting. Use the shared 6-unit corners and 120 ms transition, with no motion when reduced
  motion is requested.

## Appearance

System follows the browser's light or dark and contrast preferences. Without a signal it uses
Dark. Each page opens in System. The Appearance menu also offers Dark, Light, Dark high
contrast and Light high contrast. These choices affect only the open page. The browser keeps
control of forced colours. No preference, search text or identifier goes to storage or a URL.
Without scripts the same pages follow System and remain readable.

The browser's print preview uses Dark for screen reading in System and keeps an explicit
palette. Select Light paper to print on white. Use A4 portrait with 20 mm margins, 12 pt
body text on 18 pt lines, repeating table headings and no navigation or controls. Keep the
version of the guide. A browser printout is separate from the published formats governed
by [ADR-0019](../adr/0019-user-guide-with-mdbook.md) rule 6.

## Review

Build both languages and the specifications. Check local links, redirects, licences and fonts.
Exercise the skip link, language switch, Chapters, search, Appearance and reading order by
keyboard. Check all four modes and System, including forced colours and reduced motion.
Inspect the result at 320, 600, 840, 1200 and 1600 CSS pixels, with 200% text and 400% zoom.
Review print preview in colour and greyscale. Complete the CI and manual screen reader
checks of ADR-0019 before making a conformance claim (R-UI-24, R-DOC-9).

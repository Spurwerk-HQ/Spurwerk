# The website, specifications and user guide

> **Doc type:** Living spec — current. Last reviewed: 2026-12-31.

The pages of [spurwerk.org](../site/README.md) and the [offline guide](../user/README.md)
share one reading layout. The [Flieder 0.11.2 handbook](https://github.com/greluc/flieder/blob/v0.11.2/brand/handbook.md)
and [web styles](https://github.com/greluc/flieder/tree/v0.11.2/web) supply the colours, type,
native controls, focus and motion. The [licence register](../plan/06-licence-analysis.md)
records the revision. The build supplies the default theme tokens and the same local Noto Sans and
Noto Sans Mono files as the app (ADR-0019). Keep the licences for
Flieder, Noto and Tabler Icons with the guide and link all three in the chapter footer.

Use `--flieder-document-paper` for tables and odd data rows, paired with
`--flieder-document-stripe` from the same release. Check both the website
and the offline guide with HTML and CSS validation enabled.

## Reading and navigation

- Start with a skip link, a named navigation area and one main heading. Set the language and
  direction of the document. Put the approved [logo](system/18-brand.md) on its own tile
  with the required clear space. Keep the wide violet field for the masthead. Lead with
  Spurwerk and credit greluc inline in the footer.
- Start at the reading edge. Use 16 units below 37.5 rem and 32 from that width. Body
  text uses 1 rem with 1.55 line spacing. Keep long passages near 66 characters per line.
  Use SemiBold for headings and Mono for code. Underline links. Mark the current page with
  both a visible indicator and `aria-current`.
- At 320 CSS pixels the guide has one column and a Chapters button. Add a contents column
  from 840 units. Keep chapters available without scripts. Give each chapter a direct link to
  the same chapter in the other language. With scripting, keep the current section in the link,
  including when opening it in another tab. Help redirects use the guide language and device
  viewport. Allow wide tables to scroll locally and keep their headers.
- Use the native controls in Flieder. Keep the shared 6-unit corners and 120 ms transition,
  with no motion when reduced motion is requested.

## Appearance

Use one native Appearance disclosure after the navigation links. The guide, site and
specifications share the localised form. Group the screen and print colours in separate
fieldsets. Tab moves between groups and the arrow keys change the choice. Keep colours,
control size and print layout available offline with scripts disabled. Escape closes an open
disclosure and returns focus to its summary when scripting is available.

Start each page in System. Follow the browser's light or dark and contrast preferences with
Dark as the fallback. Offer Dark, Light, Dark high contrast and Light high contrast. Apply the
system palette only in System on screen. Always allow browser-enforced colours and assistive
overrides. Keep choices on the open page. No preference, search text or identifier goes to
storage or a URL.

Use Comfortable (36/8) without confirmed touch, including script-free pages.
Use Touch (48/12) on touch-only devices and by default on hybrid devices.
Honour explicit Compact or Comfortable on hybrid devices. Compact uses 32 for
standard actions, switches and search, 28 for other controls and 6 between them.
Minimum label sizes are 13, 14 and 16 for Compact, Comfortable and Touch.
Use the local Flieder input adapter and preserve the reader's preference.

## Printing

Use the [Flieder 0.11.2 print rules](https://github.com/greluc/flieder/blob/v0.11.2/web/print.html)
for both A4 orientations and the separate screen and print palettes.
Start every browser printout on white paper with Light selected. The Print colours group
offers Light, Dark, Dark high contrast and Light high contrast independently of the screen
palette and system contrast preference. Preserve browser-enforced colours. Use native radio
groups with wrapping labels for all choices. Start with A4 portrait and
20 mm margins. Offer A4 landscape for wide tables, with 20 mm on the sides and 15 mm at the top
and bottom. Check the orientation in the print dialogue if the browser ignores named pages.
Use 12 pt body text on 18 pt lines and repeat table headings. Hide navigation and controls
and keep the guide version. Browser printouts are separate from the published formats governed
by [ADR-0019](../adr/0019-user-guide-with-mdbook.md) rule 6.

## Review

Build both languages and the specifications. Check local links, redirects, licences and fonts.
Exercise the skip link, language switch, Chapters, search, Appearance and reading order by
keyboard. Check all four modes and System, including forced colours and reduced motion.
Inspect the result at 320, 600, 840, 1200 and 1600 CSS pixels, with 200% text and 400% zoom.
Check every full label at 320 CSS pixels and 200% text. Review both A4 layouts in colour and greyscale, including without scripts. Complete the CI and manual screen reader
checks of ADR-0019 before making a conformance claim (R-UI-24, R-DOC-9).

# Brand

> **Doc type:** Living spec — version 1c. Last reviewed: 2026-12-30.

The logo, the app icon and the other brand assets of Spurwerk: what they are, how they are built
and how they are used. The files are in [`branding/`](../../../branding/README.md) under CC BY-SA
4.0 (ADR-0022 rule 1). Sources: O-77, ADR-0012 rule 4, the palette of
[03](03-colour-and-themes.md) and the typeface of [04](04-typography.md).

## 1. Decisions

Lead with Spurwerk. Identify the sender in the introduction or footer with “by greluc”.
When greluc stands alone, leave at least one em clear on every side. Keep the spelling,
lower case and product artwork. Use Flieder for the design system and Flieder UI for its
libraries. Use `#3C1F66` for brand fields. In all four standard modes, use
`#B2EC5E` for the primary action with `#3C1F66` text (ADR-0080).
The [handbook](https://github.com/greluc/flieder/blob/v0.8.0/brand/handbook.md) and
[ADR-0072](../../adr/0072-flieder-brand-and-media.md) govern each medium. Logo swatches
below belong to the approved files and stay independent of the interface tokens.

Claude drafted the assets as SVG and @greluc chose them on 2026-12-09, in three rounds (O-77):

| Question | Decision | Where |
|---|---|---|
| Symbol | The cross-section of a rail, stylised with a strong web so that it stays a rail at 16 px | §2 |
| Wordmark | "Spurwerk" with a capital S in Noto Sans SemiBold, converted to outlines | §3 |
| Colours of the logo | The symbol in violet, the wordmark in the text colour | §4 |
| Symbol in the logo | 30 % taller than in the first draft, its foot on the baseline | §4 |
| App icon | The violet symbol on a near-black tile, without an edge | §6 |
| Social preview | The logo on near-black, with the line "Plan, simulate, build, manage and operate model railways" | §7 |
| README | The logo as the heading, light or dark after the reader's theme | §8 |

Not chosen: a turnout drawn as on the control panel, a track bent into an S, and a curve on the
dot grid of the plan canvas; a near-natural rail profile, whose thin web blurs at 16 px; the
wordmark in lower case or in Bold.

## 2. Symbol

The symbol is the cross-section of a flat-bottomed rail: head, web and foot. It is drawn on a
48-unit square and cropped to its own 34 × 36 units:

- **Head:** 16 units wide and 10 deep, upper corners rounded with radius 3, lower corners with
  radius 2, its underside sloping into the web;
- **web:** 6 units wide, from 12 to 27 units below the top;
- **foot:** 34 units wide, 4 units deep at its edges, sloping up to the web.

The master path, in the units of the cropped symbol:

```text
M12 0H22Q25 0 25 3V8Q25 10 23 10L20 12V27L32 32Q34 32.5 34 34V36H0V34Q0 32.5 2 32L14 27V12
L11 10Q9 10 9 8V3Q9 0 12 0Z
```

## 3. Wordmark

- "Spurwerk" with a capital S, in Noto Sans SemiBold (600), the weight of the UI titles
  ([04](04-typography.md) §2), at the font's own spacing.
- The letters are converted to outlines, so that no file needs the font. Laid over text set in
  the font, the outlines match it exactly.
- Noto Sans is under the SIL Open Font Licence 1.1. Its FAQ allows logos made from an OFL font
  without a further licence and leaves the licence of the artwork to its author (OFL-FAQ version
  1.1-update8, November 2026, items 1.1 and 1.1.1, checked 2026-12-09).
- The wordmark is never set again in another font, stretched, slanted or letter-spaced.

## 4. Logo

The logo is the symbol to the left of the wordmark:

- the symbol is 1.0075 times as tall as the type size of the wordmark, and its foot stands on the
  wordmark's baseline;
- the free space between the profile and the S is 0.254 of the type size.

| Variant | Background | Symbol | Wordmark |
|---|---|---|---|
| On light | From `#ECEDEF` to white | `#3C1F66`, at least 11.3:1 | `#1A1C1F`, at least 14.6:1 |
| On dark | From black to `#1D1F22` | `#8E63DB`, at least 3.9:1 | `#E8E9EB`, at least 13.6:1 |

- Logos are exempt from the text contrast of WCAG 2.2 (SC 1.4.3), but the wordmark still meets
  4.5:1 and the symbol 3:1 on every background of its range.
- On any other background, such as a photo or a colour, the logo stands on a tile of `#17181A` or
  white.

## 5. Clear space and minimum size

- **Clear space** on every side of the logo and the symbol: the width of the profile's head, 16/36
  of the symbol's height.
- **Minimum size:** the symbol alone 16 px; the logo with the wordmark at a symbol height of 20 px
  on screen and 6 mm in print.

## 6. App icon and avatar

- **App icon** (`spurwerk-app-icon.svg`): a 48-unit tile with a corner radius of 10 in `#17181A`
 , the symbol in `#8E63DB` at 0.66 of its size, centred, 4.2:1 against
  the tile. It has no edge, so on a dark desktop it is found by its symbol.
- The icon of each package format is made from this master when the package is built, its sizes
  checked at the source then (O-77).
- **Avatar** of the organisation (`spurwerk-avatar.svg`, and `spurwerk-avatar.png` at 512 × 512):
  the same without the corner radius, because GitHub rounds it itself.

## 7. Social preview

- `spurwerk-social-preview.png`, 1280 × 640 pixels, 34 KB, on a solid `#17181A`: GitHub's
  recommendation of a PNG of that size under 1 MB with a solid background (O-77).
- The logo on dark, 680 px wide; below it, 48 px from the wordmark's descenders, the line "Plan,
  simulate, build, manage and operate model railways" in Noto Sans SemiBold at 34 px in `#A8ACB2`
  (`text.secondary`, Dark, 7.8:1); the whole block centred.
- Uploading it to the repository settings needs @greluc's yes (O-77); so does the avatar.

## 8. README heading

The heading of the repository's `README.md` is the logo, 48 px high, with the alternative text
"Spurwerk", in a `<picture>` element that shows `spurwerk-logo-on-dark.svg` when the reader's theme
is dark (`prefers-color-scheme: dark`) and `spurwerk-logo-on-light.svg` otherwise. GitHub documents
this element for READMEs ("Quickstart for writing on GitHub", GitHub Docs, checked 2026-12-09).

## 9. What the brand never does

- Keep the logo independent of the action colour in [03](03-colour-and-themes.md) §5.
- No gradients, shadows, outlines, glows or textures; no rotating, stretching, cropping or
  recolouring.
- The symbol never stands in for an icon of [09](09-iconography.md) and never marks a state, a
  status or a safety control.

## 10. Files

The files are listed in [`branding/README.md`](../../../branding/README.md). Every SVG carries
the two SPDX lines of ADR-0022 rule 1 in an XML comment and a `<title>`; a PNG is an export of
the SVG of the same name.

## 11. Changing the brand

- A change starts in this chapter and then changes the files (ADR-0012 rule 4).
- A changed wordmark is converted to outlines again from Noto Sans SemiBold, and a changed SVG gets
  its PNG exported again at the size of §6 or §7.
- Whether the CLA covers contributions under CC BY-SA 4.0 is part of O-56.

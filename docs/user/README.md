# User guide

> **Doc type:** Living reference — current. Last reviewed: 2026-12-31.

The source of the guide that ships with Spurwerk (ADR-0019, ADR-0063). This note is for people who
write it; it is not part of the guide. The pages in `src/` carry no document type of their own,
because everything in them is shown to the reader: they are a living reference as well.

| Path | What belongs there |
|---|---|
| `book.toml` | The settings of mdBook, and the pages that the help command opens |
| `src/` | The chapters in English, listed in `SUMMARY.md` |
| `po/de.po` | The German translation |
| `theme/` | The page and redirect templates and the two localised Appearance forms |
| `assets/` | The Flieder web styles, their MIT licence, page layout and scripts. The build adds the app’s default theme (`tokens.css`), its Noto files and the licences for Noto and Tabler Icons |

## Shared web assets

The [web chapter](../design/web.md) also covers the website and specifications.
Use the [cleared release](../plan/06-licence-analysis.md) of Flieder. Copy `web/tokens-radio.css`
as `flieder-tokens.css`, `web/input.js` as `flieder-input.js`, `web/flieder.css` under its own name and `LICENSE-MIT` as
`flieder-LICENCE.txt`. Add the MIT and copyright SPDX headers to the script and both stylesheets and
point the two Noto Sans URLs at the local files beside them. The checker of the CI cannot read
`light-dark()` with custom properties, so `flieder.css` names the paper of its tables as
`--document-paper` for each colour scheme.
Set `data-flieder-forced-colors="system-screen"` and `data-flieder-page="a4"` on
the root element. Flieder supplies both orientations and the four independent print
palettes. Select Light for paper and keep browser colour overrides enabled.
Keep layout rules in `guide.css`. The English
and German interface labels belong to the guide theme (ADR-0019 rule 2).
The build places the corresponding `theme/appearance.*.html` in the header of each
reading page, including the website and specifications. Colours, control size and A4 layout
work without scripts in browsers supporting `:has()`. The local `flieder-input.js` reports confirmed capabilities.
Verify the offline guide, website and specifications with and without scripts.
At the default text size, check the page gutter at 320, 599 and 600 CSS pixels.
It should measure 16, 16 and 32 pixels respectively. Check the header, Appearance
controls and chapter links on both sides of the breakpoint.
Automatic starts at Comfortable without a device report. Confirm that the
first touch completes on its original target before the layout changes.
On a hybrid device, check the explicit Compact and Comfortable choices. The `appearance.js` script adds Escape,
navigation markers and keyboard access to wide tables.

The build supplies the language of each help redirect and the chapter file name in the
language link. The translated guide uses the same file names and section IDs. The link
works without scripts. With scripting, `guide.js` also keeps its fragment in sync with
the current section.

## Building

Install the two tools once, in the versions that `.github/workflows/check.yml` names:

```powershell
cargo install --locked mdbook@0.5.4
```

```powershell
cargo install --locked mdbook-i18n-helpers@0.4.0
```

- `cargo xtask guide build` writes the guide in both languages to `out/guide`. It fails when a German
  text is missing, fuzzy or no longer used, when a link or an anchor leads nowhere, when an ID stands
  twice in a page, when a heading has no matching anchor in the other language or when a page
  would load anything from the network.
- `cargo xtask guide update` brings `po/de.po` in line with the pages. New texts are empty there,
  changed ones count as new. Translate them in the same commit.
- `cargo xtask guide check <axe-core> <browser>` checks the built pages with axe-core, once with
  their own colours and once with forced ones. CI runs it, after the Nu Html Checker.

## Writing

- Follow the [writing style](../design/system/07-writing-style.md) and use the words of the user
  interface exactly as the message catalogues have them, in both languages.
- Give every heading, including the page title and subsections, a stable ID such as
  `## Workspaces {#workspaces}`. Its address stays the same in every language and when
  the heading changes.
- A new topic of the help command is a page in `[output.html.redirect]` of `book.toml` and a
  variant of `GuideTopic` in `crates/ui/src/browser.rs`.

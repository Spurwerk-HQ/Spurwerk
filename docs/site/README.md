# Website

> **Doc type:** Living reference — current. Last reviewed: 2026-12-29.

The pages of `https://spurwerk.org/` that belong to the site itself (ADR-0016 rule 4, ADR-0017
rule 5). Everything else on it comes from the releases: the user guide, the specifications and the
schemas.

| Path | What belongs there |
|---|---|
| `en-GB/`, `de/` | The pages in both languages. `frame.html` surrounds each page; `releases.html` or `no-release.html` is the part of the home page about downloads |
| `site.css` | What the site adds to the style sheet of the user guide |
| `specification/` | The settings and the template with which mdBook builds `docs/spec/` |

`cargo xtask site build` replaces these marks: `@TITLE@` with the heading of the page, `@PAGE@` with
its file name, `@CONTENT@` with its text, `@ROOT@` with the way to the root of the site, `@RELEASES@`
and `@GUIDES@` with what is released, `@KEY@` with the release key, and `@PUBLISHER@` with the name
and address of the publisher.

Follow the [web chapter](../design/web.md) for navigation, Appearance and print. The build
ships the [guide's local assets](../user/README.md#shared-web-assets) and licences with
the site. The `@APPEARANCE@` position takes the guide's English or German form for colours,
control size and A4 printing. Print colours start at Light and stay independent of screen
colours. All choices work offline without scripts. Use `site.css` for the brand tile and site navigation.

## Building

- `cargo xtask site part` packs what this version publishes into `out/site-part`. It needs the tools
  of the [user guide](../user/README.md).
- `cargo xtask site build <folder>` puts the parts of all releases in the folder together, adds these
  pages and writes the site to `out/site`. It fails when a link leads nowhere, when a page would load
  anything from the network, when a release changes a schema that a stable release has published, and
  when the environment variable `SPWK_SITE_PUBLISHER` lacks a name and an address of at least three
  lines. The real ones never enter the repository; use invented ones to try it.
- `cargo xtask site check <axe-core> <browser>` checks the pages with axe-core. CI runs it, after the
  Nu Html Checker.

## Addresses

| Address | What stands there |
|---|---|
| `/guide/<version>/<language>/` | The user guide of a release |
| `/spec/<format>/<version>/` | A specification with its examples |
| `/schemas/…` | Every schema, at the address that its `$id` names |

What a stable release has published under a version never changes: a later release adds versions and
leaves these files alone. A pre-release shares no data with another version (ADR-0035 rule 2), so the
next version replaces its specifications and schemas. The [runbook](../runbook/website.md) describes
how the site is set up and published.

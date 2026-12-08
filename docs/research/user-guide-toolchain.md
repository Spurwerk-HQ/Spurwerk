# User-guide toolchain: mdBook, Sphinx, Asciidoctor, Typst, MkDocs and Zensical

> **Doc type:** Historical record — research findings for the ticket https://github.com/Spurwerk-HQ/Spurwerk/issues/15; kept on a research branch, never merged. Last reviewed: 2026-12-08.

## Question

Which maintained tools build a user guide from a plain-text source into accessible HTML (and optionally an accessible PDF) that ships with the app for offline use and context help and supports translation (for example mdBook, Sphinx, Asciidoctor, Typst), with their licences, the accessibility of their output and their translation workflows?

## Answer

- **No tool meets every requirement as shipped.** Each needs theme or configuration work for accessibility, offline use or German UI strings (inference).
- **HTML, closest to the stack: mdBook 0.5.4** (Rust, one binary, MPL-2.0).
  - Its default output makes no network request unless MathJax is enabled or a page holds Rust playground code blocks.
  - Search runs from a script-loaded index; custom heading IDs give stable anchors.
  - Translation is gettext-based through `mdbook-i18n-helpers` 0.4.0 (Apache-2.0).
  - Weak points: open accessibility issues (no skip link, sidebar toggle not keyboard-focusable, book title as `h1`), English UI strings hard-coded in the theme, and no German search stemming.
- **HTML, most mature translation workflow: Sphinx 9.2.0** (BSD-2-Clause).
  - Workflow: gettext builder plus `sphinx-intl` 2.4.0, with German search stemming.
  - It needs Python 3.13 or later. Its default theme has no accessibility statement.
- **Asciidoctor 2.0.26** (MIT, Ruby):
  - By default it loads Google Fonts, and it emits no HTML landmarks.
  - Content translation only through `po4a` (GPL-2.0-or-later, Perl).
- **Typst 0.15.1** (Apache-2.0, Rust, one binary) has the best PDF route, but its HTML and multi-file "bundle" export are experimental and feature-flagged.
- **MkDocs** has stalled: last release 1.6.1 in August 2024, last commit October 2025.
  - Material for MkDocs reaches end of life on 2027-05-05.
  - Its successor, Zensical, is at 0.1.5 (beta).
- **PDF against ADR-0013: no candidate today writes PDF 2.0 + PDF/A-4 + PDF/UA-2 + WTPDF.**
  - Typst: PDF 2.0, PDF/A-4 and tagged PDF/UA-1, but no PDF/UA-2 or WTPDF. PDF/UA-1 cannot be combined with PDF 2.0 or PDF/A-4.
  - Asciidoctor PDF cannot tag at all.
  - Sphinx through LaTeX has no tagging support, only a manual workaround.
  - mdBook has no PDF output of its own.

| Tool | Current release | Licence | Runtime / footprint | Maintenance | HTML accessibility (default) | Offline (default output) | Offline search | Stable anchors | Translation | PDF vs ADR-0013 |
|---|---|---|---|---|---|---|---|---|---|---|
| mdBook | 0.5.4, 2026-07-06 | MPL-2.0 | Rust; one binary (4–5 MB archives) | Active (rust-lang org) | `lang`/`dir`, `<main>`, labelled `<nav>`, ARIA on controls; no skip link; open a11y issues | Yes; fonts local; MathJax (cdnjs) if enabled; Rust playground blocks contact play.rust-lang.org | Yes, index loaded as a script; no German stemming | Custom `{ #id }`; auto IDs from text | `mdbook-i18n-helpers` (gettext), one build per language | No PDF; third-party back ends |
| Sphinx | 9.2.0, 2026-10-20 | BSD-2-Clause | Python ≥ 3.13; LaTeX for PDF | Active | Basic theme: ARIA roles for navigation, main, contentinfo; no skip link; no statement | Yes; MathJax from jsDelivr if `sphinx.ext.mathjax` is used | Index loaded as a script, German stemming; result summaries use `fetch` | Explicit labels; permalinks on headings | gettext builder + `sphinx-intl`, one build per language | LaTeX, no tagging support; open proposal |
| Asciidoctor | 2.0.26, 2025-10-24 | MIT | Ruby (also Asciidoctor.js, Node) | Active repo; last release 2025-10 | Converter emits no `<main>`, `<nav>`, ARIA or skip link | No: Google Fonts by default; Font Awesome and MathJax from cdnjs when used | None built in (single page); Antora adds an alpha Lunr extension | Custom IDs; auto `_title` IDs | `po4a` (gettext); built-in labels via `attributes.adoc` | Asciidoctor PDF: untagged, PDF 1.4, PDF/A-1 to -3 only |
| Typst | 0.15.1, 2026-07-17 | Apache-2.0 | Rust; one binary (14–21 MB archives) | Active | HTML experimental; semantic markup, no CSS | Yes (no CSS or scripts emitted) | None documented | Labels; IDs only on link targets | None built in; `sys.inputs`, `linguify` | PDF 2.0, PDF/A-4, PDF/UA-1; no PDF/UA-2, no WTPDF |
| MkDocs | 1.6.1, 2024-08-30 | BSD-2-Clause | Python ≥ 3.8 | Stalled (inference) | Built-in theme: `role="main"`; no statement | No: highlight.js from cdnjs by default | Web Worker (inference: blocked on `file://`) | Not researched | Plug-ins (not researched) | None found |
| Zensical | 0.1.5, 2026-12-02 | MIT | Rust core in Python wheels, Python ≥ 3.11 | Beta | Not documented | Offline plug-in; Google Fonts and a shim from unpkg by default | Offline plug-in made for `file://` | Not researched | UI in 69 languages; one language per site | None found |

## Findings

### 1. What the repository asks for

- O-47: source format and renderer; offline shipping and context help (R-NF-5, R-DOC-2); translation (R-L10N-4); accessibility checks (R-DOC-9).
  - A tool outside the O-12 tool set needs @greluc's approval.
  - A PDF edition falls under ADR-0013.
- ADR-0013 rule 3: every PDF is PDF 2.0 and conforms to PDF/A-4, PDF/UA-2 and WTPDF.
- ADR-0006: UI texts are Fluent language packs. gettext was rejected for the UI.
- The privacy gate (AGENTS.md; 04 §9.3) lists five destinations. None covers a CDN or font server.

### 2. mdBook

- **Release:** 0.5.4, created 2026-07-06; licence MPL-2.0; `rust-version` 1.88.0 ([crates.io API](https://crates.io/api/v1/crates/mdbook), checked 2026-12-08).
  - The GitHub release v0.5.4 (2026-07-06) has prebuilt archives of 4.2–4.7 MB for Windows x86-64, macOS arm64 and x86-64, and Linux x86-64 and arm64 ([release](https://github.com/rust-lang/mdBook/releases/tag/v0.5.4), checked 2026-12-08). No Windows arm64 archive is offered.
- **Maintenance:**
  - The repository is not archived. Last push 2026-12-06; 631 open issues and pull requests ([GitHub API](https://api.github.com/repos/rust-lang/mdBook), checked 2026-12-08).
  - 0.5.0 split the crate into `mdbook-driver`, `mdbook-preprocessor` and others for library use (#2766). It removed `copy-fonts` (#2790) and the unused `book.multilingual` (#2775) ([CHANGELOG](https://github.com/rust-lang/mdBook/blob/master/CHANGELOG.md), checked 2026-12-08).
- **Accessibility of the HTML** (template `index.hbs` at v0.5.4, [source](https://github.com/rust-lang/mdBook/blob/v0.5.4/crates/mdbook-html/front-end/templates/index.hbs), checked 2026-12-08):
  - `<html lang dir>` comes from the book's language. The output has a `<main>`, a `<nav>` labelled as table of contents, and two `<nav>` "Page navigation" blocks with `aria-keyshortcuts`. Buttons carry ARIA labels and expanded states.
  - The template has no skip link: no "skip" string occurs in it.
  - The book title is an `h1` in the menu bar. The sidebar toggle is a `<label>` for a hidden checkbox. JavaScript fills the sidebar; without JavaScript it falls back to an `iframe` of `toc.html`.
  - UI strings are hard-coded in English, e.g. "Search this book ...", "Toggle Table of Contents", "Print this book".
  - 0.5.3 stopped global key presses firing while another element has focus (#3087) ([CHANGELOG](https://github.com/rust-lang/mdBook/blob/master/CHANGELOG.md)).
- **Open accessibility issues** ([GitHub search](https://github.com/rust-lang/mdBook/issues?q=is%3Aopen+accessibility), checked 2026-12-08):
  - #2615: hamburger menu not keyboard-focusable (2025-03-23, open, labelled A-accessibility).
  - #2734: link colour in dark mode.
  - #1789: code blocks for blind users.
  - #1725: navigation bar for screen-reader users.
  - #2372: chapters must start at `h2` because the title is `h1`.
  - #1646: active link colour in the light theme.
  - #1915: asks for a better web-accessibility score (2022).
- **No WCAG statement and no contrast measurement** of the default themes were found in the docs or the repository.
- **Offline use:**
  - Fonts are local WOFF2 files: Open Sans (Apache-2.0) and Source Code Pro (OFL) ([fonts.css](https://github.com/rust-lang/mdBook/blob/v0.5.4/crates/mdbook-html/front-end/fonts/fonts.css)).
  - Font Awesome icons are embedded SVGs since 0.5.0 (#1330).
  - MathJax 2.7.1 loads from `cdnjs.cloudflare.com` only when `mathjax-support` is on. It is off by default ([index.hbs](https://github.com/rust-lang/mdBook/blob/v0.5.4/crates/mdbook-html/front-end/templates/index.hbs); [renderer docs](https://rust-lang.github.io/mdBook/format/configuration/renderers.html), checked 2026-12-08).
  - On a page with `.playground` code blocks, `book.js` fetches the crate list from `play.rust-lang.org` on load ([book.js v0.5.4](https://github.com/rust-lang/mdBook/blob/v0.5.4/crates/mdbook-html/front-end/js/book.js)). The `[output.html.playground]` table, e.g. `runnable` (default `true`), controls the Rust code-block integration ([renderer docs](https://rust-lang.github.io/mdBook/format/configuration/renderers.html)). Which code blocks count as Rust samples was not established.
- **Search:**
  - It uses `elasticlunr`. `searcher.js` adds `searchindex.js` as a `<script>` element instead of fetching it ([searcher.js](https://github.com/rust-lang/mdBook/blob/v0.5.4/crates/mdbook-html/front-end/searcher/searcher.js)), so it should work from `file://` URLs (inference).
  - The search options have no language setting. Issue #1081, "Search does not support non-English languages", has been open since 2019. Issue #5, "Add multilingual support", has been open since 2015 ([A-Localization issues](https://github.com/rust-lang/mdBook/issues?q=is%3Aopen+label%3AA-Localization), checked 2026-12-08).
- **Anchors:**
  - Heading attributes `{ #id .class }` set an ID that survives title changes. Automatic IDs come from the heading text ([Markdown docs](https://rust-lang.github.io/mdBook/format/markdown.html), checked 2026-12-08).
  - Since 0.5.0, header IDs use Unicode lowercasing (#2922) and internal IDs carry an `mdbook-` prefix (#2808).
- **Other HTML features** ([renderer docs](https://rust-lang.github.io/mdBook/format/configuration/renderers.html)): `print.html` (on by default), redirects, hashed asset names, and admonitions, definition lists, footnotes, tables and image `alt` text ([Markdown docs](https://rust-lang.github.io/mdBook/format/markdown.html)).

### 3. mdbook-i18n-helpers and mdBook PDF back ends

- **mdbook-i18n-helpers:**
  - 0.4.0, 2025-11-27, Apache-2.0. It depends on `mdbook-preprocessor` and `mdbook-renderer` ^0.5.0, so it fits mdBook 0.5 ([crates.io API](https://crates.io/api/v1/crates/mdbook-i18n-helpers), checked 2026-12-08).
  - The GitHub releases page stops at 0.3.6 (2025-09-05). Last push 2026-12-08 ([GitHub API](https://api.github.com/repos/google/mdbook-i18n-helpers)).
  - The README says it is not an officially supported Google product. Sibling crates: `i18n-report` (translation status as HTML) and `mdbook-tera-backend` ([README](https://github.com/google/mdbook-i18n-helpers), checked 2026-12-08).
- **Workflow** ([USAGE.md](https://github.com/google/mdbook-i18n-helpers/blob/main/i18n-helpers/USAGE.md), checked 2026-12-08):
  1. The `mdbook-xgettext` renderer writes `po/messages.pot`.
  2. GNU gettext `msginit`/`msgmerge` create and update `po/xx.po`.
  3. The `mdbook-gettext` preprocessor applies a language during a build such as `MDBOOK_BOOK__LANGUAGE=de mdbook build -d book/de`.
- **Workflow details** (same source):
  - Fuzzy entries are ignored and the original text is shown.
  - From code blocks, only comments and string literals are extracted.
  - `<!-- i18n:skip -->` excludes content.
  - Each language is a separate output directory.
- **PDF back ends (third-party; their PDF accessibility was not researched)** ([crates.io API](https://crates.io/api/v1/crates/mdbook-pandoc), checked 2026-12-08):
  - `mdbook-pandoc` 0.11.1 (2026-06-27, MIT OR Apache-2.0, mdBook 0.5).
  - `mdbook-typst-pdf` 0.7.3 (2026-03-28, MIT OR Apache-2.0, mdBook 0.5).
  - `mdbook-typst` 0.1.10 (needs `mdbook` ^0.4.52, so not on 0.5 (inference)).
  - `mdbook-pdf` 0.1.13 (GPL-3.0, headless Chrome).
- **Pandoc**, which `mdbook-pandoc` drives: 3.14, 2026-11-12, GPL-2.0-or-later ([release](https://github.com/jgm/pandoc/releases/tag/3.14); [COPYRIGHT](https://github.com/jgm/pandoc/blob/main/COPYRIGHT), checked 2026-12-08).

### 4. Sphinx

- **Release:**
  - 9.2.0. The changelog says released 2026-10-20; PyPI upload 2026-10-21 UTC. BSD-2-Clause; `requires_python >=3.13` ([PyPI JSON](https://pypi.org/pypi/Sphinx/json); [CHANGES.rst](https://github.com/sphinx-doc/sphinx/blob/v9.2.0/CHANGES.rst), checked 2026-12-08).
  - 9.2.0 dropped Python 3.12 (#14762). The docs at `/master/` are built with 9.3.0, a development version (inference from the page footer).
- **Maintenance:** last push 2026-12-07; 1,366 open issues and pull requests ([GitHub API](https://api.github.com/repos/sphinx-doc/sphinx)).
- **Markdown source:** possible through MyST-Parser 5.2.0 (2026-11-10, MIT, Sphinx ≥ 8, < 10) ([PyPI JSON](https://pypi.org/pypi/myst-parser/json), checked 2026-12-08).
- **HTML accessibility:**
  - The default `html_theme` is `alabaster` ([source v9.2.0](https://github.com/sphinx-doc/sphinx/blob/v9.2.0/sphinx/builders/html/__init__.py); [configuration](https://www.sphinx-doc.org/en/master/usage/configuration.html), checked 2026-12-08).
  - The `basic` layout uses `role="navigation"` with labels, `role="main"` and `role="contentinfo"` on `div`s. It has no skip link ([layout.html v9.2.0](https://github.com/sphinx-doc/sphinx/blob/v9.2.0/sphinx/themes/basic/layout.html)).
  - The theming page makes no accessibility claim ([theming](https://www.sphinx-doc.org/en/master/usage/theming.html), checked 2026-12-08).
  - Open issues: #14030 (missing `aria-level`), #12811 (Escape does not close the search modal) and #13841 (`lang` set to the source language for untranslated text) ([GitHub search](https://github.com/sphinx-doc/sphinx/issues?q=is%3Aopen+accessibility), checked 2026-12-08).
- **An accessibility-focused theme:** `pydata-sphinx-theme` 0.25.0 (2026-12-08, BSD).
  - It aims at WCAG 2 AA or AAA contrast, uses high-contrast code styles and visible focus, and recommends Lighthouse CI and Pa11y CI.
  - It warns that automated tools catch only 30–40 % of issues ([accessibility page](https://pydata-sphinx-theme.readthedocs.io/en/stable/user_guide/accessibility.html), checked 2026-12-08).
- **Offline use:**
  - `alabaster` 1.0.0 contacts remote hosts only when analytics or a GitHub button are configured ([alabaster layout.html](https://github.com/sphinx-doc/alabaster/blob/1.0.0/alabaster/layout.html), checked 2026-12-08).
  - `sphinx.ext.mathjax` loads MathJax 4 from `cdn.jsdelivr.net` by default; a local copy or `imgmath` avoids that ([math docs](https://www.sphinx-doc.org/en/master/usage/extensions/math.html), checked 2026-12-08).
- **Search:**
  - `searchtools.js` loads the index through a `<script>` element, but fetches each result page with `fetch()` for its summary ([searchtools.js v9.2.0](https://github.com/sphinx-doc/sphinx/blob/v9.2.0/sphinx/themes/basic/static/searchtools.js)). Summaries may fail from `file://` (inference).
  - `html_search_language` supports German with a stemmer ([configuration](https://www.sphinx-doc.org/en/master/usage/configuration.html)). 9.1.1 fixed stemmer lookup for some languages (#14229).
- **Anchors** ([referencing](https://www.sphinx-doc.org/en/master/usage/referencing.html); [configuration](https://www.sphinx-doc.org/en/master/usage/configuration.html), checked 2026-12-08):
  - Explicit labels (`.. _label:`) work across files, and `:ref:` warns when a target breaks.
  - `html_permalinks` (default on) adds anchors to headings.
- **Translation** ([i18n docs](https://www.sphinx-doc.org/en/master/usage/advanced/intl.html), checked 2026-12-08):
  - `-M gettext` writes `.pot` files. Translators work on `.po` files, which are compiled to `.mo`.
  - Each language is a separate build with `-D language=de`. Each doctree element, such as a paragraph or list item, is one message.
  - The docs name Transifex and Weblate.
  - `sphinx-intl` 2.4.0 (2026-08-30, BSD-2-Clause, Python ≥ 3.10) updates and builds catalogues ([PyPI JSON](https://pypi.org/pypi/sphinx-intl/json)).
- **PDF:**
  - The LaTeX builder supports pdflatex, xelatex, lualatex and platex. The LaTeX page mentions no tagged PDF, PDF/UA, PDF/A or PDF 2.0 ([latex.html](https://www.sphinx-doc.org/en/master/latex.html), checked 2026-12-08).
  - Issue #13134, "Support for the LaTeX Tagging Project", is open (2024-11-14; last comment 2025-11-27) ([issue](https://github.com/sphinx-doc/sphinx/issues/13134), checked 2026-12-08):
    - Users prepend `\DocumentMetadata` (PDF 2.0, `ua-2`, `a-4f`) by hand. The reporter says the result passes veraPDF's PDF/A-4f profile.
    - Another user could not get image `alt` text into the LaTeX output.
    - A maintainer comment says LaTeX's tagging interface keeps changing.
  - The LaTeX Tagging Project's PDF/UA-2 and WTPDF examples were made with prototype code (March 2024) ([tagging project](https://latex3.github.io/tagging-project/), checked 2026-12-08).
  - `rinohtype` 0.5.6, an alternative PDF builder, is AGPL-3.0-only and beta ([PyPI JSON](https://pypi.org/pypi/rinohtype/json)). Its tagging was not researched.

### 5. Asciidoctor, Asciidoctor PDF and po4a

- **Release:**
  - Asciidoctor 2.0.26, 2025-10-24, MIT, Ruby gem ([RubyGems API](https://rubygems.org/api/v1/gems/asciidoctor.json), checked 2026-12-08).
  - The repository is active (last push 2026-12-07) ([GitHub API](https://api.github.com/repos/asciidoctor/asciidoctor)).
  - Asciidoctor.js 4.4.0 (2026-12-06, MIT) runs on Node ([npm registry](https://registry.npmjs.org/@asciidoctor%2Fcore)).
- **HTML output** ([HTML backend](https://docs.asciidoctor.org/asciidoctor/latest/html-backend/); [default stylesheet](https://docs.asciidoctor.org/asciidoctor/latest/html-backend/default-stylesheet/), checked 2026-12-08):
  - One HTML file per document.
  - The stylesheet is embedded when run from the CLI.
  - Web fonts (Open Sans, Noto Serif, Droid Sans Mono) load from Google Fonts by default; `-a webfonts!` turns this off. The docs mention GDPR concerns.
- **Other remote resources** ([local Font Awesome](https://docs.asciidoctor.org/asciidoctor/latest/html-backend/local-font-awesome/); [html5.rb v2.0.26](https://github.com/asciidoctor/asciidoctor/blob/v2.0.26/lib/asciidoctor/converter/html5.rb), checked 2026-12-08):
  - Font Awesome loads from cdnjs with `icons=font`; `iconfont-remote!` switches to a local copy.
  - MathJax loads from cdnjs when STEM is used.
- **Accessibility:**
  - The HTML5 converter source at v2.0.26 contains no `<main>`, `<nav>`, `<header>`, ARIA attribute or skip link (search of [html5.rb](https://github.com/asciidoctor/asciidoctor/blob/v2.0.26/lib/asciidoctor/converter/html5.rb)).
  - Open issues ([GitHub search](https://github.com/asciidoctor/asciidoctor/issues?q=is%3Aopen+accessibility), checked 2026-12-08):
    - #242: a semantic HTML5 converter (2013).
    - #1664: semantic role names instead of colours in the default stylesheet (2016).
    - #4688: accessibility attributes for the `btn:` and `menu:` macros (2025).
  - No WCAG statement was found.
- **Anchors** ([auto IDs](https://docs.asciidoctor.org/asciidoc/latest/sections/auto-ids/), checked 2026-12-08):
  - Automatic section IDs come from the title, with `_` as prefix and separator, so they change when the title changes.
  - Custom IDs replace them.
- **Localisation** ([localization support](https://docs.asciidoctor.org/asciidoctor/latest/localization-support/), checked 2026-12-08):
  - Built-in labels are English. An `attributes.adoc` file holds translations, German included.
  - Content translation is not supported out of the box; a gettext integration is under discussion.
  - HTML and PDF fully support only left-to-right text.
- **po4a:**
  - 0.74, 2025-07-12. Its formats include AsciiDoc, text with a Markdown option, and LaTeX; reStructuredText and Typst are not listed ([po4a.org](https://po4a.org/), checked 2026-12-08).
  - Licence GPL v2.0 or later; written in Perl ([README](https://github.com/mquinson/po4a/blob/master/README.md)).
  - By default po4a writes a translated file only if at least 80 % of it is translated (`--keep`) ([po4a POD v0.74](https://github.com/mquinson/po4a/blob/v0.74/po4a)).
  - NEWS lists an unreleased 0.75. Last push 2026-08-17 ([NEWS](https://github.com/mquinson/po4a/blob/master/NEWS), checked 2026-12-08).
- **Asciidoctor PDF:**
  - 2.3.28, 2026-11-20, MIT, built on Prawn ([RubyGems API](https://rubygems.org/api/v1/gems/asciidoctor-pdf.json); [docs](https://docs.asciidoctor.org/pdf-converter/latest/), checked 2026-12-08).
  - A project member wrote on 2025-08-15 that Prawn cannot create tagged PDFs and that tagging is not on the roadmap ([#2582](https://github.com/asciidoctor/asciidoctor-pdf/issues/2582)). In 2022, PDF/UA was called out of scope ([#2187](https://github.com/asciidoctor/asciidoctor-pdf/issues/2187)).
  - The Ghostscript optimiser offers PDF/A-1, -2, -3 and PDF/X, at PDF 1.4 ([optimize-pdf](https://docs.asciidoctor.org/pdf-converter/latest/optimize-pdf/), checked 2026-12-08).
- **Antora** 3.2.3 (2026-11-15, MPL-2.0, Node) builds multi-page AsciiDoc sites. Its search extension `@antora/lunr-extension` is at 1.0.0-alpha.13 ([npm registry](https://registry.npmjs.org/antora), checked 2026-12-08). Its accessibility was not researched.

### 6. Typst

- **Release:**
  - 0.15.1, 2026-07-17, Apache-2.0. `typst-cli` is on crates.io; `rust-version` 1.92 ([crates.io API](https://crates.io/api/v1/crates/typst-cli), checked 2026-12-08).
  - The release offers single-binary archives of 13.8–21.4 MB for Windows x86-64 and arm64, macOS arm64 and x86-64, and Linux musl x86-64, arm64, armv7 and riscv64 ([release](https://github.com/typst/typst/releases/tag/v0.15.1), checked 2026-12-08).
  - The repository is active (last push 2026-12-08).
- **PDF** ([PDF reference](https://typst.app/docs/reference/pdf/), v0.15.1 docs, checked 2026-12-08):
  - PDF 1.4–2.0 (1.7 by default).
  - PDF/A-1b/1a, 2b/2u/2a, 3b/3u/3a and 4/4f/4e.
  - Tagged PDF always, unless `--no-pdf-tags`.
  - PDF/UA-1 only. The docs say PDF/UA-1 is incompatible with PDF/A-4 and with PDF 2.0, and that PDF/UA-2 is not yet supported.
- **Accessibility guide** ([guide](https://typst.app/docs/guides/accessibility/), v0.15.1, checked 2026-12-08):
  - PDF/UA-2 is planned and WTPDF is not supported.
  - It recommends WCAG AA and an HTML edition alongside the PDF.
  - It notes that PDF cannot reflow text spacing as WCAG 1.4.12 describes.
- **PDF/UA-2 status:**
  - Tracking issue #7006 has been open since 2025-10-02 (updated 2026-11-11) ([issue](https://github.com/typst/typst/issues/7006), checked 2026-12-08).
  - `typst-pdf` 0.15.1 depends on `krilla` ^0.8.2 ([crates.io API](https://crates.io/api/v1/crates/typst-pdf/0.15.1/dependencies)).
  - krilla issue #449 (open) lists veraPDF PDF/UA-2 failures in krilla's PDF 2.0 output ([issue](https://github.com/LaurenzV/krilla/issues/449), checked 2026-12-08).
- **HTML** ([HTML reference](https://typst.app/docs/reference/html/); [bundle](https://typst.app/docs/reference/bundle/), v0.15.1, checked 2026-12-08):
  - Experimental and behind `--features html`. The docs say not to use it in production.
  - It emits semantic markup and no CSS. A `title` becomes `h1` and a level-1 heading becomes `h2` ([accessibility guide](https://typst.app/docs/guides/accessibility/)).
  - Multi-file sites need the experimental `bundle` target. Its labels are global across documents.
  - No search is documented.
- **Anchors:** `typst-html` attaches IDs to elements that are link targets, built from their labels ([link.rs v0.15.1](https://github.com/typst/typst/blob/v0.15.1/crates/typst-html/src/link.rs), checked 2026-12-08). A heading that nothing links to may get no ID, which matters for deep links from the app (inference).
- **Translation:**
  - No built-in workflow was found.
  - `sys.inputs` passes `--input key=value` at build time, which could select a language (inference) ([sys](https://typst.app/docs/reference/foundations/sys/), checked 2026-12-08).
  - The package `linguify` 0.5.0 (2025-12-19, MIT) looks up short strings by key from TOML and lists Fluent support ([Universe](https://typst.app/universe/package/linguify), checked 2026-12-08).
  - po4a lists no Typst module (§5).

### 7. MkDocs, Material for MkDocs and Zensical

- **MkDocs:**
  - 1.6.1, 2024-08-30, BSD-2-Clause, Python ≥ 3.8 ([PyPI JSON](https://pypi.org/pypi/mkdocs/json), checked 2026-12-08).
  - Last commit 2025-10-20 ([commits](https://github.com/mkdocs/mkdocs/commits/master), checked 2026-12-08). Issue #4032 (`serve` no longer watches files with newer `click`, 34 comments) and #3679 ("Update Maintainership within documentation") are open.
  - The README makes no status statement. The project looks stalled (inference).
- **MkDocs built-in theme** ([base.html 1.6.1](https://github.com/mkdocs/mkdocs/blob/1.6.1/mkdocs/themes/mkdocs/base.html); [mkdocs_theme.yml](https://github.com/mkdocs/mkdocs/blob/1.6.1/mkdocs/themes/mkdocs/mkdocs_theme.yml)):
  - `highlightjs: true` by default, so highlight.js 11.8.0 loads from cdnjs.
  - It uses `role="main"`.
  - Search runs in a Web Worker ([main.js](https://github.com/mkdocs/mkdocs/blob/1.6.1/mkdocs/contrib/search/templates/search/main.js)).
- **Material for MkDocs:**
  - 9.8.2, 2026-11-19, MIT. PyPI classifier: "Development Status :: 7 - Inactive" ([PyPI JSON](https://pypi.org/pypi/mkdocs-material/json)).
  - The README says it reaches end of life on 2027-05-05 and names Zensical as its successor ([README](https://github.com/squidfunk/mkdocs-material), checked 2026-12-08).
  - Its offline plug-in keeps search working from a downloaded folder. Features that use `fetch` fail from the file system ([offline docs](https://squidfunk.github.io/mkdocs-material/setup/building-for-offline-usage/)).
- **Zensical:**
  - 0.1.5, 2026-12-02, MIT. PyPI classifier "4 - Beta"; Python ≥ 3.11 ([PyPI JSON](https://pypi.org/pypi/zensical/json)).
  - It ships as abi3 Python wheels built from a Rust core ([release](https://github.com/zensical/zensical/releases/tag/v0.1.5), checked 2026-12-08).
  - Offline plug-in: it fetches an `iframe-worker` shim from unpkg.com unless self-hosted, and `fetch`-based features fail from `file://` ([offline](https://zensical.org/docs/setup/offline/)).
  - Google Fonts integration is on unless `font = false` ([fonts](https://zensical.org/docs/setup/fonts/)).
  - The UI comes in 69 languages, German included. The site has one language; other languages link through `extra.alternate`. No content-translation workflow is documented ([language](https://zensical.org/docs/setup/language/), all checked 2026-12-08).

### 8. Translation helpers compared

| Helper | Release | Licence | Works with | Fallback |
|---|---|---|---|---|
| mdbook-i18n-helpers | 0.4.0, 2025-11-27 | Apache-2.0 | mdBook 0.5 | Source text for fuzzy or missing entries |
| sphinx-intl | 2.4.0, 2026-08-30 | BSD-2-Clause | Sphinx gettext builder | Not stated on the i18n page |
| po4a | 0.74, 2025-07-12 | GPL-2.0-or-later | AsciiDoc, Markdown (text module), LaTeX | Source text; file withheld under 80 % |
| linguify | 0.5.0, 2025-12-19 | MIT | Typst, short strings only | Default language |

- All three document-level helpers use gettext PO files. None uses Fluent (inference from the pages in §§3–5).

### 9. PDF against ADR-0013

| Route | PDF 2.0 | PDF/A-4 | Tagged | PDF/UA-2 | WTPDF |
|---|---|---|---|---|---|
| Typst 0.15.1 | Yes | Yes (4, 4f, 4e) | Yes, by default | No (planned) | No |
| Asciidoctor PDF 2.3.28 | No (PDF 1.4) | No (A-1 to A-3) | No | No | No |
| Sphinx 9.2.0 via LaTeX | Not in Sphinx; manual `\DocumentMetadata` | Manual, reported for A-4f | Not supported by Sphinx | Manual, prototype in LaTeX | Not stated |
| mdBook 0.5.4 | No PDF output | – | – | – | – |

- Typst's PDF path uses `krilla` 0.8.2, the same crate that O-39 lists as the app's PDF candidate. Both routes wait on the same PDF/UA-2 gap (inference).

### 10. Cross-cutting observations (inference)

- Every route needs a chosen theme or template plus checks before it meets R-DOC-9. None of the tools publishes a WCAG conformance statement for its own default output.
- The only exception is `pydata-sphinx-theme`, which documents contrast targets for its theme.
- Default output contacts the network for:
  - Asciidoctor (Google Fonts);
  - MkDocs (cdnjs);
  - Zensical (Google Fonts, unpkg);
  - mdBook and Sphinx when MathJax is enabled;
  - mdBook also for Rust playground code blocks.
- A built guide copied into the app carries third-party assets: mdBook's MPL-2.0 front end, Open Sans and Source Code Pro fonts, and Sphinx's JavaScript. Their notices would have to ship with it.

## Differences from the plan

- **AGENTS.md, "Tech stack", rule "Our own code is Rust only":** it does not say whether templates, CSS and JavaScript for the guide's HTML count as own code. Every candidate needs some (inference):
  - mdBook's English UI strings and its missing skip link are fixed only by overriding `index.hbs`;
  - Typst's HTML has no CSS;
  - Sphinx and Asciidoctor themes are templates.
- **ADR-0006, "Alternatives considered" (gettext):** the ADR says a changed source text silently breaks gettext translations. The guide helpers fall back to the source text instead:
  - `mdbook-gettext` ignores fuzzy entries;
  - po4a falls back and withholds files under 80 %.
  - The ADR decides UI catalogues only and is not contradicted. The guide would bring a second translation format (PO) beside Fluent, which no document mentions yet (inference).
- **R-DOC-9 (03) via R-UI-24:** its default names WCAG 2.2 as WCAG2ICT applies it to software, and EN 301 549 clause 11. The guide is HTML opened in a browser, where WCAG applies to it as web content. The Typst guide says WCAG fully applies to HTML output. Whether R-DOC-9 should name the web criteria is for O-36 and O-47 (inference).
- **Privacy gate (AGENTS.md) and 04 §9.3:** the inventory has no rule that the bundled guide makes no network requests. Several tools' defaults contact CDNs or Google Fonts (§10). R-NF-5 requires offline function but does not forbid remote requests from the guide (inference).
- **O-47 (open-points.md):** the row does not refer to O-39, although a Typst PDF edition depends on the same `krilla` PDF/UA-2 gap (§9) (inference).
- No statement in the repository was found to be contradicted by a source.
  - `krilla` 0.8.2 is still the newest version (crates.io, 2026-12-08), as 04 §10 and O-39 say.

## Not reached or uncertain

- **Sphinx search from `file://`:** whether the `fetch()` result summaries fail there was inferred from code, not tested.
- **Other `file://` behaviour, all inferred from code and not tested:**
  - mdBook's script-loaded index works there;
  - MkDocs' Web Worker search is blocked there.
- **Deep links from the app:** whether the platform's "open URL" call keeps a `#fragment` on a `file://` URL was not researched.
- **Contrast:** no tool except `pydata-sphinx-theme` documents measured contrast for its default theme. The mdBook, alabaster, Asciidoctor and MkDocs themes were not measured.
- **Not researched:**
  - MkDocs and Zensical anchors and translation plug-ins (e.g. `mkdocs-static-i18n` 1.3.1, MIT);
  - Furo and the Read the Docs theme for Sphinx;
  - the PDF accessibility of the third-party mdBook back ends;
  - Antora's default UI.
- **Fetch failures:** two po4a and Asciidoctor URLs returned HTTP 404; the facts were taken from other pages of the same projects instead.
- **Sphinx and LaTeX:** the claim that a manually prepared LaTeX build passes veraPDF's PDF/A-4f profile is a user's report in #13134, not a project statement.
- **Version mismatches:**
  - `mdbook-i18n-helpers` has 0.4.0 on crates.io but its GitHub releases page stops at 0.3.6;
  - the Sphinx `/master/` docs show 9.3.0, which is not on PyPI.

## Sources

All checked on 2026-12-08.

- https://crates.io/api/v1/crates/mdbook — mdBook version, date, licence, `rust-version`.
- https://github.com/rust-lang/mdBook/releases/tag/v0.5.4 — prebuilt archives and sizes.
- https://api.github.com/repos/rust-lang/mdBook — repository status, last push, open count.
- https://github.com/rust-lang/mdBook/blob/master/CHANGELOG.md — 0.5.x changes (crate split, IDs, fonts, focus fix).
- https://github.com/rust-lang/mdBook/blob/v0.5.4/crates/mdbook-html/front-end/templates/index.hbs — landmarks, ARIA, no skip link, English UI strings, MathJax CDN.
- https://github.com/rust-lang/mdBook/blob/v0.5.4/crates/mdbook-html/front-end/fonts/fonts.css — local fonts and their licences.
- https://github.com/rust-lang/mdBook/blob/v0.5.4/crates/mdbook-html/front-end/searcher/searcher.js — script-loaded search index.
- https://rust-lang.github.io/mdBook/format/configuration/renderers.html — HTML renderer options.
- https://rust-lang.github.io/mdBook/format/markdown.html — heading IDs, Markdown extensions.
- https://github.com/rust-lang/mdBook/issues (searches for accessibility and A-Localization) — open issues.
- https://crates.io/api/v1/crates/mdbook-i18n-helpers — version, licence, mdBook 0.5 dependencies.
- https://github.com/google/mdbook-i18n-helpers — crates, status note, licence.
- https://github.com/google/mdbook-i18n-helpers/blob/main/i18n-helpers/USAGE.md — gettext workflow and fallback.
- https://crates.io/api/v1/crates/mdbook-pandoc (and `mdbook-typst-pdf`, `mdbook-typst`, `mdbook-pdf`) — PDF back ends.
- https://github.com/jgm/pandoc/releases/tag/3.14 and https://github.com/jgm/pandoc/blob/main/COPYRIGHT — Pandoc release and licence.
- https://pypi.org/pypi/Sphinx/json and https://github.com/sphinx-doc/sphinx/blob/v9.2.0/CHANGES.rst — Sphinx release, Python requirement, fixes.
- https://github.com/sphinx-doc/sphinx/blob/v9.2.0/sphinx/builders/html/__init__.py — default theme and options.
- https://github.com/sphinx-doc/sphinx/blob/v9.2.0/sphinx/themes/basic/layout.html — ARIA roles, no skip link.
- https://github.com/sphinx-doc/sphinx/blob/v9.2.0/sphinx/themes/basic/static/searchtools.js — index loading and `fetch` summaries.
- https://www.sphinx-doc.org/en/master/usage/advanced/intl.html — translation workflow.
- https://www.sphinx-doc.org/en/master/usage/configuration.html — search languages, permalinks, default theme.
- https://www.sphinx-doc.org/en/master/usage/referencing.html — labels.
- https://www.sphinx-doc.org/en/master/usage/theming.html — built-in themes, no accessibility claim.
- https://www.sphinx-doc.org/en/master/usage/extensions/math.html — MathJax 4 CDN default.
- https://www.sphinx-doc.org/en/master/latex.html — LaTeX engines, no tagging statement.
- https://github.com/sphinx-doc/sphinx/issues/13134 — LaTeX tagging proposal and workaround.
- https://latex3.github.io/tagging-project/ — tagging project status.
- https://github.com/sphinx-doc/alabaster/blob/1.0.0/alabaster/layout.html — optional remote features.
- https://pydata-sphinx-theme.readthedocs.io/en/stable/user_guide/accessibility.html — theme accessibility work.
- https://pypi.org/pypi/sphinx-intl/json, https://pypi.org/pypi/myst-parser/json, https://pypi.org/pypi/rinohtype/json — helper releases and licences.
- https://rubygems.org/api/v1/gems/asciidoctor.json and https://rubygems.org/api/v1/gems/asciidoctor-pdf.json — Asciidoctor releases and licences.
- https://docs.asciidoctor.org/asciidoctor/latest/html-backend/ and https://docs.asciidoctor.org/asciidoctor/latest/html-backend/default-stylesheet/ — HTML output, Google Fonts.
- https://docs.asciidoctor.org/asciidoctor/latest/html-backend/local-font-awesome/ — Font Awesome CDN.
- https://github.com/asciidoctor/asciidoctor/blob/v2.0.26/lib/asciidoctor/converter/html5.rb — CDN URLs, absence of landmarks.
- https://docs.asciidoctor.org/asciidoc/latest/sections/auto-ids/ — section IDs.
- https://docs.asciidoctor.org/asciidoctor/latest/localization-support/ — label translation, no content translation.
- https://docs.asciidoctor.org/pdf-converter/latest/ and https://docs.asciidoctor.org/pdf-converter/latest/optimize-pdf/ — Asciidoctor PDF, PDF/A via Ghostscript.
- https://github.com/asciidoctor/asciidoctor-pdf/issues/2582 and https://github.com/asciidoctor/asciidoctor-pdf/issues/2187 — no tagging, PDF/UA out of scope.
- https://registry.npmjs.org/antora, https://registry.npmjs.org/@antora%2Flunr-extension, https://registry.npmjs.org/@asciidoctor%2Fcore — Antora and Asciidoctor.js.
- https://po4a.org/, https://github.com/mquinson/po4a (README, NEWS, `po4a` POD at v0.74) — po4a formats, licence, threshold.
- https://crates.io/api/v1/crates/typst-cli and https://github.com/typst/typst/releases/tag/v0.15.1 — Typst release and binaries.
- https://typst.app/docs/reference/pdf/ — PDF versions and standards.
- https://typst.app/docs/guides/accessibility/ — accessibility guidance, PDF/UA-2 plan.
- https://typst.app/docs/reference/html/ and https://typst.app/docs/reference/bundle/ — experimental HTML and bundle.
- https://github.com/typst/typst/blob/v0.15.1/crates/typst-html/src/link.rs — ID assignment.
- https://github.com/typst/typst/issues/7006 — PDF/UA-2 tracking issue.
- https://crates.io/api/v1/crates/typst-pdf/0.15.1/dependencies and https://github.com/LaurenzV/krilla/issues/449 — krilla dependency and PDF/UA-2 gaps.
- https://typst.app/docs/reference/foundations/sys/ and https://typst.app/universe/package/linguify — build inputs and string translation.
- https://pypi.org/pypi/mkdocs/json and https://github.com/mkdocs/mkdocs (commits, issues, theme files at 1.6.1) — MkDocs status, CDN default, search worker.
- https://pypi.org/pypi/mkdocs-material/json and https://github.com/squidfunk/mkdocs-material — end of life, successor.
- https://squidfunk.github.io/mkdocs-material/setup/building-for-offline-usage/ — offline plug-in limits.
- https://pypi.org/pypi/zensical/json and https://github.com/zensical/zensical/releases/tag/v0.1.5 — Zensical release, wheels.
- https://zensical.org/docs/setup/offline/, https://zensical.org/docs/setup/fonts/, https://zensical.org/docs/setup/language/ — offline, fonts, languages.

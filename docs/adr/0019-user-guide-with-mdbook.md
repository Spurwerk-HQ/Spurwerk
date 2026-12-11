# ADR-0019 — The user guide is built with mdBook and translated with gettext

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-10.

- **Status:** Accepted on 2026-12-10 by @greluc; its statement that the theme is the one
  exception to "our own code is Rust only" superseded by ADR-0027 on 2026-12-11
- **Date:** 2026-12-10
- **Deciders:** @greluc
- **Related:** R-DOC-1 · R-DOC-2 · R-DOC-6 · R-DOC-9 · R-L10N-4 · R-NF-5 · R-UI-14 · O-12 · O-36 ·
  O-39 · O-47 · ADR-0006 · ADR-0010 · ADR-0013 · ADR-0016 · [04](../plan/04-architecture.md) §8.1,
  §12 · [05](../plan/05-roadmap.md) §2, M0a

## Context

The user guide covers every workspace (R-DOC-1), in English and German (R-L10N-4). It ships with
the app for offline use (R-NF-5), the context help links to it (R-DOC-2), and read as HTML it
conforms to WCAG 2.2 level AA as web content and to clause 9 of EN 301 549 V4.1.1 (R-DOC-9,
O-36). Every PDF the project writes is PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF (ADR-0013). A
tool outside the tool set of O-12 needs @greluc's approval, and our own code is Rust only. UI texts
are Fluent messages in language packs (ADR-0006).

Researched on 2026-12-08
([findings](https://github.com/Spurwerk-HQ/Spurwerk/blob/research/user-guide-toolchain/docs/research/user-guide-toolchain.md));
versions, licences and the open issues were read again on 2026-12-10:

- **mdBook** 0.5.4 (2026-07-06, MPL-2.0) is one Rust program that builds HTML from Markdown. Its
  default output makes no network request unless MathJax or Rust playground blocks are used, and
  its search loads its index as a script, so it should work from a file. Custom heading IDs give
  stable anchors.
- mdBook's default theme has a `main` landmark, labelled navigation and ARIA on its controls, but
  no skip link, and its sidebar toggle cannot be reached by keyboard. Four issues labelled
  accessibility are open. Its interface texts are English in the theme, its search has no German
  stemming, and it bundles the fonts Open Sans and Source Code Pro.
- **mdbook-i18n-helpers** 0.4.0 (Apache-2.0) depends on mdBook 0.5. It extracts the paragraphs
  into gettext PO files and builds one book per language; an entry that is missing or marked fuzzy
  shows the source text.
- **Sphinx** 9.2.0 (BSD-2-Clause) needs Python 3.13 or later. It has the most mature translation
  workflow and German stemming, but its search summaries are fetched, which may fail from a file.
- **Typst** 0.15.1 (Apache-2.0) has the best PDF route, but its HTML export is experimental.
- No tool writes PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF.
- Whether a system browser keeps the `#fragment` of a file URL opened from an app was not
  researched. Inside the Flatpak, the guide lies in the sandbox, where the browser of the host
  cannot read it.
- The Nu Html Checker (MIT) and axe-core 4.14.1 (MPL-2.0) check HTML for validity and for
  accessibility rules.

## Decision

1. **mdBook.** The guide is written in Markdown in `docs/user/` and built with mdBook. CI installs
   mdBook and `mdbook-i18n-helpers` from crates.io with `cargo install --locked` at pinned
   versions, verified at the source in M0. MathJax and Rust playground blocks stay off, so the
   built guide makes no network request.
2. **A narrow theme of our own.**
   - The guide's Handlebars template, CSS and JavaScript are documentation assets, not program
     code, and are the one exception to "our own code is Rust only". They hold only what differs
     from mdBook's default theme, and stay as small as they can.
   - They add what WCAG 2.2 AA needs and the default lacks, such as a skip link and a sidebar
     toggle reachable by keyboard, and the interface texts in English and German.
   - Every fix is also offered to mdBook as a pull request, and our override goes once mdBook has
     it.
   - Colours and type sizes come from the design tokens of the default theme (ADR-0010). The
     typefaces are those the app bundles, Noto Sans and Noto Sans Mono, so the guide brings no
     font of its own.
3. **Translation with gettext.**
   - English (`en-GB`) is the source. `mdbook-i18n-helpers` extracts it into a PO template, and
     German lives in `de.po`; one book is built per language.
   - Like a UI text, a new or changed English paragraph updates its German entry in the same
     commit. CI fails when an entry is missing or fuzzy.
   - PO is the guide's format only. UI texts stay Fluent messages in language packs (ADR-0006),
     and a user's language pack translates the UI, not the guide.
4. **Shipping and context help.**
   - The built guide in every bundled language is a read-only resource of the installation (04
     §8.1), so it works offline.
   - The context help is a short text in the app: a Fluent message, exposed through AccessKit like
     any UI text. Its link "More in the guide" opens the bundled page at its anchor in the system
     browser.
   - M0 checks on every platform, in the Flatpak and in the portable version that the page opens
     at its anchor. Where it does not, a new ADR decides the route there.
5. **Online as well.** Each release publishes its guide under a versioned path on the project's
   Pages site at `https://spurwerk.org/`, next to the specifications (ADR-0016 rule 4). The app
   never links there and opens only its bundled copy, so the data-flow inventory gains no
   destination.
6. **No PDF edition** until a tool writes PDF 2.0 with PDF/A-4, PDF/UA-2 and WTPDF (ADR-0013). That
   is checked together with the PDF library of the app (O-39).
7. **Checks.**
   - Every change of the guide or its theme builds both languages. CI checks them with the Nu Html
     Checker and with axe-core in a headless browser, and it checks that no page makes a network
     request and that no link or anchor is broken. A failure blocks the merge. These tools run in
     CI only, at versions verified at the source in M0.
   - Per milestone, the guide is also read with a screen reader against a checklist in the
     runbook.

## Consequences

- **The guide stays close to the stack.** It is built by one Rust program, and its Markdown lives
  next to the code it describes, so a change and its guide page land in one commit.
- **Two exceptions are recorded:** theme files beside Rust, and PO files beside Fluent.
- **The theme follows mdBook.** An mdBook update can change the default theme, so its update
  re-runs the checks, and every upstreamed fix shrinks our theme.
- **German search finds whole words only,** because mdBook's search has no German stemming.
- **Translation is strict.** The German guide is complete at every commit. A user-added language
  translates the UI only; a further guide language needs a PO file in the main repository.
- **CI needs Java and Node with a headless browser** for the checks of the guide; neither is part
  of the app.
- **There is no PDF of the guide** until a tool can write one that meets ADR-0013.
- **Readers can see the guide before installing,** on the project's site.

## Alternatives considered

- **Sphinx** — not chosen: it brings Python into the tool chain, and its search summaries may fail
  from a file. Its translation workflow and German stemming are better.
- **Typst** — rejected: its HTML export is experimental.
- **Asciidoctor** — rejected: it loads web fonts from Google by default and emits no landmarks.
- **MkDocs and Zensical** — rejected: MkDocs has had no release since 2024-08-30, and Zensical is in
  beta.
- **A Markdown tree per language** — not chosen: a difference between the languages shows only
  in review, while PO marks every changed paragraph.
- **Warning on missing German entries and blocking only releases** — not chosen: @greluc wants
  the same rule as for UI texts.
- **Theme with template and CSS only, or no theme of our own** — rejected: some fixes need
  JavaScript, and without a theme the guide misses WCAG 2.2 AA until mdBook fixes it.
- **A help viewer in the app** — not chosen: it is much code of its own (Markdown rendering, search
  and accessibility), while the system browser already is an accessible reader.
- **A PDF edition with PDF/UA-1 through Typst, as an exception to ADR-0013** — rejected: PDF/UA-1
  cannot be combined with PDF 2.0 and PDF/A-4.
- **Only manual accessibility checks** — rejected: errors would show up only at the end of a
  milestone.
- **The bundled guide only, not online** — rejected: people deciding whether to use Spurwerk
  could not read it.

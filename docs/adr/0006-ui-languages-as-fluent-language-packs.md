# ADR-0006 — UI languages as Fluent language packs, loaded at run time and installable by users

> **Doc type:** Decision record — Proposed. Last reviewed: 2026-12-09.

- **Status:** Proposed
- **Date:** 2026-12-07
- **Deciders:** @greluc
- **Related:** R-L10N-1 to R-L10N-9 · R-DOC-6 · R-SEC-2 · R-LIB-8 · O-28 · O-55 · O-57 · ADR-0001 ·
  ADR-0004 ·
  ADR-0008 · [04](../plan/04-architecture.md) §3.5, §7.6

## Context

The UI starts in English and German (R-L10N-1). @greluc asked on 2026-12-07 that further languages
can be added easily, preferably by users themselves, and that the way to do it is documented.
Model railway terms differ between countries and even regions (Weiche, Wissel, aiguillage;
German and Austrian railway terms), so users who know their terms are the best translators. A user
who adds a language has no Rust toolchain and expects to work offline (R-NF-5). Languages differ in
plurals, grammatical gender and cases, so a translation format must let the translator, not the
code, decide the grammar. A file from another user is untrusted input (R-SEC-2). Project Fluent
(`fluent-bundle` 0.16.0, Apache-2.0 OR MIT, checked on crates.io on 2026-12-07) is already the
catalogue format of R-L10N-1; it brings the CLDR plural rules through its dependency
`intl_pluralrules`, so a new language needs no code for its plurals.

## Decision

We will treat every UI language, the bundled ones included, as a **language pack** that the app
loads at run time:

1. **Source catalogue.** `en-GB` is the source: it holds every message, each with a comment that
   says where the text appears and what each variable means. `de-DE` is bundled and kept complete.
   A new or changed UI text updates both in the same commit.
2. **Pack format.** A language pack is a folder named by its BCP 47 tag (`fr-FR`, `de-AT`)
   containing Fluent files (`.ftl`, in the Fluent syntax edition that the format register of
   [04](../plan/04-architecture.md) §6.1 names: Fluent Syntax 1.0, verified on 2026-12-08,
   O-57), one per UI area as in
   `en-GB`, and a
   manifest `language.toml` with: tag, native and English name, fallback chain (default `en-GB`),
   pack version, formatting conventions (decimal separator, digit grouping, date and time
   patterns) so number and date formatting needs no code (R-L10N-3), an optional font (a file in
   the pack or the name of a system font), and optional credits the translators write. A pack holds
   no code; the only Fluent functions are those the app registers.
3. **Sources of packs.** Bundled packs ship with the app. User packs live in the data root
   (`languages/<tag>/`); the user installs, updates and removes them from a folder or a ZIP file
   they choose, or as packages from an index (R-LIB-8). A user pack with the tag of a bundled
   language overrides it message by message; a regional pack (`de-AT`) declares its parent
   (`de-DE`) as fallback and holds only what differs.
4. **Resolution.** Each message resolves along the chain user pack, bundled pack of the same tag,
   the fallback tags, `en-GB`. The UI never shows a raw message ID; the language selector shows each
   language's completeness. The language changes at run time without a restart.
5. **Stable message IDs.** Code names messages through typed constants checked against `en-GB`,
   never as free strings in view code. A message whose meaning changes gets a new ID, so every pack
   falls back to the new `en-GB` text until it is translated instead of showing a stale
   translation; a correction that keeps the meaning keeps the ID. `cargo xtask check` verifies that
   every ID used exists, no ID is unused, the bundled packs parse and are complete, and their
   variables match `en-GB`.
6. **Tools for translators, in the app** (R-L10N-7, R-L10N-8): export a template (the `en-GB`
   files with their comments and a manifest skeleton) to a folder; check a pack (Fluent syntax,
   missing and obsolete messages, variables that differ from `en-GB`) with file and line; reload a
   pack after editing without restarting.
7. **Safety and security.** A pack is untrusted input: limits on pack and file size, file count,
   message count, string length and placeable nesting; a ZIP is read with the archive limits and
   path rules of the Project file (ADR-0005); the pack loader has a fuzz target; a font is loaded
   only from an installed pack and within a size limit. A pack changes texts and formatting
   conventions and nothing else. Safety-relevant controls (emergency stop, track power) are
   recognisable by icon, shape and position, not by their text alone, so a wrong or malicious
   translation cannot disguise them.
8. **Licence.** Bundled and contributed translations are part of the project (GPL-3.0-or-later,
   CLA, ADR-0004). A translation of our catalogues adapts our texts (UrhG §§ 3, 23(1); GPL-3.0
   § 0 and § 5(c)), so a pack shared with others carries GPL-3.0-or-later; a pack made for
   one's own use needs no licence (GPL-3.0 § 2). Confirmed by @greluc on 2026-12-09 (O-55).
9. **Documentation.** The user guide has a chapter "Adding a language" (template, translate, check,
   install, share, contribute); `CONTRIBUTING.md` says how a pack becomes a bundled language
   (R-DOC-6).

## Consequences

- Anyone can add or improve a language with a text editor, without a Rust toolchain or a new
  release, and can fix a single term for their region without waiting for us.
- Fluent's selectors let each language handle plurals, gender and cases itself; the code passes
  variables and never builds sentences.
- Packs lag behind releases; per-message fallback keeps the UI usable, and the completeness figure
  shows the gap.
- The typed IDs, the `xtask` checks, the loader, the checker and the template export are work in
  M0 and M1, and every UI change needs a translator comment and the ID discipline of rule 5.
- Right-to-left and complex scripts (Arabic, Hebrew, Indic scripts) depend on egui's text layout,
  which is unverified (O-28); until it is verified, packs for those scripts may render
  incorrectly.

## Alternatives considered

- **Catalogues compiled into the binary only** — simplest, but every new language needs a Rust
  build and a release; users could not add one.
- **gettext (`.po` files)** — widespread translator tools, but the English text is the key, so a
  changed source text silently breaks translations, and grammar beyond plurals is not expressible.
- **A translation platform as the only path** — convenient for contributors and possible later,
  but an external service; adding a language must also work offline in the app (R-NF-5).
- **Machine translation in the app** — needs a network service and gives poor model railway
  terminology; contradicts the privacy gate.

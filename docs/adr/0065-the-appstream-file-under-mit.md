# ADR-0065 — The AppStream file of the Linux packages is licensed under MIT

> **Doc type:** Decision record — Accepted. Last reviewed: 2026-12-25.

- **Status:** Accepted on 2026-12-25 by @greluc; supersedes ADR-0004 rule 12 in part, for this one
  file
- **Date:** 2026-12-25
- **Deciders:** @greluc
- **Related:** O-97 · R-NF-13 · ADR-0004 · ADR-0017 · ADR-0035 · ADR-0037 ·
  [04](../plan/04-architecture.md) §12

## Context

Software centres on Linux describe an application from its AppStream file. ADR-0037 rule 4 asks for
the file in the RPM package, and the Flatpak needs it as well.

The file states two licences: that of the application, and its own in `<metadata_license>`. Software
centres and distributions merge the files of many projects into one catalogue, so AppStream 1.2 takes
only permissive licences for the file itself, among them FSFAP, MIT and CC0-1.0
([specification](https://www.freedesktop.org/software/appstream/docs/chap-Metadata.html), read on
2026-12-25). ADR-0004 rule 12 leaves everything outside the specifications and the theme template
under `GPL-3.0-or-later`.

## Decision

1. `packaging/linux/org.spurwerk.spurwerk.metainfo.xml` is licensed under `MIT`. It says so in
   `<metadata_license>` and in its SPDX lines, and the packages carry the text of the licence where
   their format asks for it.
2. The application stays under `GPL-3.0-or-later`, which the file names in `<project_license>`.
3. The exception covers this file alone. Texts that are only in the app or its guide stay under the
   GPL; what is written for the AppStream file is MIT.

## Consequences

- All four Linux packages carry the file, and software centres can show a description.
- CLA 1.1 § 9 covers the file, because it states its licence itself.
- The file names no screenshot. AppStream recommends one and Flathub requires it, so one is needed
  before a publication there (O-41).

## Alternatives considered

- **FSFAP** — the simplest choice for AppStream, but a licence that the project uses nowhere else.
- **CC0-1.0** — also a further licence for the project.
- **No file** — ADR-0037 rule 4 would stay unmet, and software centres would show no description.

# External specifications

> **Doc type:** Living spec — current. Last reviewed: 2026-12-25.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

Spurwerk owns these versioned contracts. This entire directory, including examples
and schemas, is available under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE)
at your choice. See [ADR-0004 rule 12](../adr/0004-licence-and-third-party-data.md)
and [ADR-0016](../adr/0016-one-main-repository-and-satellites.md).

| Interface | Version | Publication |
|---|---|---|
| [Project format](project/1/README.md), the `.spwk` file | container 1, every part 1 | Pre-release draft, decided in [ADR-0005](../adr/0005-project-file-zip-with-versioned-json.md). May change until release 1.0; a pre-release opens only its own files. |
| [Collection format](collection/1/README.md), the file of what the user owns | container 1, every part 1 | Pre-release draft, decided in [ADR-0023](../adr/0023-collection-as-a-container-of-json-parts.md). May change until release 1.0; a pre-release opens only its own files. |
| [Catalogue data sets](catalogue/1/README.md) as JSON | 1 | Pre-release draft, decided in [ADR-0054](../adr/0054-catalogue-as-json-data-sets-per-manufacturer.md). May change until release 1.0. |
| [Parts list](parts-list/1/README.md) as JSON and CSV | 1 | Pre-release draft, profiles decided in [ADR-0013](../adr/0013-written-formats-follow-their-standards-pdf-2-0.md). May change until release 1.0. |
| [Parts of a list from a file](listed-parts/1/README.md) and their comparison with the plan as CSV | 1 | Pre-release draft, profiles decided in [ADR-0013](../adr/0013-written-formats-follow-their-standards-pdf-2-0.md). May change until release 1.0. |
| [Theme packs](theme-pack/1/README.md) | 1 | Pre-release draft, decided in [ADR-0010](../adr/0010-themes-as-token-based-theme-packs.md). May change until release 1.0. |
| [Language packs](language-pack/1/README.md) | 1 | Pre-release draft, decided in [ADR-0006](../adr/0006-ui-languages-as-fluent-language-packs.md). May change until release 1.0. |
| [Backups](backup/1/README.md) of a user's data and Projects | 1 | Pre-release draft, decided in [ADR-0015](../adr/0015-one-data-root-and-a-clean-installation-lifecycle.md) rule 7. May change until release 1.0. |
| [Spurwerk Depot](depot/0.1.0-draft.2/README.md) | 0.1.0-draft.2 | Pre-release draft, decided under O-87. No released consumer. Corrected 2026-12-21. [ADR-0046](../adr/0046-tls-with-aws-lc-rs-and-the-platform-verifier.md) resolves O-14 and O-54. See the [publication checks](depot/0.1.0-draft.2/checks.md#compatibility-and-migration). |
| [Extension interface](extension/1.0.0-draft.1/README.md), with the Python subset for user scripts | 1.0.0-draft.1 | Pre-release draft, decided in [ADR-0059](../adr/0059-version-1-of-the-extension-interface.md). May change until release 1.0. No released consumer. |

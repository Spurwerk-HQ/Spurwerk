# External specifications

> **Doc type:** Living spec — current. Last reviewed: 2026-12-29.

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
| [Theme packs](theme-pack/2/README.md) | 2 | Flieder schema 2 with a versioned Spurwerk extension under [ADR-0074](../adr/0074-portable-theme-profiles.md). |
| [Project format](project/1/README.md), the `.spwk` file | container 1, every part 1 | Pre-release draft, decided in [ADR-0005](../adr/0005-project-file-zip-with-versioned-json.md). May change until release 1.0; a pre-release opens only its own files. |
| [Spurwerk Depot](depot/0.1.0-draft.2/README.md) | 0.1.0-draft.2 | Pre-release draft, decided under O-87. No released consumer. Corrected 2026-12-21. [ADR-0046](../adr/0046-tls-with-aws-lc-rs-and-the-platform-verifier.md) resolves O-14 and O-54. See the [publication checks](depot/0.1.0-draft.2/checks.md#compatibility-and-migration). |
| [Extension interface](extension/1.0.0-draft.1/README.md), with the Python subset for user scripts | 1.0.0-draft.1 | Pre-release draft, decided in [ADR-0059](../adr/0059-version-1-of-the-extension-interface.md). May change until release 1.0. No released consumer. |
| [Protocol record](protocol-record/1/README.md), the CSV file of the protocol monitor | 1 | Pre-release draft (R-HW-20). May change until release 1.0. |

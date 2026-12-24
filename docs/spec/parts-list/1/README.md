# The parts list

> **Doc type:** Living spec — draft of version 1. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A parts list names what the track plan of a Project needs. Spurwerk writes it as JSON for programs and
as CSV for spreadsheets; both hold the same parts in the same order. It holds no name of a user, a
computer or a folder. Until Spurwerk 1.0 the format may change without a new version.

Examples: [English CSV](examples/en-GB.csv), [German CSV](examples/de-DE.csv),
[English JSON](examples/en-GB.json), [German JSON](examples/de-DE.json).

## Parts

| JSON member | CSV column | Meaning |
|---|---|---|
| `kind` | `kind` | What the part is, see below; always there |
| `quantity` | `quantity` | How many are needed |
| `brand` | `brand` | The brand of the article |
| `number` | `number` | The article number as the brand writes it, always text |
| `name` | `name` | The name of the article in the language of the export, or in another where that is missing |
| `trackSystem` | `track system` | The track system that a joiner belongs to, named like an article |
| `trackLaidMm` | `track laid (mm)` | How much track is laid, in millimetres to three decimals |
| `source.tool` | `source tool` | The program that the data of the article belongs to |
| `source.collection` | `source collection` | What that data is called there |
| `price.unit` | `unit price` | The price of one, as a decimal number with a point; text in JSON, so that no reader rounds it |
| `price.total` | `total price` | The price of the quantity, written the same way; not there without a quantity |
| `price.currency` | `currency` | The three-letter code of the currency, as in ISO 4217 |

What is not known or does not apply is left out in JSON and empty in CSV. Flex track whose length as sold
is not known has no quantity. A joiner without a number has one that nobody knows yet, and a joiner without
a track system connects pieces that belong to no common one. Prices are those that the user keeps; a part
without one has none. An article with a source has no name: the Project only refers to such data.

| Kind | Part | Quantity |
|---|---|---|
| `track` | Track that is laid as it is sold | Pieces on the plan |
| `flex-track` | Track that is bent and cut on the layout | Lengths to buy, with the cuts planned so that rests are used |
| `track-without-article` | Track that no article is chosen for | None, only the length laid |
| `rail-joiner` | A joiner that connects two rails | One for each connected rail of a joint, counted for each track system |
| `insulated-rail-joiner` | A joiner that keeps two rails apart electrically | One for each interrupted rail of a joint, counted for each track system |

Joiners that the track of a system has built in are left out. The parts are in the order of articles by
brand and number, track without an article, joiners by the brand of their track system. A reader
has to expect further kinds in later versions.

## JSON

The file is one object in the I-JSON profile (RFC 7493), as the
[schema](../schemas/parts-list-1.json) describes it. `format` is `org.spurwerk.parts-list`,
`schemaVersion` is 1 and `language` is the BCP 47 tag of the language of the names.

## CSV

The file follows RFC 4180 in UTF-8 without a byte order mark: a header row, commas, CRLF at the end of
every record, a point as the decimal separator and quotation marks only around fields that need them. The
columns are those of the table above, in that order. Their names and the kinds are the same in every
language. The file does not name its version.

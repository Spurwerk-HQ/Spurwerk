# The parts of a list from a file

> **Doc type:** Living spec — draft of version 1. Last reviewed: 2026-12-26.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A user can open a parts list of their own beside that of the track plan. Spurwerk writes two CSV files
about it: what the list holds, and what the plan needs beside it. Neither holds a name of a user, a
computer or a folder. Until Spurwerk 1.0 the formats may change without a new version. What the plan needs
is described with the [parts list](../../parts-list/1/README.md).

Examples: a list in [English](examples/list-en-GB.csv) and [German](examples/list-de-DE.csv), a comparison
in [English](examples/comparison-en-GB.csv) and [German](examples/comparison-de-DE.csv).

## The list

| Column | Meaning |
|---|---|
| `quantity` | How many the file holds; empty where it does not say |
| `brand` | The brand as the file writes it |
| `number` | The article number as the file writes it |
| `name` | What the file calls the part, or else the name of its article in the language of the export; empty where nobody knows |

Each article is there once, with the sum of its quantities, in the order of the file.

A row of the opened file is left out if its brand, number or name begins with `=` or `@`, or with `+` or
`-` in front of more than letters, digits, spaces and the signs `.` `,` `-` `/`. A spreadsheet program
could take such a text for a formula, and it would stand in the written files as it is. So is a row whose
brand or number has more than 200 characters or whose name has more than 10,000. Characters that disguise
a text are taken out: control characters, U+2028, U+2029 and those with the Unicode property
`Bidi_Control`.

## The comparison

| Column | Meaning |
|---|---|
| `brand` | The brand of the article, as the plan names it if it needs the article |
| `number` | The article number, chosen in the same way |
| `name` | The name of the article in the plan, or else that of the list above |
| `needed` | How many the plan needs; empty where that is not known |
| `in file` | How many the file holds; empty where it does not say |
| `difference` | `in file` less `needed`, so a negative number is missing; empty where one of them is |

First come the articles that the plan needs, in the order of its parts list, and then the others of the
file. An article is found under each of its former numbers. Parts of the plan without an article number
are left out.

## CSV

Both files follow RFC 4180 in UTF-8 without a byte order mark: a header row, commas, CRLF at the end of
every record and quotation marks only around fields that need them. The names of the columns are the same
in every language. The files do not name their version.

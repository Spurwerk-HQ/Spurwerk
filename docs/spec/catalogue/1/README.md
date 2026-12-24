# The Catalogue's data sets

> **Doc type:** Living spec — draft of version 1. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A data set holds articles of one origin: their numbers, names, measures and geometry. Until Spurwerk
1.0 the format may change without a new version. The rules behind it are those of
[ADR-0054](../../../adr/0054-catalogue-as-json-data-sets-per-manufacturer.md).

Version 1 so far describes the data sets that Spurwerk writes when the user imports a file of another
program. The origins for our own data and for the user's own entries, the list of sources and the
track systems of ADR-0054 come into this version before its release.

Example: [an import](examples/imported.json), with invented articles.

## The file

A data set is one uncompressed file, an object in the I-JSON profile (RFC 7493) that matches the
[schema](../schemas/data-set-1.json). `format` is `org.spurwerk.catalogue` and `schemaVersion` is 1. A
member that the schema does not name must not occur. A file is at most 64 MiB, a text at most 10,000
characters.

The name of a member ends with its unit: `Mm` for millimetres, `Deg` for decimal degrees against the
clock, `PerMm` for a curvature, which is one divided by the radius.

The articles are in the order of brand and number, articles without a number first, and each ID occurs
once. An article has the same form as in a [Project](../../project/1/README.md), whose rules for ways
and sweeps hold here too. A measure is `known` with its value, `unknown` when no source states it, or
`inapplicable` when the article cannot have it. The geometry is what programs draw; they never compute
it from the measures.

## IDs

An imported data set and its articles have UUIDs of version 5 (RFC 9562 §5.5), so that the same source
gives the same IDs on every computer. The namespace is `01a2a642-95ed-7f99-aca3-b07aaf0b2d01`. The name
consists of these texts, each separated from the next by a tab (U+0009):

- **An article:** the program, the brand and the number. If it has no number, or if the file gives the
  number of the brand to several articles: the program, the brand, the number, which may be empty, the
  scale and the description as the program writes them.
- **A data set:** the program and the SHA-256 of the file.

## Origin

`imported` names the program, what the data is called there, its licence if the data states one, and the
SHA-256 of the file. A Project refers to an article of such a data set by the ID of the article and by
these values, and holds nothing else of it. `order` counts the imports of one Catalogue: of two data
sets with the same `tool` and `collection` the one with the greater number is the current version, and
the other is kept for the Projects that use it.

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
`inapplicable` when the article cannot have it. A `tolerance` says how far an article may differ from
the value, if a source states that; without one, 0.1 mm or 0.1° is taken for the rounding of the
source. The geometry is what programs draw; they never compute it from the measures.

## Measures and geometry

`geometryOrigin` says where the geometry comes from: `derived` from the measures as this section says,
or `stated` by a source of its own, with its `evidence` if there is any. Derived geometry starts at the
origin along the x axis. Its first endpoint is there and its places are multiples of a millionth of a
millimetre. Stated geometry agrees with every known measure within its tolerance. Its endpoints and
places are free, but its ways have the order of this table. A way starts at the first of its ends, and
"left" is seen from there.

| `kind` | Ways, in this order | Positions of derived geometry |
|---|---|---|
| `straight`, `flex` | the straight | one without a name |
| `curve` | the arc, to the left | one without a name |
| `turnout` | the straight main track; the straight `leadMm` and then the arc | `straight`, `diverging` |
| `curvedTurnout` | the outer track: the straight `leadMm` and then its arc; the inner track, an arc from the points on | `outer`, `inner` |
| `crossing` | the main track; the track that crosses it at the middle of both | one without a name |
| `singleSlip`, `doubleSlip` | both straights, the second turned to the left about the middle; the curve from the first to the second; with a double slip the curve from the second to the first. Each curve touches both straights at the same distance from the middle | `crossing` with both straights, `slip` with the curves |
| `turntable` | the bridge in each place, each turned by `divisionDeg` from the one before about the middle, for half a circle | `1`, `2` and so on |
| `transferTable` | the bridge at each track, each `spacingMm` to the left of the one before | `1`, `2` and so on |
| `other` | any | derived geometry is not possible |

A turntable or transfer table has at most 360 places, and `divisionDeg` divides half a circle without
rest.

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

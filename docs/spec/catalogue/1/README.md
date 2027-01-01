# The Catalogue's data sets

> **Doc type:** Living spec — draft of version 1. Last reviewed: 2026-12-26.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A data set holds articles of one origin: their numbers, names, measures and geometry. Until Spurwerk
1.0 the format may change without a new version. The rules behind it are those of
[ADR-0054](../../../adr/0054-catalogue-as-json-data-sets-per-manufacturer.md).

Version 1 describes the data sets of the article database, which come with Spurwerk, and those that
Spurwerk writes when the user imports a file of another program. The origin for the user's own entries
comes into this version before its release.

Examples, with invented articles: [a data set of the database](examples/published.json) and
[an import](examples/imported.json).

## The file

A data set is one uncompressed file, an object in the I-JSON profile (RFC 7493) that matches the
[schema](../schemas/data-set-1.json). `format` is `org.spurwerk.catalogue` and `schemaVersion` is 1. A
member that the schema does not name must not occur. A file is at most 64 MiB, a text at most 10,000
characters. A shape has at most 1,000 endpoints, 1,000 positions, 1,000 ways in all positions together
and 10,000 curves in all ways together.

The name of a member ends with its unit: `Mm` for millimetres, `Deg` for decimal degrees against the
clock, `PerMm` for a curvature, which is one divided by the radius. A coordinate or length is at most
10,000,000 mm from zero, as are the length of a curve and that of a way, and a gauge is between 1 mm and
2,000 mm.

A text holds no control characters except tabs and line breaks, none of the separators U+2028 and U+2029
and no character with the Unicode property `Bidi_Control`.

The articles are in the order of brand and number, articles without a number first, and each ID occurs
once. Track systems are in the order of their IDs and sources in that of their keys. An article has the same form as in a [Project](../../project/1/README.md), whose rules for ways
and sweeps hold here too. A measure is `known` with its value, `unknown` when no source states it, or
`inapplicable` when the article cannot have it. A `tolerance` says how far an article may differ from
the value, if a source states that; without one, 0.1 mm or 0.1° is taken for the rounding of the
source. The geometry is what programs draw; they never compute it from the measures.

`replacedBy` names the article of the same data set that took the place of this one.

## Sources and evidence

`sources` lists what the values rest on. A source has a `key` that occurs once in the data set, a
`kind`, a `title`, and an `edition` and a web `address` if there are any.

| `kind` | The source |
|---|---|
| `manufacturer` | Data that the maker gave with its consent |
| `product`, `packaging` | The product or its packaging |
| `instructions` | The instructions of the product |
| `productPage` | The page of the product on the maker's website |
| `rangeOverview` | A geometry brochure, track-plan book or catalogue of the maker |
| `measurement` | A measurement of the product by a contributor |
| `derived` | Other values of the same article |

The `evidence` of a value names the key of its source, the day on which the value was last compared
with it, and whether it is `provisional` or `confirmed`. Every source that a value names is in the list.
In a data set of the database every known value has its evidence; elsewhere it may be missing.

## Track systems

`trackSystems` lists the systems of the data set: brand, names, scale, gauge, rail height, length and
spacing of the sleepers, the conductors, the distance between parallel tracks and the numbers under
which the brand sells its rail joiners, plain and insulated, each value in the form of a measure. A
number is `inapplicable` where the track needs no such part, because it is built into the track. An article names the systems it belongs to by their IDs, all of which are in the
list. An import has no track systems.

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

`published` is a data set of the article database. It holds the articles of one company under all its
brands. `company` names that company, `licence` is the SPDX expression of the data, and `rangeChecked`
is the day on which the data set was last compared with the whole range of the company. No two of its
articles have the same current number of a brand. A name of an article or a track system is given in
`de` and `en`. IDs are UUIDs of version 4. The file is written with two spaces per level, one member per
line, the members of every object in alphabetical order and a line feed at the end, so that a changed
value changes one line.

`imported` names the program, what the data is called there, its licence if the data states one, and the
SHA-256 of the file. A Project refers to an article of such a data set by the ID of the article and by
these values, and holds nothing else of it. `order` counts the imports of one Catalogue: of two data
sets with the same `tool` and `collection` the one with the greater number is the current version, and
the other is kept for the Projects that use it.

## The tool for the article database

`spurwerk-articles`, built from the crate `article-tool`, uses the code that the program uses.

- `spurwerk-articles derive <file>...` computes the geometry of every article that states none of its
  own and writes the file in the form above. Such an article may leave out `geometry` and
  `geometryOrigin` until then. Where the measures do not fix the geometry, it writes nothing and names
  the article, which then needs a source of its own for its geometry.
- `spurwerk-articles check <file>...` refuses a data set that breaks a rule of this page and names the
  article and the field.

Both end with 0 when nothing is wrong, with 1 after a problem and with 2 when the arguments are wrong.
They read no other files and use no network.

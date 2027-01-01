# The Project format

> **Doc type:** Living spec — draft of container version 1. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A Project holds one model railway layout. Its file has the extension `.spwk`. This text and the
schemas describe the file completely, so that another program can read and write it. The words
"must" and "must not" are requirements.

Until Spurwerk 1.0 the format may change without a new version, and a pre-release opens only files
that the same pre-release wrote.

## Overview

The file is a ZIP archive with these entries, in this order:

| Entry | Content | Schema |
|---|---|---|
| `manifest.json` | What the file holds, as plain JSON | [manifest](../schemas/manifest-1.json) |
| `project.json.zst` | The settings of the Project | [project](../schemas/project-1.json) |
| `articles.json.zst` | The articles that the Project uses | [articles](../schemas/articles-1.json) |
| `track.json.zst` | The track plan | [track](../schemas/track-1.json) |
| `ext/<package>.json.zst` | The data of an extension, any number of them | The extension's own |

`unzip` and then `zstd -d` make every part readable.

## The archive

The archive follows APPNOTE.TXT 6.3.11, with these rules:

- The entries lie one after the other from the first byte of the file, then the central directory
  with the same order, then the end record. There is nothing before, between or after them.
- Every entry is stored (method 0) and is not encrypted.
- The version needed and the version made by are 2.0 (`20`). The general purpose flags are bit 11
  alone, also for a name of ASCII letters. The internal and external attributes are 0.
- The date is 1980-01-01 and the time 00:00.
- There is no data descriptor, no extra field, no comment and one disk. ZIP64 records do not occur,
  because the limits below lie under the sizes that need them.
- A name is UTF-8, unique and relative, with `/` between its segments. No segment is empty, `.` or
  `..`, and no name holds a control character, `\` or `:`.

Two files with the same content therefore have the same bytes.

## The manifest

`manifest.json` must be the first entry. The member `format` with the value `org.spurwerk.project`
must be its first member, with no white space before it. The file then has `PK\x03\x04` at byte 0,
`manifest.json` at byte 30 and `{"format":"org.spurwerk.project"` at byte 43, which tells a Project
from other archives. A reader must not depend on the order of any members.

`parts` lists every other entry in its order. The name of a part is the name of its entry without
`.json.zst`. A part of the core has one of the names above; a part of an extension is named `ext/`
and the ID of its package. A file with an entry that the manifest does not name, or without an
entry that it names, must be refused.

`containerVersion` is the version of the archive and the manifest, `schemaVersion` that of each
part. A change that a reader of the older version would misread raises the number.

## The parts

Each part is exactly one Zstandard frame (RFC 8878). The frame declares the size of its content and
carries the checksum. It has no dictionary, its window is at most 8 MB (2^23 bytes), and nothing
follows it.

The content is JSON in the I-JSON profile (RFC 7493) that matches the schema of the part. The
schemas follow JSON Schema 2020-12. A member that a schema does not name must not occur.

Lengths are in millimetres and angles in radians against the clock. The plan has x to the right and
y up. Numbers are IEEE 754 double precision; a writer must write enough digits to give the same
number back.

Beyond the schemas these rules hold:

- **IDs.** Layers and pieces share one range of IDs, and each ID occurs once.
- **Layers.** Every piece names a layer that exists.
- **Articles.** An article that a piece uses is listed in `articles`, each article once. An
  `embedded` article is a copy that no later change of a catalogue reaches. A `referenced` article
  belongs to third-party data: the file holds what names it and nothing of its data. Of a `lost`
  article a damaged file kept only the ID.
- **Shapes.** A piece with an `article` alone has the shape of that article; if the file does not
  embed it, the piece has no shape until the reader finds the article. A piece with a `geometry`
  has that shape: it is free track, or with an `article` flex track.
- **Ways.** The curves of a way follow each other: each starts where the one before ends, in the
  same direction. An endpoint looks away from the track. A way that starts or ends at an endpoint
  lies there with its end; an end at no endpoint is a buffer stop.
- **Sweeps.** The curvature of a `sweep` changes evenly from its first to its second value. The turn
  of the curve is its length times the mean of the two.
- **Placement.** A shape is mirrored at its x axis if `mirrored`, then turned about its origin, then
  moved.
- **Connections.** An endpoint is part of at most one connection.

## Limits

A reader refuses a file beyond these limits, and a writer must not write one:

| What | Limit |
|---|---|
| The file | 256 MiB |
| Entries | 1,024 |
| The name of an entry | 255 bytes |
| The manifest | 1 MiB |
| A part, decompressed | 64 MiB |
| All parts, decompressed | 128 MiB |
| A text | 10,000 characters |
| The endpoints and the positions of a shape | 1,000 each |
| The ways of a shape in all positions together | 1,000 |
| The curves of all ways of a shape together | 10,000 |
| The title of a Project | 200 characters |
| A coordinate or a length in a part | 10,000,000 mm from zero |
| The length of a curve, and of a way | above 0.0000001 mm and at most 10,000,000 mm |
| A gauge | 1 mm to 2,000 mm |

The limit of a coordinate holds for the numbers in the file: the points of a shape about its own origin,
and `at` of the placement that lays it. A curve whose points lie within it but whose length does not is
refused too.

The title is one line without control characters, the separators U+2028 and U+2029 and the characters
with the Unicode property `Bidi_Control`, which change the direction of the text around them. A part
with another title is damaged.

## Damaged and newer files

- A part is damaged when its CRC-32, its checksum or its schema is wrong. The other parts stay
  readable. A reader must not write over a file with a damaged part of the core.
- A file with a newer `containerVersion` or a newer `schemaVersion` of a part may be read as far as
  it matches the schemas known, but not written over.
- A program must keep a part of an extension as it is, frame included, whether it knows the
  extension or not. A damaged one keeps the CRC-32 that its entry names, so that the damage stays
  visible in every later file.

## Examples

Each folder holds the entries of one file as readable JSON:

- [`empty`](examples/empty/manifest.json): a new Project;
- [`small-layout`](examples/small-layout/manifest.json): every kind of piece and article. All
  articles in it are invented.

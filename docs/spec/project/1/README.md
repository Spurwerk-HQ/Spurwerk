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
| `attachments/<sha256>.<extension>` | The files that belong to notes, any number of them | None |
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

`parts` lists the entries with JSON in their order. The name of a part is the name of its entry without
`.json.zst`. A part of the core has one of the names above; a part of an extension is named `ext/`
and the ID of its package. A file with an entry that the manifest does not name, or without an
entry that it names, must be refused.

`attachments` lists the files that belong to notes in the order of their entries, which follow the
parts of the core, before those of extensions. Each has the name of its entry, its media type and
its size in bytes.

`containerVersion` is the version of the archive and the manifest, `schemaVersion` that of each
part. A change that a reader of the older version would misread raises the number.

## The parts

Each part is exactly one Zstandard frame (RFC 8878). The frame declares the size of its content and
carries the checksum. It has no dictionary, its window is at most 8 MB (2^23 bytes), and nothing
follows it.

The content is JSON in the I-JSON profile (RFC 7493) that matches the schema of the part. The
schemas follow JSON Schema 2020-12. A member that a schema does not name must not occur.

The name of a member ends with its unit: `Mm` for millimetres, `Deg` for decimal degrees against the
clock, `PerMm` for a curvature, which is one divided by the radius. The plan has x to the right and
y up. Numbers are IEEE 754 double precision; a writer must write enough digits to give the same
number back.

Beyond the schemas these rules hold:

- **IDs.** Layers, pieces and drawing objects share one range of IDs, and each ID occurs once.
- **Layers.** Every piece and every drawing object names a layer that exists.
- **Articles.** An article that a piece uses is listed in `articles`, each article once. An
  `embedded` article is a copy that no later change of a catalogue reaches; its `sources` are those
  that its values name, in the form of a [Catalogue data set](../../catalogue/1/README.md). A `referenced` article
  belongs to third-party data: the file holds what names it and nothing of its data. Of a `lost`
  article a damaged file kept only the ID.
- **Shapes.** A piece with an `article` alone has the shape of that article; if the file does not
  embed it, the piece has no shape until the reader finds the article. A piece with a `geometry`
  has that shape: it is free track, or with an `article` flex track. With `cut` it is a part that was cut from
  an article that is no flex track. Free track may have several ways, each in the `positions` that
  open it, like a turnout. `importedAs` occurs on free track only: it keeps what the file of
  another program says about a piece that no article matches, and `geometry` is then the shape in
  that file. A program must not make a catalogue entry of it.
- **Ways.** The curves of a way follow each other: each starts where the one before ends, in the
  same direction. An endpoint looks away from the track. A way that starts or ends at an endpoint
  lies there with its end; an end at no endpoint is a buffer stop.
- **Sweeps.** The curvature of a `sweep` changes evenly from its first to its second value. The turn
  of the curve is its length times the mean of the two, in radians.
- **Placement.** A shape is mirrored at its x axis if `mirrored`, then turned about its origin, then
  moved.
- **Heights.** `heights` holds the heights that the user or an imported file set, for endpoints that
  the shape of the piece has. A program works the others out: between two set heights the track rises
  evenly, a joint where it branches gets the mean of its neighbours weighted by the inverse of their
  distances, and a branch without a set height is level. Two joined endpoints whose heights are both
  set and differ are a step in the track.
- **Bed.** `bed` says whether a piece is `hidden`, whether it lies on `roadbed` or on a `bridge`, and
  whether its sleepers are covered.
- **Connections.** An endpoint is part of at most one connection. `insulated` names the rails that the
  joint interrupts, `left`, `right` or `both`, as seen from the first of its `ends` looking away from
  that piece.
- **Drawing objects.** Every size is above 0, and the two ends of a line or
  dimension line lie apart. A dimension line shows the distance of its ends, which the file does not
  repeat. Its `anchors` name for each end the place on a piece in the file that the end follows: the
  endpoint of a piece, or a point about its origin. A program that moves the piece moves the end with
  it, and one that does not leaves the end where `endsMm` puts it. The `link` of a note is the address of a web page: it starts with `https://` or
  `http://`, names a host without a user name, has at most 2,048 bytes and holds no white space,
  control characters, quotation marks, angle or curly brackets, backslash, caret, vertical bar or
  grave accent. A reader never opens it unasked.
- **Markers.** A `marker` keeps the place of an object that the file of another program names without
  its shape, such as a building; `importedAs` holds that name. It has no size, and a reader shows a symbol
  of its own there.
- **Groups.** A `group` is one object made of several `figures`, such as an imported building, whose
  `importedAs` holds what the file of another program calls it. No figure is itself a group, a note or a
  marker, and a dimension line among them has no `anchors`.
- **Purposes.** The `purpose` says what a drawing object or a figure stands for; without it, it only
  explains the plan. Benchwork is a line, and its timber has a width and a height above 0. Table edges
  and buildings are lines, rectangles, ellipses, paths or groups.
- **Paths and looks.** The curves of a `path` follow each other: each starts where the one before ends,
  within 0.001 mm, and corners are allowed. Where the last ends at the start of the first, the path is
  closed. Without a `look` a drawing object has the colour of its layer and a thin, solid line. Only
  rectangles, ellipses and closed paths have an area that can be filled. A reader may change a colour
  on display to keep it legible, but writes it as it was.

## Attachments

An attachment is the file itself, stored as it is, without a frame of its own. Its entry is named by
the SHA-256 of its content in lower-case hexadecimal digits and the extension of its media type:

| Media type | Extension |
|---|---|
| `image/jpeg` | `jpg` |
| `image/png` | `png` |
| `application/pdf` | `pdf` |
| `text/plain` | `txt` |
| `application/vnd.openxmlformats-officedocument.wordprocessingml.document` | `docx` |
| `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet` | `xlsx` |
| `application/vnd.oasis.opendocument.text` | `odt` |
| `application/vnd.oasis.opendocument.spreadsheet` | `ods` |
| `application/octet-stream`, any other file | `bin` |

- The `files` of a note name attachments by their SHA-256, each with the title that the user gave it.
  The name that the file had on the user's computer is not in the Project. A writer leaves out an
  attachment that no note names.
- An image has at most 100 million pixels and carries no metadata but its orientation and its colour
  profile: a writer takes out Exif, XMP and IPTC data, comments and text chunks, without encoding
  the image again. The orientation is an Exif block with that tag alone.
- The `alternative` of a file says for an image what a person reads who does not see it, or that the
  image is decorative. Without it nothing is said yet.
- Any other file holds what its author left in it. A reader never opens or runs one unasked.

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
| An attachment | 50 MiB |
| All attachments | 900 and 200 MiB together |
| The files of a note | 100 |
| The figures of a group, the curves of a path | 10,000 |
| The endpoints and the positions of a shape | 1,000 each |
| The ways of a shape in all positions together | 1,000 |
| The curves of all ways of a shape together | 10,000 |
| The curves of the shapes of all pieces together | 500,000 |
| The parts of all drawing objects together | 500,000 |
| Layers | 1,000 |
| The title of a file | 200 characters |
| A text | 10,000 characters |
| The title of a Project | 200 characters |
| A coordinate or a length in a part | 10,000,000 mm from zero |
| The length of a curve, and of a way | above 0.0000001 mm and at most 10,000,000 mm |
| A gauge | 1 mm to 2,000 mm |
| The distance of the dots of the grid | 1 mm to 1,000 mm |

Each piece counts with every curve of its shape, also a piece whose shape is that of an embedded
article. Of a drawing object every figure of a group is a part, a path counts with each of its curves, and
anything else is one part.

The limit of a coordinate holds for the numbers in the file: the points of a shape about its own origin,
and `atMm` of the placement that lays it. A curve whose points lie within it but whose length does not is
refused too.

A writer should not add an attachment beyond 900 of them or 200 MiB together, so that the parts keep
their room.

A text holds no control characters except tabs and line breaks (U+0009, U+000A, U+000D), none of the
separators U+2028 and U+2029 and no character with the Unicode property `Bidi_Control`, which change the
direction of the text around them. The title of a Project and that of a file are one line as well, without
tabs and line breaks. A part with another text is damaged.

## Damaged and newer files

- A part is damaged when its CRC-32, its checksum or its schema is wrong. The other parts stay
  readable. A reader must not write over a file with a damaged part of the core.
- An attachment is damaged when its CRC-32 or its SHA-256 is wrong, or when it is an image that cannot
  be read, has too many pixels or carries metadata that a writer has to take out. A reader does not
  take them out itself, because notes name the image by the SHA-256 of its content. The rest of the
  file stays readable.
- A part in an earlier `schemaVersion` is converted when it is read, and written in the present one.
- A file with a newer `containerVersion` or a newer `schemaVersion` of a part may be read as far as
  it matches the schemas known, but not written over.
- A program must keep a part of an extension as it is, frame included, whether it knows the
  extension or not. A damaged one keeps the CRC-32 that its entry names, so that the damage stays
  visible in every later file.

## Examples

Each folder holds the entries of one file as readable JSON:

- [`empty`](examples/empty/manifest.json): a new Project;
- [`small-layout`](examples/small-layout/manifest.json): every kind of piece, drawing object and article. All
  articles in it are invented.

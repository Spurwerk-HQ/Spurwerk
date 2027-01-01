# The Collection format

> **Doc type:** Living spec — draft of container version 1. Last reviewed: 2026-12-25.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A Collection holds what the user owns, whatever Project uses it. There is one in each data root of
Spurwerk, in the file `collection/collection.zip`. This text and the schemas describe the file
completely, so that another program can read and write it. The words "must" and "must not" are
requirements.

Until Spurwerk 1.0 the format may change without a new version, and a pre-release opens only files
that the same pre-release wrote.

## Overview

The file is a ZIP archive with these entries, in this order:

| Entry | Content | Schema |
|---|---|---|
| `manifest.json` | What the file holds, as plain JSON | [manifest](../schemas/manifest-1.json) |
| `vehicles.json.zst` | The vehicles | [vehicles](../schemas/vehicles-1.json) |
| `ext/<package>.json.zst` | The data of an extension, any number of them | The extension's own |

`unzip` and then `zstd -d` make every part readable.

## The archive

The archive keeps the rules of [the archive of a Project](../../project/1/README.md#the-archive),
so two files with the same content have the same bytes.

## The manifest

`manifest.json` must be the first entry. The member `format` with the value
`org.spurwerk.collection` must be its first member, with no white space before it. The file then has
`PK\x03\x04` at byte 0, `manifest.json` at byte 30 and `{"format":"org.spurwerk.collection"` at byte
43, which tells a Collection from other archives. A reader must not depend on the order of any
members.

`parts` lists the other entries in their order. The name of a part is the name of its entry without
`.json.zst`. A part of the core has the name above; a part of an extension is named `ext/` and the ID
of its package. A file with an entry that the manifest does not name, or without an entry that it
names, must be refused.

`containerVersion` is the version of the archive and the manifest, `schemaVersion` that of each
part. A change that a reader of the older version would misread raises the number.

## The parts

Each part is one Zstandard frame with JSON as
[the parts of a Project](../../project/1/README.md#the-parts) are, and matches its schema. A member
that a schema does not name must not occur. A member whose name ends with `Mm` is a length of the
model in millimetres.

Beyond the schemas these rules hold:

- **IDs.** Each ID occurs once, and none is above `lastId`. Other files name a vehicle by its ID, so a
  writer that adds one must give it an ID above `lastId` and raise `lastId`. An ID is never given
  again, also when its vehicle is gone.
- **Names.** At least one of `manufacturer`, `articleNumber`, `name`, `railwayCompany` and
  `roadNumber` is there and not blank.
- **Texts.** These five have one line. They hold no control characters, none of the separators U+2028 and
  U+2029 and no character with the Unicode property `Bidi_Control`. The same holds for `note`, which may
  have line breaks and tabs.
  A reader may leave out white space at both ends of a text.
- **Sizes.** `lengthOverBuffersMm` and `lengthOverCouplingsMm` do not depend on each other: the first is
  the length of the vehicle itself, the second what it takes up in a train. A size that is left out
  is not known.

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
| Vehicles | 10,000 |
| A text of one line | 200 characters |
| A note | 10,000 characters |
| A size | 10,000 mm |

## Damaged and newer files

- A part is damaged when its CRC-32, its checksum or its schema is wrong, or when it breaks a rule
  above. A reader must not write over a file with a damaged part unless the user asks for it and an
  unchanged copy of the file is kept.
- A part in an earlier `schemaVersion` is converted when it is read, and written in the present one.
- A file with a newer `containerVersion` or a newer `schemaVersion` of a part may be read as far as
  it matches the schemas known, but not written over.
- A program must keep a part of an extension as it is, frame included, whether it knows the
  extension or not.

## Examples

Each folder holds the entries of one file as readable JSON:

- [`empty`](examples/empty/manifest.json): a Collection without vehicles;
- [`several-vehicles`](examples/several-vehicles/manifest.json): a vehicle of which everything is known
  and one with nothing but its number. Both are invented.

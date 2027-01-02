# Backups

> **Doc type:** Living spec — draft of version 1. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A backup holds chosen parts of the data that Spurwerk keeps for a user, and chosen Projects. Until
Spurwerk 1.0 the format may change without a new version. The rules behind it are those of
[ADR-0015](../../../adr/0015-one-data-root-and-a-clean-installation-lifecycle.md) rule 7.

Schema: [`manifest-1.json`](schemas/manifest-1.json). Example:
[a manifest](examples/manifest.json).

## The archive

A backup is a ZIP file. Its entries are stored or compressed with Deflate and not encrypted:

| Entry | Content |
|---|---|
| `manifest.json` | What the backup holds, required |
| `parts/<part>/<path>` | A file of a part |
| `projects/<name>` | The file of a Project |

Every entry apart from the manifest is named in the manifest, and every file named there is an entry.
Entries of folders are left out, and no two entries have the same name. The archive is in the 32-bit
form of ZIP, on one disk, and ends with the end record of its directory, which lies right behind the
directory.

| Limit | Value |
|---|---|
| A file | 256 MiB |
| All files together | 4,000,000,000 bytes |
| The directory of the archive | 4,096 bytes for each file that is allowed |
| Number of files, without the manifest | 10,000, checked before the directory is read |
| The manifest | 16 MiB |
| Folders in the path of a file | Together with the file at most 4 names |

Names have to work on every platform. They hold no control characters and none of
`\ : * ? " < > |`, do not end in a space or a full stop, are not `.` or `..` and are not the name of
a device of Windows such as `con`. Nor do they hold a break of a line or a mark that changes the
direction of text (`Bidi_Control` in Unicode), so that each shows what it is. Two names in one backup
differ in more than their capitals. The name of a Project also ends in `.spwk`, in any case, and has
something before that but no full stop at its beginning, so that nothing among the restored files is
run or obeyed by a system. Spurwerk leaves files with other names out and tells the user which.

## The manifest

Texts for people hold no control characters, no breaks of a line and no marks that change the
direction of text (`Bidi_Control` in Unicode).

The manifest is JSON in the I-JSON profile (RFC 7493). An unknown key is an error. `format` and
`schemaVersion` keep their meaning in every version, so that a program can say that a backup is newer
than itself.

| Key | Value |
|---|---|
| `format` | `org.spurwerk.backup` |
| `schemaVersion` | The version of this format, 1 |
| `applicationVersion` | The version of the program that wrote the backup, for people: one line of at most 64 characters |
| `created` | When it was written, in whole seconds since 1970-01-01T00:00:00Z |
| `parts` | The parts, each with `id`, the `schemaVersion` of its files and its `files` |
| `projects` | The Projects, each with the `name` of its file and the `folder` that it came from: one line of at most 4,096 characters, or nothing |

A file of a part has a `path` below the folder of the part, with `/` between names. Files and Projects
have a `content` with the `size` in bytes and the `sha256` as 64 lower-case hexadecimal digits.

| Part | Content |
|---|---|
| `settings` | The settings |
| `collection` | [The Collection](../../collection/1/README.md) as the user last saved it; its `schemaVersion` is 1 plus the number of changes to the version of its archive and of its parts |
| `catalogue` | The articles that the user imported or entered |
| `prices` | The prices of the user |
| `languages` | The language packs that the user installed, [each in a folder](../../language-pack/1/README.md) |
| `themes` | The themes that the user installed, [each in a folder](../../theme-pack/2/README.md) |

Further parts can follow in this version. A program passes over a part that it does not know.

## What a backup never holds

Passwords, keys and pairing tokens, the list of data folders that the user chose by hand, earlier
versions of Projects, logs and caches. It does hold personal data: the folders of the Projects, and
whatever the settings name, such as computers in the user's network. A program says so before it
writes one.

## What a program does with it

A program reads the whole backup and compares every size and checksum before it changes anything. A
backup with an error is refused as a whole, and so is one in which a part has a newer schema than the
program knows. An older schema is read as that of an older installation.

Names and folders in a backup are data, never places to write to: the program chooses where the
files of a part belong, and the user where Projects go. `folder` is only shown.

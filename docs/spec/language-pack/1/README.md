# Language packs

> **Doc type:** Living spec — draft of version 1. Last reviewed: 2027-01-02.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

A language pack gives Spurwerk the texts of a language and its way of writing numbers and dates. It
holds data only, no code. Until Spurwerk 1.0 the format may change without a new version. The rules
behind it are those of [ADR-0006](../../../adr/0006-ui-languages-as-fluent-language-packs.md).

Example: [a pack that changes one text](examples/de-AT/language.toml).

## The pack

A pack is a folder, or a ZIP file that holds the same files at its top or in one folder. Files with
other endings than these are left alone:

| File | Content |
|---|---|
| `language.toml` | The manifest, required: UTF-8 text in TOML 1.0, at most 512 KiB |
| `.ftl`, at most 64 files | The texts, UTF-8 in Fluent Syntax 1.0, at most 512 KiB each |
| `.ttf` and `.otf` | The font that the manifest names, at most 32 MiB |
| `.txt` and `.md`, at most 1 MiB each | Licences and notes for people |

All files together have at most 48 MiB. A ZIP file has at most 64 MiB and 1,024 entries, which are
stored or compressed with Deflate, not encrypted, and hold plain relative names that differ in more
than their capitals. The name of a file of the pack works on every platform and holds no control
character and no mark that changes the direction of text. The folder of an installed language has the
name of its tag. The program reads the installed languages in the order of their names, in all at most
16 MiB of texts, licences and notes and 256 MiB of fonts.

## The manifest

An unknown key is an error.

| Key | Value |
|---|---|
| `schema` | The version of this format, 1; may be missing |
| `tag` | The BCP 47 tag, such as `de-AT`, of at most 64 characters |
| `native-name`, `english-name` | The name of the language in itself and in English, 1 to 64 characters each |
| `fallback` | The tags of at most 8 languages that give the texts this one lacks, the nearest first; may be missing. `en-GB` ends every chain by itself |
| `version` | The version of the translation, for people, at most 64 characters |
| `licence` | An SPDX licence expression of at most 256 characters, which names the licence of a font in the pack too |
| Table `formats` | How the language writes numbers and dates, see below |
| Table `font` | May be missing, see below |

Each text is one line without control characters and marks that change the direction of text. The
tables and arrays lie at most 64 deep in one another.

## Numbers and dates

Every number and date has to be read as it was written, so the table `formats` allows only these:

| Key | Value |
|---|---|
| `decimal-separator` | A full stop, a comma or U+066B |
| `group-separator` | Between groups of three digits: a full stop, a comma, an apostrophe, U+2019, U+066C, a space, U+00A0, U+2009 or U+202F, but not the decimal separator; empty for none |
| `date` | At most 32 characters with `yyyy`, `MM` and `dd` once each for year, month and day, and no other digit |

## The font

The table `font` is for characters that Noto Sans lacks. It has one of two forms:

- `system` names a font family of the computer. Where the computer does not have it, the check says so
  and the missing characters show as boxes.
- `file` names a font in the pack, and `licence-file` the file with its licence, which has to allow
  passing the font on. A font that cannot be drawn with, or a missing file, refuses the pack. So does
  a font whose glyphs reach more than 16 font sizes from their origin or take longer than 5 seconds
  to look through.

Spurwerk draws with this font only what its own fonts lack, and only on the screen. It draws the
outlines as they are and runs none of the programs in the font that change them for small sizes.

## The texts

The IDs of the messages, what each is for and which variables it has are in the template that
Spurwerk writes. A pack may hold any part of them. All files together hold at most 20,000 messages and
terms, repeated ones included, each of at most 8 KiB, whose placeables and calls lie at most 16 levels
deep.

For each message, Spurwerk looks into the user's pack, the bundled pack with the same tag, the
fallback languages and `en-GB`, in this order. A pack with an error is refused as a whole. One with
text that runs from right to left is accepted with a warning, because Spurwerk cannot show it in the
right order yet. A message takes at most 16 KiB together with everything it refers to, which counts at
every reference. An expansion above that limit or a reference cycle rejects the pack.
Spurwerk reports the source file, line and cause and keeps the active catalogue. A missing
reference, a blank result, a formatted text longer than 64 KiB or a formatting failure at
run time counts as a missing message.

The check of a language lists the first 1,000 errors or the first 1,000 notes and says when there are
more.

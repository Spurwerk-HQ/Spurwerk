# Add a language {#add-a-language}

A language is a folder with text files, which you can translate with any text editor. A text that you
leave out appears in another language, so you can begin small.

## Begin with the template {#template}

1. Choose *File > Themes and languages*, then *Language template*, and a folder. Spurwerk makes the
   folder `my-language` in it, which you can rename.
2. Open `language.toml`. Enter the tag of the language, such as `fr-FR`, its names and how it writes
   numbers and dates.
3. Translate the files that end with `.ftl`. The comment above each text says where it appears.

Leave the name before the `=` as it is, and keep what stands in braces, such as `{ $count }`: Spurwerk
puts a value there. If the form of a word depends on a number, write one text for each form:

```text
pieces = { $count ->
    [one] { $count } piece
   *[other] { $count } pieces
}
```

## Change only a few texts {#single}

To change single words of a language that is there, give your folder the same tag and keep only the
texts you change. For a regional language, such as Austrian German with the tag `de-AT`, name `de-DE`
under `fallback` and translate only what differs.

## Use another script {#font}

The fonts of Spurwerk have the Latin, Greek and Cyrillic scripts. For another one, name a font in
`language.toml`: one that the computer has, or a file that you put into the folder together with its
licence. The licence has to allow you to pass the font on.

## Check and install it {#check}

1. Choose *File > Themes and languages*, then *Install*, and choose your `language.toml`.
2. Spurwerk lists what it found, with file and line: errors, texts that are missing and values in braces
   that differ from the English text.
3. Choose *Install*, then the language in the settings.

After that, change the files in the folder `languages` of your [data folder](data.md#content) and choose
*Read again* in *File > Themes and languages*. If a file has an error, Spurwerk keeps the texts from
before and shows the reason in the list.

## Share it {#share}

Pack the folder into a ZIP file and give that to others. They choose it under *File > Themes and
languages*, then *Install*. A translation of the texts of Spurwerk that you share stays under their
licence, the GPL 3.0 or later: keep `licence = "GPL-3.0-or-later"` in `language.toml`.

## Bring it into Spurwerk {#contribute}

A language can become a part of Spurwerk, so that everyone has it without installing it.

1. Write an issue in the [project on GitHub](https://github.com/Spurwerk-HQ/Spurwerk/issues) that names
   the language. Someone may be working on it already.
2. Sign the contributor agreement once. It lets the project use your translation, which stays yours.
3. Send the folder as a pull request.

Each step is described in
[Contributing](https://github.com/Spurwerk-HQ/Spurwerk/blob/main/CONTRIBUTING.md#translations).

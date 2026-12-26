# Languages

## Choose language, theme and scale {#choose}

1. Open the settings with *File > Settings*. On Linux, they are called *Preferences*.
2. Choose the language on the page *General*, and the theme or the scale on the page *Appearance*.

A change takes effect at once and is kept for the next start.

- **Language:** English and German come with the program. Every language is listed in itself, with
  the share of the texts that it has. A text that is missing appears in English.
- **Follow the look of the system:** light or dark and high contrast change with the settings of
  Windows or of your Linux desktop. You choose which theme stands for light and which for dark. With
  a contrast theme of Windows, Spurwerk uses its colours. On macOS, choose the theme yourself for now.
- **Theme:** the colours of the program. *Dark* and *Light* suit most rooms, *Dimmed* a dark layout
  room. The two themes with high contrast make text and symbols as easy to see as they can be.
- **Reduce motion:** nothing in the program moves. Spurwerk does this by itself when the system asks
  for it.
- **Scale:** the size of everything in the window, from 80 % to 200 %. If you have set larger text in
  the system, the text in Spurwerk grows with it.

## Install a theme or a language {#install}

1. Choose *File > Themes and languages*, then *Install*.
2. Choose the ZIP file. If you have a folder instead, choose the file `theme.toml` or `language.toml`
   in it.
3. Read what Spurwerk found. Errors keep it from being installed, warnings do not.
4. Choose *Install*, or *Replace* if you have another version of it.
5. Choose the theme or the language in the settings.

Themes and languages hold no programs, only colours and texts. A theme cannot hide what keeps a layout
safe. If the emergency stop, track power, errors, occupied track or signals would be hard to see or to
tell apart with its colours and sizes, Spurwerk uses those of the theme it is based on and says so.

Languages that are written from right to left are not shown in the right order yet.

## Remove a theme or a language {#remove}

Choose *File > Themes and languages*, the row and *Remove*. If you use it at that moment, Spurwerk goes
on with one of its own.

If you cannot find your way with a theme, close Spurwerk and start it with the option `--default-theme`:

```text
spurwerk --default-theme
```

It then uses its own themes in place of those you chose, and keeps your other settings.

You can also make a theme or a language yourself: [Create a theme](themes.md),
[Add a language](translations.md).

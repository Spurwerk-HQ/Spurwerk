# Languages

## Choose language, theme and scale {#choose}

1. Open the settings with *File > Settings*. On Linux, they are called *Preferences*.
2. Choose the language on the page *General*, and the theme or the scale on the page *Appearance*.

A change takes effect at once and is kept for the next start.

- **Language:** English and German come with the program. Every language is listed in itself, with
  the share of the texts that it has. A text that is missing appears in English.
- **Follow the look of the system** is on by default. When your system reports a preference for
  light or dark, you can choose a *Light theme* and a *Dark theme*. With no preference, Spurwerk
  uses the setting under *Theme*, initially *Dark*. A system request for high contrast takes
  priority. On Windows, Spurwerk also uses the colours of the system contrast theme. If a safety
  symbol is hard to see even with the alternative colour, Spurwerk adds a contrasting background
  just behind it.
- **Theme** sets a fixed palette when you switch off *Follow the look of the system*.
  Choose *Dark*, *Light*, *Dimmed*, *High contrast dark* or *High contrast light*.
  Spurwerk keeps your choice even if the system changes its contrast setting.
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

If your theme uses the same ID as a bundled theme, Spurwerk reports the conflict and skips your
theme. Your files stay unchanged.

Themes and languages hold no programs, only colours and texts. A theme cannot hide what keeps a layout
safe: if its colours for the emergency stop, for errors or for occupied track are too hard to see,
Spurwerk uses those of the theme it is based on and says so.

Languages that are written from right to left are not shown in the right order yet.

## Remove a theme or a language {#remove}

Choose *File > Themes and languages*, the row and *Remove*. If you use it at that moment, Spurwerk goes
on with one of its own.

You can also make a theme or a language yourself: [Create a theme](themes.md),
[Add a language](translations.md).

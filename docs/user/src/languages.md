# Languages

## Choose language, theme and scale {#choose}

1. Open the settings with *File > Settings*. On Linux, they are called *Preferences*.
2. On the tab *General*, choose the language, the theme or the scale.

A change takes effect at once and is kept for the next start.

- **Language:** English and German come with the program. Every language is listed in itself, with
  the share of the texts that it has. A text that is missing appears in English.
- **Theme** starts with *System*. Spurwerk follows the light or dark setting of your system and
  uses *Dark* if there is no preference. When the system requests high contrast, Spurwerk uses a
  high-contrast theme. On Windows it takes the colours from your contrast theme. If a safety
  symbol is hard to see even with the alternative colour, Spurwerk adds a contrasting background
  just behind it. For fixed colours, choose *Dark*, *Light*, *Dimmed*, *High contrast dark* or
  *High contrast light*. Your choice stays in effect when system colours change.
- **Scale** changes the size of everything in the window from 80 % to 200 %. With any theme,
  Spurwerk also follows the text size, text cursor width and reduced motion settings that your
  system reports. On macOS, only the light or dark setting is available to this version.

## Add a language {#add}

A language pack is a folder with text files. Put it into the folder `languages` of your
[data folder](data.md#content) and start Spurwerk again. The language is then in the list.

If a pack has an error, Spurwerk names it at the start and runs without it. Languages that are
written from right to left are not shown in the right order yet.

## Add a theme {#themes}

Put the folder of the theme into the folder `themes` of your data folder and start Spurwerk again.

If your theme uses the same ID as a bundled theme, Spurwerk reports the conflict and skips your
theme. Your files stay unchanged.

A theme cannot hide what keeps a layout safe. If its colours for the emergency stop, for errors or
for occupied track are too hard to see, Spurwerk uses those of the theme it is based on and says so
in the settings.

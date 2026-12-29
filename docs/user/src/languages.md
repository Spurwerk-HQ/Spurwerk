# Languages

## Choose language, theme and scale {#choose}

1. Open the settings with *File > Settings*. On Linux, they are called *Preferences*.
2. On the tab *General*, choose the language, the theme or the scale.

A change takes effect at once and is kept for the next start.

- **Language:** English and German come with the program. Every language is listed in itself, with
  the share of the texts that it has. A text that is missing appears in English.
- **Theme** starts with *System*, the first entry in the list. Spurwerk follows the light or
  dark setting of your system. If the system reports no preference, Spurwerk uses *Dark*.
  For fixed colours, choose *Dark*, *Light* or *Dimmed*. To use high contrast, choose
  *High contrast dark* or *High contrast light* yourself. Spurwerk keeps your choice when
  the system settings change.
- **Scale:** the size of everything in the window, from 80 % to 200 %.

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

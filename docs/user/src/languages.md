# Languages {#languages}

## Choose language, theme, scale and control size {#choose}

1. Open the settings with *File > Settings*. On Linux, they are called *Preferences*.
2. On the tab *General*, choose the language, theme, scale or control size.

A change takes effect at once and is kept for the next start.

- **Language:** English and German come with the program. Every language is listed in itself, with
  the share of the texts that it has. A text that is missing appears in English.
- **Theme** starts with *System*. Spurwerk follows the light or dark setting of your system and
  uses *Dark* if there is no preference. When the system requests high contrast, Spurwerk uses a
  high-contrast theme. On Windows it takes the colours from your contrast theme. If a safety
  symbol is hard to see even with the alternative colour, Spurwerk adds a contrasting background
  just behind it. For fixed colours, choose *Dark*, *Light*, *Dimmed*, *High contrast dark* or
  *High contrast light*. Your choice stays in effect when system colours change.
  The primary button is lime in Dark and violet in Light and both high contrast themes.
  Moving focus keeps the button width steady.
  Dimmed and personal themes keep their own colours.
  With system contrast enabled, the pointer highlights the whole check box including its label.
- **Profile mode** appears below *Theme* when you choose a personal profile.
  *Profile default* uses the profile's own settings. The other choices use its
  *Dark*, *Light*, *High contrast dark* or *High contrast light* palette.
  Press Tab to reach the list, Space to open it and the arrows to move.
  Enter applies the mode. Escape keeps the previous choice.
  Choosing a different profile resets the mode to *Profile default*.
- **Scale** changes the size of everything in the window from 80 % to 200 %. With any theme,
  Spurwerk also follows the text size, text cursor width and reduced motion settings that your
  system reports. On macOS, only the light or dark setting is available to this version.

If personal colours make a safety symbol hard to see, Spurwerk uses colours from the base theme.
The same notice lists the affected colours and tells you how many other colour pairs have too
little contrast.

## Control size {#control-size}

Find *Control size* just after *Scale*. Press Tab to reach the selected size. The arrow
keys move the focus. Press Enter to apply the new size. Spurwerk keeps your choice for the
next start. If it cannot read the saved size, it uses *Automatic*.

*Automatic* shows which size applies. On Windows, Spurwerk checks which pointing devices
the system reports. If it reports only a mouse, a pen or both, you see *Automatic · Comfortable*.
You can also choose *Compact*, *Comfortable* or *Touch*. Narrowing the window never selects
*Compact* for you.

Without confirmed touch, *Automatic* uses *Comfortable*. With a touchscreen you
see *Automatic · Touch*. If you also use a mouse or pen, you can choose *Compact*
or *Comfortable*. With touch alone, Spurwerk keeps your choice and uses *Touch*
until a precise device is available again.

The minimum target sizes and gaps below are in logical pixels. Scaling can make them
larger on screen.

- *Comfortable* gives you targets of 36 with a gap of 8.
- *Compact* uses 32 for standard action buttons, switches and search fields, and 28 for
  other controls, with a gap of 6.
- *Touch* gives you targets of 48 with a gap of 12.

A line along the bottom of a toggle button shows that it is on. Press Space or Enter to switch it on or off.

Context menus keep the target height for your chosen size. The gap between entries is always 4.

## Add a language {#add}

A language pack is a folder with text files. Put it into the folder `languages` of your
[data folder](data.md#content) and start Spurwerk again. The language is then in the list.

Spurwerk rejects a language pack if a text refers back to itself or grows beyond 16 KiB when its references are expanded. Check the file and line in the error report. Your current language stays available.

If a pack has an error, Spurwerk names it at the start and runs without it. Languages that are
written from right to left are not shown in the right order yet.

## Add a theme {#themes}

Put the folder of the theme into the folder `themes` of your data folder and start Spurwerk again.

If your theme uses the same ID as a bundled theme, Spurwerk reports the conflict and skips your
theme. Your files stay unchanged.

A theme cannot hide what keeps a layout safe. If the emergency stop, track power, errors, occupied
track or signals would be hard to see or to tell apart with its colours and sizes, Spurwerk uses
those of the theme it is based on and says so in the settings.

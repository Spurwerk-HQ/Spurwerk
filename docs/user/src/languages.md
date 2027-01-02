# Languages {#languages}

## Choose language, theme, scale and control size {#choose}

1. Open the settings with *File > Settings*. On Linux, they are called *Preferences*.
2. Choose the language on the page *General*. On the page *Appearance*, choose the theme, scale or control size.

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
  The primary button is lime in Dark and violet in Light and both high contrast themes.
  Moving focus keeps the button width steady.
  Dimmed and personal themes keep their own colours.
  With system contrast enabled, the pointer highlights the whole check box including its label.
- **Profile mode** appears below *Theme* when you choose a personal profile.
  *Profile default* uses the profile's own settings. The other choices use its
  *Dark*, *Light*, *High contrast dark* or *High contrast light* palette.
  Press Tab to reach the list, Space to open it and the arrows to move.
  Enter applies the mode. Escape keeps the previous choice.
  Spurwerk remembers *Light theme mode* and *Dark theme mode* separately, even
  if you choose the same profile for both. Choosing a different profile in a
  field resets its mode to *Profile default*.
- **Reduce motion:** nothing in the program moves. Spurwerk does this by itself when the system asks
  for it.
- **Scale:** the size of everything in the window, from 80 % to 200 %. If you have set larger text in
  the system, the text in Spurwerk grows with it.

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

## Install a theme or a language {#install}

1. Choose *File > Themes and languages*, then *Install*.
2. Choose the ZIP file. If you have a folder instead, choose the file `profile.theme.toml` or `language.toml`
   in it.
3. Read what Spurwerk found. Errors keep it from being installed, warnings do not.
4. Choose *Install*, or *Replace* if you have another version of it.
5. Choose the theme or the language in the settings.

Spurwerk rejects a language pack if a text refers back to itself or grows beyond 16 KiB when its references are expanded. Check the file and line in the error report. Your current language stays available.

Choose a unique theme ID. Spurwerk refuses IDs reserved for bundled themes or differing from an
installed ID only in letter case. If the destination profile is unreadable or has changed since
the check, Spurwerk leaves it untouched. Check the files before trying again.

Themes and languages contain data only. A theme cannot hide what keeps a layout safe. If the
emergency stop, track power, errors, occupied track or signals would be hard to see or to tell apart
with its colours and sizes, Spurwerk uses those of the theme it is based on and says so.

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

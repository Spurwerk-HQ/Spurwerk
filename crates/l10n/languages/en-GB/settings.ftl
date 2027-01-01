# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Settings: the dialog in which the user adapts the program

# Title of the dialog. $platform is windows, macos or linux; Linux calls the settings preferences.
settings-title = { $platform ->
    [linux] Preferences
   *[other] Settings
}

# Name of the row of tabs in the dialog, for screen readers.
settings-pages = Pages

# Tab with the language, the theme and the scale.
settings-general = General

# Tab with the shortcuts of all commands.
settings-shortcuts = Shortcuts

# Label of the list of languages. Each language is written in itself.
settings-language = Language

# One language in the list of languages. $name is its name in itself, $percent a whole number from 0 to 100: how many of the texts it has; the others show in English.
settings-language-choice = { $name }, { $percent } %

# Label of the list of themes, which set the colours of the program.
settings-theme = Theme
# Mode list directly after Theme when a personal profile is selected.
settings-theme-mode = Profile mode
# First profile mode. Use the profile author's own colours and settings.
settings-mode-default = Profile default
# Dark Flieder palette of the selected personal profile.
settings-mode-dark = Dark
# Light Flieder palette of the selected personal profile.
settings-mode-light = Light
# High-contrast Flieder palette with a dark background.
settings-mode-dark-contrast = High contrast dark
# High-contrast Flieder palette with a light background.
settings-mode-light-contrast = High contrast light

# First choice in the theme list. Use the desktop colours, with Dark as the fallback.
settings-theme-system = System

# Selected entry in the theme list. $name is the saved ID of a theme that is no longer installed.
settings-theme-missing = Not installed ({ $name })

# Below the list of themes, for a theme that the user added. With some of its colours or sizes the emergency stop, track power, errors, occupied track or signals would be hard to see or to tell apart, so those of the theme it is based on are used. $tokens lists the technical names, such as safety.stop-fill or size.icon.
settings-theme-safety-values = Some colours or sizes of this theme would hide safety controls or safety states. Spurwerk uses those of its base theme instead: { $tokens }

# Below the list of themes, for a theme that the user added. $count is the number of combinations of a colour and its background that are hard to tell apart.
settings-theme-low-contrast = { $count ->
    [one] { $count } combination of colours in this theme has too little contrast.
   *[other] { $count } combinations of colours in this theme have too little contrast.
}

# In Appearance when both checks fail. $tokens lists the technical names of the replaced colours and sizes, and $count counts the remaining colour pairs with insufficient contrast.
settings-theme-values-and-contrast = Spurwerk uses the values of the base theme for { $tokens }. { $count ->
    [one] { $count } other colour pair has too little contrast.
   *[other] { $count } other colour pairs have too little contrast.
}

# Label of the list of sizes for everything the program shows, from 80 to 200 per cent.
settings-scale = Scale

# One size in the list of scales. $percent is a whole number, such as 125.
settings-scale-percent = { $percent } %

# Check box in the settings, on Linux only. XWayland is the X server that runs inside a Wayland session.
settings-xwayland = Run through XWayland

# Below that check box. Wayland, XWayland and GNOME are names.
settings-xwayland-hint = Takes effect at the next start of Spurwerk in a Wayland session. Windows then return to their places. On GNOME with a fractional scale, text can look blurred.

# Shown at the start, in the list of what the program runs without. The user chose to run through XWayland.
display-no-x11 = XWayland cannot be used here, so Spurwerk runs through Wayland.

# Shown in the dialog when a change cannot be written because the disk or the folder refuses it.
settings-not-saved = The settings could not be saved. They apply until you quit. Check that the data folder can be written.

# Shown in the dialog when the settings file belongs to a newer version and is therefore kept as it is.
settings-protected = This version cannot read the settings file and does not replace it. Changes apply until you quit.

# Settings group for the size of controls, independent of application zoom.
settings-control-size = Control size
# First option in Control size. The effective size is displayed alongside it.
settings-control-size-automatic = Automatic
# The regular desktop size in Control size.
settings-control-size-comfortable = Comfortable
# The smaller desktop size in Control size.
settings-control-size-compact = Compact
# The largest targets in Control size, including hybrid input.
settings-control-size-touch = Touch
# Explanation below Control size when touch is the only confirmed input.
settings-control-size-touch-only = Only touch input is available. Your preferred size is saved.

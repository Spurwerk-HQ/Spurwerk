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

# Label of the list of sizes for everything the program shows, from 80 to 200 per cent.
settings-scale = Scale

# One size in the list of scales. $percent is a whole number, such as 125.
settings-scale-percent = { $percent } %

# Shown in the dialog when a change cannot be written because the disk or the folder refuses it.
settings-not-saved = The settings could not be saved. They apply until you quit. Check that the data folder can be written.

# Shown in the dialog when the settings file belongs to a newer version and is therefore kept as it is.
settings-protected = This version cannot read the settings file and does not replace it. Changes apply until you quit.

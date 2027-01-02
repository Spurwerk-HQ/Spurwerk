# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Settings: the dialog in which the user adapts the program

# Title of the dialog. $platform is windows, macos or linux; Linux calls the settings preferences.
settings-title = { $platform ->
    [linux] Preferences
   *[other] Settings
}

# Name of the list of pages in the dialog, for screen readers; in a narrow window the label of a drop-down list.
settings-pages = Pages

# Page with the language, the unit for lengths and the mouse wheel.
settings-general = General

# Page with the themes, motion and the scale.
settings-appearance = Appearance

# Page about the versions of Projects that the program keeps by itself.
settings-saving = Saving

# Page with the shortcuts of all commands.
settings-shortcuts = Shortcuts

# Label of the list of languages. Each language is written in itself.
settings-language = Language

# One language in the list of languages. $name is its name in itself, $percent a whole number from 0 to 100: how many of the texts it has; the others show in English.
settings-language-choice = { $name }, { $percent } %

# Switch: the program asks at the start about the data of other versions before 1.0, each of which keeps its own.
settings-pre-releases = Ask about other pre-releases
# Below the switch "Ask about other pre-releases".
settings-pre-releases-hint = At the start, Spurwerk offers to delete the data of pre-releases that you no longer use.

# Switch: the program takes light or dark and high contrast from the settings of the operating system.
settings-follow-system = Follow the look of the system
# Below the switch "Follow the look of the system", while the system says whether it is light or dark.
settings-follow-system-hint = Light or dark and high contrast change with the system.
# Below the switch "Follow the look of the system", while the system says whether it is light or dark but nothing about high contrast.
settings-follow-system-scheme = Light or dark changes with the system.
# Below the switch "Follow the look of the system", while the system is set to high contrast.
settings-follow-system-contrast = The system asks for high contrast, so a theme with high contrast takes the place of the ones below.
# Below the switch "Follow the look of the system", where the user of the system prefers neither light nor dark.
settings-follow-system-unknown = This system has no preference for light or dark, so the theme below is used.
# Below the switch "Follow the look of the system", where the system does not tell programs whether it is light or dark.
settings-follow-system-no-scheme = This system does not report light or dark, so the theme below is used.
# Below the switch "Follow the look of the system", as a line of its own, where the system does not tell programs whether it asks for high contrast.
settings-follow-system-no-contrast = This system does not report high contrast. Choose such a theme yourself if you need one.
# Below the switch "Follow the look of the system", as a line of its own, while the window has the colours of a contrast theme of the system. $tokens lists the technical names of the replaced colours, such as status.error.
settings-system-safety-colours = Some safety colours would be hard to see on the colours of the system. Spurwerk uses others instead: { $tokens }
# Label of the list of themes for a system that is set to light.
settings-light-theme = Light theme
# Label of the list of themes for a system that is set to dark.
settings-dark-theme = Dark theme
# Switch: nothing in the program moves; panels, messages and views appear at once.
settings-reduce-motion = Reduce motion
# Below the switch "Reduce motion", while the settings of the operating system already ask for it.
settings-reduce-motion-system = The system asks for it already.
# Below the switch "Reduce motion", where the system does not tell programs whether it asks for less motion.
settings-reduce-motion-unreported = This system does not report whether you want less motion.

# Label of the list of themes, which set the colours of the program.
settings-theme = Theme
# Mode list directly after Theme when a personal profile is selected.
settings-theme-mode = Profile mode
# Mode list directly after Light theme, even if the same profile also serves Dark theme.
settings-light-theme-mode = Light theme mode
# Mode list directly after Dark theme, independent of the light choice.
settings-dark-theme-mode = Dark theme mode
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

# Setting: the unit in which lengths on the layout are shown and typed.
settings-lengths = Lengths
# Choice for the setting "Lengths".
settings-lengths-millimetres = Millimetres
# Choice for the setting "Lengths".
settings-lengths-centimetres = Centimetres
# Choice for the setting "Lengths": inches such as 1.5.
settings-lengths-inches = Inches with decimals
# Choice for the setting "Lengths": inches such as 1 1/2.
settings-lengths-fractions = Inches with fractions
# Switch in the settings: whether the mouse wheel zooms the plan of the layout instead of scrolling it.
settings-wheel = Mouse wheel zooms

# Below that switch. $key is the key that swaps the two, such as Ctrl or Command.
settings-wheel-hint = On plans, the wheel then scrolls while { $key } is held.

# Switch in the settings, on Linux only. XWayland is the X server that runs inside a Wayland session.
settings-xwayland = Run through XWayland

# Below that switch. Wayland, XWayland and GNOME are names.
settings-xwayland-hint = Takes effect at the next start of Spurwerk in a Wayland session. Windows then return to their places. On GNOME with a fractional scale, text can look blurred.

# Shown at the start, in the list of what the program runs without. The user chose to run through XWayland.
display-no-x11 = XWayland cannot be used here, so Spurwerk runs through Wayland.

# Shown in the dialog when a change cannot be written because the disk or the folder refuses it.
settings-not-saved = The settings could not be saved. They apply until you quit. Check that the data folder can be written.

# Shown in the dialog when the settings file belongs to a newer version and is therefore kept as it is.
settings-protected = This version cannot read the settings file and does not replace it. Changes apply until you quit.

# Switch: whether the program keeps versions of open Projects by itself.
settings-autosave = Keep versions automatically
# Below that switch while it is on.
settings-autosave-on = After a crash, Spurwerk offers the last version. The file of the Project changes only when you save.
# Below that switch while it is off: says what that means.
settings-autosave-off = After a crash, all changes since you last saved are lost.
# Label of the choice how often the program keeps a version.
settings-autosave-interval = Keep a version every
# One interval on offer.
settings-autosave-minutes = { $count ->
    [one] { $count } minute
   *[other] { $count } minutes
}
# Label of the choice how many versions the program keeps of each Project.
settings-autosave-versions = Versions for each Project
# One number on offer.
settings-autosave-count = { $count ->
    [one] { $count } version
   *[other] { $count } versions
}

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

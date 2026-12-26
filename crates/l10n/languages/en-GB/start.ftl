# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Start: why the program does not start or what it starts without, written to the terminal

# A folder that the program should keep its data in holds other files. $folder is its path.
start-data-root-foreign = { $folder } holds other files. Choose an empty folder or an existing Spurwerk data folder.

# A second start with the same data folder. $folder is its path.
start-data-root-in-use = Spurwerk is already running with the data folder { $folder }.

# The data folder was written by a newer version. $folder is its path.
start-data-root-newer = A newer version of Spurwerk wrote the data folder { $folder }. Use that version or another folder.

# A file that describes the data folder cannot be read. $folder is the path of the folder.
start-data-root-damaged = A file in the data folder { $folder } is damaged. Nothing was changed.

# Data of a backup is only partly in place, because another program holds files open. $folder is the path of the data folder.
start-data-root-unfinished = Spurwerk could not finish restoring your data in { $folder }. Nothing is lost. Close other programs that use files in this folder, then start Spurwerk again.

# The disk of the data folder is full. $folder is the path of the folder.
start-data-root-no-space = There is no space left for the data folder { $folder }.

# The data folder cannot be created, read or written. $folder is its path.
start-data-root-inaccessible = Spurwerk cannot use the data folder { $folder }. Check that you can write there.

# The path after --data-root or in SPWK_DATA_ROOT is empty or unusable.
start-data-root-invalid = The path given for the data folder is not valid.

# The operating system does not say where user data belongs.
start-data-root-unknown = The system names no folder for user data. Give one with --data-root.

# An option on the command line that the program does not have. $name is the option.
start-option-unknown = Unknown option: { $name }

# An option on the command line that needs a value. $name is the option.
start-option-without-value = The option { $name } needs a value.

# The settings file cannot be read as TOML. $line is the number of the faulty line.
start-settings-damaged = The settings file has an error in line { $line }. Spurwerk uses the default settings and keeps the file.

# One entry of the settings file has a value of the wrong kind. $name is the name of the entry.
start-settings-wrong-value = The setting { $name } has a value that Spurwerk cannot use. The default applies.

# The settings file was written by a newer version, so this version neither uses nor changes it.
start-settings-newer = A newer version of Spurwerk wrote the settings. This version uses the default settings and changes nothing in the file.

# The settings of an older version could not be converted.
start-settings-migration = The settings of an older version could not be taken over. Spurwerk uses the default settings and keeps the file.

# The settings file exists but cannot be opened or read.
start-settings-unreadable = The settings file cannot be read. Spurwerk uses the default settings.

# The settings name a language without a language pack. $name is its tag, such as de-DE.
start-settings-unknown-language = The language { $name } is not installed. Spurwerk uses English.

# A language pack that the user put into the data folder cannot be used. $name is the name of its folder, $cause a technical description in English.
start-language-pack-refused = The language pack { $name } is not used: { $cause }

# A language pack of the user is written in a script that runs from right to left, such as Hebrew. $name is the name of its folder, such as he-IL.
start-language-pack-right-to-left = The language pack { $name } has text that runs from right to left. Spurwerk cannot show it in the right order yet.

# A theme that the user put into the data folder cannot be used. $name is the name of its folder, $cause a technical description in English.
start-theme-refused = The theme { $name } is not used: { $cause }

# The settings name a theme that is not there. $name is its identifier, such as dark.
start-settings-unknown-theme = The theme { $name } is not installed. Spurwerk uses the theme Dark.

# The log file in the data folder cannot be written.
start-no-log = The log cannot be written. Spurwerk runs without it.

# The program had to end, for example because the window could not be opened. $cause is a technical description in English.
start-ended-with-failure = Spurwerk had to end: { $cause }

# More files than one were given on the command line, or one for the program without a window.
start-too-many-files = Too many files are given. The program with a window opens one Project, the one without a window none.

# First message after the start that put restored data in the place of the former.
start-restored = Your data is restored. If something is not as you want it, choose “Restore data…” in the File menu to undo that.

# The same when that did not work.
start-not-restored = Your data could not be restored. Everything is as it was before.

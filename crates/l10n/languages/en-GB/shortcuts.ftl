# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Shortcuts: the page of the settings that changes them

# Help above the list of commands. Delete and Esc are keys.
shortcuts-help = Choose a command and press its new keys. Delete removes a shortcut, Esc keeps it.

# Shown in place of a shortcut while the program waits for the new keys.
shortcuts-press-keys = Press the new keys

# Button that gives every command its original shortcut again.
shortcuts-restore = Restore all shortcuts

# Title of the question before all shortcuts of the user go.
shortcuts-restore-title = Restore all shortcuts?
# Below that question.
shortcuts-restore-effect = Every command gets its original shortcut again. The ones that you chose are lost.
# Button that answers it with yes.
shortcuts-restore-confirm = Restore shortcuts
# Name of the search field above the commands. It searches their names and their keys.
shortcuts-search = Search by command or keys
# Button in the search field.
shortcuts-search-clear = Clear the search
# Below the search field. $count is the number of commands shown.
shortcuts-found = { $count ->
    [one] { $count } command
   *[other] { $count } commands
}
# Below the search field.
shortcuts-none-found = No command matches. Search for another word or for keys such as F1.

# The keys pressed already start another command. $command is that command's name.
shortcuts-taken = These keys already start “{ $command }”. Choose other keys.

# The keys pressed are kept for the emergency stop, which nothing may replace.
shortcuts-emergency-stop = These keys belong to the emergency stop. Choose other keys.

# The keys pressed are used by the operating system, by text fields or by the menu bar.
shortcuts-reserved = The system or the program needs these keys for something else. Choose other keys.

# The key pressed would write a character. $modifier is the name of the main modifier key, such as Ctrl.
shortcuts-needs-modifier = Hold { $modifier } together with this key, or choose a function key.

# The key pressed cannot be part of a shortcut.
shortcuts-unknown-key = This key cannot be used in a shortcut. Choose another key.

## Names of keys, as printed on the keyboard

# The control key on Windows and Linux.
key-control = Ctrl

# The command key of a Mac, as written in a sentence.
key-command = Command

# The shift key.
key-shift = Shift

# The Alt key.
key-alt = Alt

# The escape key.
key-escape = Esc

# The pause key.
key-pause = Pause

# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Start: why the program does not start, written to the terminal

# A folder that the program should keep its data in holds other files. $folder is its path.
start-data-root-foreign = { $folder } holds other files. Choose an empty folder or an existing Spurwerk data folder.

# A second start with the same data folder. $folder is its path.
start-data-root-in-use = Spurwerk is already running with the data folder { $folder }.

# The data folder was written by a newer version. $folder is its path.
start-data-root-newer = A newer version of Spurwerk wrote the data folder { $folder }. Use that version or another folder.

# A file that describes the data folder cannot be read. $folder is the path of the folder.
start-data-root-damaged = A file in the data folder { $folder } is damaged. Nothing was changed.

# The disk of the data folder is full. $folder is the path of the folder.
start-data-root-no-space = There is no space left for the data folder { $folder }.

# The data folder cannot be created, read or written. $folder is its path.
start-data-root-inaccessible = Spurwerk cannot use the data folder { $folder }. Check that you can write there.

# The path after --data-root or in SPWK_DATA_ROOT is empty or unusable.
start-data-root-invalid = The path given for the data folder is not valid.

# The operating system does not say where user data belongs.
start-data-root-unknown = The system names no folder for user data. Give one with --data-root.

# An option on the command line that the program does not have. $option is the option.
start-option-unknown = Unknown option: { $option }

# An option on the command line that needs a value. $option is the option.
start-option-without-value = The option { $option } needs a value.

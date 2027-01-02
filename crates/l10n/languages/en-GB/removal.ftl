# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

### Deleting the data of the user, before an uninstall or on its own.

# Item of the File menu; ends the program and opens a window that asks what is deleted.
command-remove-data = Remove all Spurwerk data…

# Title of the window and the dialog that ask which data is deleted.
removal-title = Remove Spurwerk data
# Below that title.
removal-hint = What you choose here is deleted for good, with the earlier versions of your Projects. Project files outside these folders stay.
# Title of the dialog at a start that found the data of other versions before 1.0.
removal-pre-releases-title = Data of other pre-releases
# Below that title. A pre-release is a version before 1.0; each keeps its data on its own.
removal-pre-releases-hint = Each pre-release of Spurwerk keeps its own data. If you no longer use a version, you can delete its data. This cannot be undone.
# Button of that dialog that closes it and deletes nothing.
removal-keep-all = Keep all
# Button that deletes the chosen data.
removal-delete = Delete
# Button that backs up each chosen folder first and then asks again.
removal-back-up = Back up the chosen data first…
# Check box: whether the dialog comes at the next start as well.
removal-ask-again = Ask again at the next start
# Check box for the data of the running version. $size is its size, such as 12 MB.
removal-own = Data of this version, { $size }
# Check box for the data of another pre-release. $version is its version, such as 0.3.0, $size the size of its data.
removal-pre-release = Version { $version }, { $size }
# Check box for a folder that the user chose at a start instead of the usual one. $size is the size of the data in it.
removal-chosen = Chosen data folder, { $size }
# Below the check box for the data of the running version. $versions lists the versions whose data goes with it.
removal-with-pre-releases = This also deletes the data of the pre-releases { $versions }.
# In the dialog that asks what is deleted, when the list of folders could not be read as a whole.
removal-may-miss-some = Not everything could be read, so there may be more data than shown here.
# In the window that asks what is deleted, behind its dialogs and while the data is deleted.
removal-working = Spurwerk looks after your data…
# Title of the dialog that says what was deleted.
removal-done-title = Result
# In that dialog. $folder is the path of a folder.
removal-deleted = Deleted: { $folder }
# Why a folder stays. $folder is its path.
removal-in-use = { $folder } stays, because another program uses it. Quit that program first.
# Written to the terminal by an uninstall without questions. $folder is the path of a folder that the user chose at a start.
removal-chosen-left = { $folder } stays, because it was chosen with --data-root or SPWK_DATA_ROOT. Delete it yourself if nothing else uses it.
# Why a folder stays. $folder is its path.
removal-foreign = { $folder } stays, because it holds other files than the data of Spurwerk.
# Why a folder stays, or part of it. $folder is its path.
removal-disk = { $folder } could not be deleted completely. Check whether you may change it and whether a file in it is open.

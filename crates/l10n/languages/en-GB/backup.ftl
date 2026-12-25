# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

### Backing up the data of the user and restoring it.

# Item of the File menu; opens the choice of what is backed up.
command-back-up = Back up data…
# Item of the File menu; opens the choice of a backup and of what comes back from it.
command-restore = Restore data…

# Title of the dialogs about saving a backup, and of the dialog that asks for its file.
backup-title = Back up data
# Below that title: what a backup holds that is private, and what is never in it.
backup-hint = The backup is one file that you can restore on any computer. It holds paths of your Projects and names of computers from your settings, but never passwords.
# Button that asks for the file and then saves the backup.
backup-save = Choose file and save…
# In the dialog that asks what is backed up, when the data is about to be deleted. $folder is the path of the folder with it.
backup-source = Data in { $folder }
# Heading above the parts of the program's data, in the dialogs for saving and for restoring.
backup-data = Data of the program
# Heading above the Projects, in the dialogs for saving and for restoring.
backup-projects = Projects
# Below the heading of the Projects while a backup is saved.
backup-projects-hint = Projects go into the backup as you last saved them.
# Button that adds the Projects of a folder to the list.
backup-add-folder = Add the Projects of a folder…
# Title of the dialog that asks for that folder.
backup-add-folder-title = Folder with Projects

# Parts of the program's data, as names of check boxes.
data-settings = Settings
# The vehicles that the user owns.
data-collection = Collection
# Below the check box of the Collection while a backup is saved.
backup-collection-hint = As you last saved it
# The articles that the user imported or entered, not those that come with the program.
data-catalogue = Your own articles
# The prices of articles that the user entered or imported.
data-prices = Your prices
# The language packs that the user installed.
data-languages = Your languages
# The themes that the user installed.
data-themes = Your themes

# The kind of file in the dialog that asks for a backup.
backup-file-kind = Backup
# The suggested name of a backup without its extension. $day is the date, such as 2026-12-25.
backup-file-name = Spurwerk backup { $day }
# The same when the computer does not know the date.
backup-file-name-undated = Spurwerk backup
# Above a bar that shows how much of a backup is saved, checked or restored. $percent is a whole number.
backup-progress = { $percent } % done
# Tells the user that a backup is saved. $file is the name of the file.
backup-saved = The backup “{ $file }” is saved.
# Below that: files whose names other systems do not allow. $files lists their names, $more is the number of further ones.
backup-left-out = { $more ->
    [0] Not in it, because other systems do not allow such names: { $files }.
    [one] Not in it, because other systems do not allow such names: { $files } and { $more } more file.
   *[other] Not in it, because other systems do not allow such names: { $files } and { $more } more files.
}

# Title of the dialog that says why no backup was saved.
backup-failed-title = The backup was not saved
# Title of the dialog that says why nothing was restored.
restore-failed-title = Nothing was restored
# Reason: the user chose a place in the folder in which the program keeps its data.
backup-inside-data = This place lies in the data folder of Spurwerk, where the backup would be lost together with the data. Choose another folder, best on another disk.
# Reason: the chosen file is something else or incomplete.
backup-no-backup = The file is no backup of Spurwerk, or it is incomplete.
# Reason: the file was made by a program with newer formats.
backup-newer = A newer version of Spurwerk made this backup. Update Spurwerk to restore it.
# Reason: files in the backup differ from what was saved. $files lists their names, $more is the number of further ones.
backup-damaged = { $more ->
    [0] These files in the backup are damaged: { $files }.
    [one] These files in the backup are damaged: { $files } and { $more } more file.
   *[other] These files in the backup are damaged: { $files } and { $more } more files.
}
# Reason: a file is larger than 256 MiB, or everything is larger than 4 GB or more than 10,000 files.
backup-too-large = This is more than a backup can hold. Leave out some Projects or large themes, or save several backups.
# Reason: the disk is full.
backup-no-space = There is no space left on the disk.
# Reason: the user may not read or write there.
backup-denied = You may not use this folder or one of the files.
# Reason: something was moved or a disk was taken away meanwhile.
backup-missing = A file or a folder is no longer there.
# Reason: the disk reports an error.
backup-disk = The disk cannot be used. Check that it is connected, and try again.

# Title of the dialogs about restoring.
restore-title = Restore data
# Title of the dialog that asks for the file of a backup.
restore-choose-title = Choose a backup
# Button that asks for the file of a backup.
restore-choose = Choose a backup…
# Text in the first dialog when something was restored before; the button restore-undo stands below.
restore-can-undo = Spurwerk still has the data that the last restore replaced.
# Button that brings that data back.
restore-undo = Undo the last restore
# Text in the first dialog when a restore waits for the next start; the button restore-call-off stands below.
restore-is-due = The data that you chose last is restored at the next start.
# Button that gives that up.
restore-call-off = Do not restore at the next start
# Tells the user that this is given up.
restore-called-off = Nothing is restored at the next start.
# Title while the whole file is read and compared with its checksums.
restore-checking = Checking the backup
# Below the title of the dialog with the contents. $date is the day on which the backup was made, $version the version of the program.
restore-origin = Made on { $date } with Spurwerk { $version }. All files are intact.
# The same when the backup has no usable date.
restore-origin-undated = Made with Spurwerk { $version }. All files are intact.
# Below the heading of the program's data while it is chosen what comes back.
restore-data-hint = Each part that you choose replaces the present one at the next start. You can undo that afterwards.
# Below the heading of the Projects while it is chosen what comes back.
restore-projects-hint = You choose the folder for the Projects next.
# Below a part of the program's data: how many files of it the backup holds.
restore-files = { $count ->
    [one] { $count } file
   *[other] { $count } files
}
# Button that restores what is chosen.
restore-start = Restore
# Title of the dialog that asks for the folder in which restored Projects are put.
restore-folder-title = Folder for the restored Projects
# Title of a question.
restore-taken-title = Some Projects are already there
# That question. $files lists the names, $more is the number of further ones.
restore-taken = { $more ->
    [0] The folder already has: { $files }.
    [one] The folder already has: { $files } and { $more } more file.
   *[other] The folder already has: { $files } and { $more } more files.
}
# Answer: these Projects are not restored.
restore-taken-keep = Keep the present ones
# Answer: the Projects are restored, and the files that are there get a number after their name.
restore-taken-rename = Restore and rename the present ones
# Title of the dialog after a restore.
restore-done-title = Restored
# How many Projects were restored.
restore-projects-done = { $count ->
    [0] No Project was restored.
    [one] { $count } Project is restored.
   *[other] { $count } Projects are restored.
}
# When the data of the program comes back.
restore-data-done = The data of the program is replaced when Spurwerk starts next.
# Button that ends the program after a restore.
restore-quit = Quit now
# Button that closes that dialog and lets the user go on.
restore-later = Later

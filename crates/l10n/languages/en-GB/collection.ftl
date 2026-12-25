# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The Collection: everything that the user owns, in one file for all Projects

# Command in the menu "File" that writes the Collection to its file.
command-save-collection = Save Collection
# Command in the menu "File" that opens the list of the versions that the program kept of the Collection.
command-collection-versions = Earlier versions of the Collection…

# Command in the menu "Edit" while the workspace "Manage" is shown. $edit says what it undoes, and is "none" where there is nothing.
collection-undo = { $edit ->
    [add] Undo adding vehicles
    [change] Undo change of a vehicle
    [remove] Undo deletion of vehicles
    [restore] Undo restoring a version
   *[none] Undo
}
# Command in the menu "Edit" that does again what was undone in the Collection. $edit as for "collection-undo".
collection-redo = { $edit ->
    [add] Redo adding vehicles
    [change] Redo change of a vehicle
    [remove] Redo deletion of vehicles
    [restore] Redo restoring a version
   *[none] Redo
}

# Text of the dialog "Save changes?" that asks about the Collection when the user quits.
collection-unsaved = The Collection has changes that are not saved.

# Text of the dialog "Restore unsaved changes?" about the Collection. $age is the text of "version-age", such as "5 minutes ago".
collection-recovery = Spurwerk ended before the changes of the Collection were saved. It kept a version { $age }. The file of the Collection has not been changed.
# Title of the dialog with all versions that the program kept of the Collection.
collection-versions-title = Earlier versions of the Collection
# Text above the list in that dialog.
collection-versions-hint = A version takes the place of the whole Collection. You can undo that, and the file changes only when you save.

# Title of the dialog that says why the Collection can only be read.
collection-read-only-title = Collection cannot be changed
# The platform did not let the program read the file. Shown in that dialog and in the panel "Rolling stock".
collection-unreachable = Spurwerk cannot read the file of the Collection and does not replace it. Check your access to the folder of your data and restart Spurwerk.
# The file is damaged. Shown in that dialog and in the panel "Rolling stock". collection.zip is the name of the file.
collection-damaged = The file of the Collection is damaged. Spurwerk does not replace it. Move collection.zip out of the folder of your data and restart Spurwerk. Then you can restore an earlier version.
# Another version of the program saved the file. Shown in that dialog and in the panel "Rolling stock".
collection-other-version = Another version of Spurwerk saved the Collection, and this one does not replace it. Use the newest version of Spurwerk to change it.

# Title of the dialog that says why the Collection was not written.
collection-not-saved-title = Collection not saved
# The disk is full.
collection-save-no-space = There is no space left for the Collection. Free some space and save again. Your changes are still there.
# The user has no right to write the file.
collection-save-denied = The file of the Collection or its folder is protected. Allow Spurwerk to write there and save again. Your changes are still there.
# The Collection is larger than the format allows.
collection-save-too-large = The Collection is too large for its file. The file was not changed.
# Another reason, such as a drive that was removed.
collection-save-not-written = The file of the Collection cannot be written. Check that the folder of your data can be reached and save again. Your changes are still there.
# Text of the dialog "No version kept" about the Collection.
collection-not-kept = Spurwerk cannot keep versions of the Collection. If the program ends now, unsaved changes are lost. Save the Collection.

# Title of the dialog that says why an edit of the Collection did not happen.
collection-not-changed-title = Collection not changed
# The Collection holds as many vehicles as it can.
collection-full = The Collection has no room for more vehicles. Delete some that you no longer own.
# The user changed or deleted a vehicle that is not in the Collection any more.
collection-vehicle-gone = The vehicle is no longer in the Collection.
# The earlier version that the user chose cannot be read.
collection-version-unreadable = This version cannot be read. Choose another one.

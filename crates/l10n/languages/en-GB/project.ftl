# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The Project: its file, its name in the window and the history of its edits

# Title of the main window. $name is the name of the Project, $platform is windows, macos or linux: only Windows names the program too. $state is "changed" while changes are not saved, "read-only" when the Project can only be looked at and "saved" otherwise.
window-title = { $platform ->
    [windows] { $state ->
        [changed] { $name } (changed) – Spurwerk
        [read-only] { $name } (read-only) – Spurwerk
       *[saved] { $name } – Spurwerk
    }
   *[other] { $state ->
        [changed] { $name } (changed)
        [read-only] { $name } (read-only)
       *[saved] { $name }
    }
}

# Name of a Project that has no file yet. Also the name first offered for its file.
project-untitled = Untitled

# Title of the menu with the commands that change the Project.
menu-edit = Edit

# Command in the menu "File" that begins a new, empty Project.
command-new = New
# Command in the menu "File" that opens the file of a Project. It asks for the file.
command-open = Open…
# Command in the menu "File" that lists the versions of Projects that the program kept by itself.
command-versions = Earlier versions…
# Command in the menu "File" that writes the Project to its file.
command-save = Save
# Command in the menu "File" that writes the Project to another file. It asks for the file.
command-save-as = Save as…
# Command in the menu "File" that lists the Projects that are open, to go to another one.
command-projects = Open Projects…
# Command in the menu "File" that puts the shown Project away. The program goes on.
command-close = Close Project
# Command in the menu "File" that writes something of the Project for other programs, such as the parts
# list. It opens a dialog.
command-export = Export…

# Command in the menu "File" that opens the dialog with the settings of the open Project, such as its scale.
command-project-settings = Project settings…

# Command in the menu "Edit". $edit says what it undoes, and is "none" where the command is only named, as in the list of shortcuts. $count is the number of objects, where the edit is about some. Objects are pieces of track, lines, texts and notes; endpoints are the ends of track.
command-undo = { $edit ->
    [settings] Undo change of the Project’s settings
    [place] { $count ->
        [one] Undo placing { $count } object
       *[other] Undo placing { $count } objects
    }
    [remove] { $count ->
        [one] Undo deletion of { $count } object
       *[other] Undo deletion of { $count } objects
    }
    [move] { $count ->
        [one] Undo move of { $count } object
       *[other] Undo move of { $count } objects
    }
    [arrange] { $count ->
        [one] Undo alignment of { $count } object
       *[other] Undo alignment of { $count } objects
    }
    [mirror] { $count ->
        [one] Undo mirroring of { $count } object
       *[other] Undo mirroring of { $count } objects
    }
    [connect] Undo connection
    [disconnect] Undo disconnection
    [bridge] Undo closing the gap
    [split] Undo split
    [merge] Undo merge
    [insulate] Undo change of insulation
    [set-height] Undo change of height
    [change-bed] { $count ->
        [one] Undo change of the track bed of { $count } piece
       *[other] Undo change of the track bed of { $count } pieces
    }
    [reshape] Undo change of shape
    [annotate] Undo adding to the drawing
    [redraw] Undo change of the drawing
    [set-purpose] Undo change of what a drawing object stands for
    [ungroup] Undo ungrouping
    [attach] Undo attaching a file
    [refit] Undo change of straight track
    [ease] Undo change of easement
    [lock] { $count ->
        [one] Undo locking { $count } object
       *[other] Undo locking { $count } objects
    }
    [unlock] { $count ->
        [one] Undo unlocking { $count } object
       *[other] Undo unlocking { $count } objects
    }
    [move-to-layer] { $count ->
        [one] Undo change of layer of { $count } object
       *[other] Undo change of layer of { $count } objects
    }
    [update-articles] { $count ->
        [one] Undo update of { $count } article
       *[other] Undo update of { $count } articles
    }
    [add-layer] Undo new layer
    [change-layer] Undo change of a layer
    [remove-layer] Undo deletion of a layer
   *[none] Undo
}

# Command in the menu "Edit" that does again what was undone. $edit and $count as for "Undo".
command-redo = { $edit ->
    [settings] Redo change of the Project’s settings
    [place] { $count ->
        [one] Redo placing { $count } object
       *[other] Redo placing { $count } objects
    }
    [remove] { $count ->
        [one] Redo deletion of { $count } object
       *[other] Redo deletion of { $count } objects
    }
    [move] { $count ->
        [one] Redo move of { $count } object
       *[other] Redo move of { $count } objects
    }
    [arrange] { $count ->
        [one] Redo alignment of { $count } object
       *[other] Redo alignment of { $count } objects
    }
    [mirror] { $count ->
        [one] Redo mirroring of { $count } object
       *[other] Redo mirroring of { $count } objects
    }
    [connect] Redo connection
    [disconnect] Redo disconnection
    [bridge] Redo closing the gap
    [split] Redo split
    [merge] Redo merge
    [insulate] Redo change of insulation
    [set-height] Redo change of height
    [change-bed] { $count ->
        [one] Redo change of the track bed of { $count } piece
       *[other] Redo change of the track bed of { $count } pieces
    }
    [reshape] Redo change of shape
    [annotate] Redo adding to the drawing
    [redraw] Redo change of the drawing
    [set-purpose] Redo change of what a drawing object stands for
    [ungroup] Redo ungrouping
    [attach] Redo attaching a file
    [refit] Redo change of straight track
    [ease] Redo change of easement
    [lock] { $count ->
        [one] Redo locking { $count } object
       *[other] Redo locking { $count } objects
    }
    [unlock] { $count ->
        [one] Redo unlocking { $count } object
       *[other] Redo unlocking { $count } objects
    }
    [move-to-layer] { $count ->
        [one] Redo change of layer of { $count } object
       *[other] Redo change of layer of { $count } objects
    }
    [update-articles] { $count ->
        [one] Redo update of { $count } article
       *[other] Redo update of { $count } articles
    }
    [add-layer] Redo new layer
    [change-layer] Redo change of a layer
    [remove-layer] Redo deletion of a layer
   *[none] Redo
}

## Unsaved changes: the question before a Project is put away

# Title of the dialog that asks before unsaved changes of a Project or of the Collection are lost: when the user closes a Project or quits.
project-unsaved-title = Save changes?
# Text of that dialog. $name is the name of the Project.
project-unsaved = { $name } has changes that are not saved.
# Button of that dialog: saves and then goes on.
project-unsaved-save = Save
# Button of that dialog: goes on, and the changes are lost.
project-unsaved-discard = Discard changes

## Files: the platform's dialog that asks for a file

# Title of the platform's dialog that asks which Project to open.
project-open-title = Open Project
# Title of the platform's dialog that asks where to save the Project.
project-save-title = Save Project as
# The kind of file in both dialogs.
project-file-kind = Spurwerk Projects
# Label of the field for the whole path of a file, in the program's own dialog for opening or saving.
path-dialog-path = Path of the file
# Label of the only field when a new folder is made.
path-dialog-folder = Path of the new folder
# Label of the field for the path of a folder that exists already.
path-dialog-existing-folder = Path of the folder
# Button that takes the folder with that path.
path-dialog-choose = Choose
# Hint below that field.
path-dialog-hint = The whole path with all its folders. You can paste it from the file manager.
# Button of that dialog that takes the file for reading.
path-dialog-open = Open
# Button of that dialog that takes the file for writing.
path-dialog-save = Save
# Error at the path field: the path does not begin at a drive or at the root.
path-dialog-not-whole = Enter the whole path, beginning with the drive or the root folder.
# Error at the path field when a file is to be read.
path-dialog-no-file = There is no such file. Check the path.
# Error at the path field when a file is to be written.
path-dialog-no-folder = The folder does not exist. Check the path.
# Error at the path field: the path names a folder and not a file.
path-dialog-is-folder = This is a folder. Add the name of a file.
# At the field when a new folder is made: there is a file or a folder already.
path-dialog-is-taken = This name is taken. Choose another one.
# Error at the path field: the user's account may not look there.
path-dialog-denied = You may not access this place. Choose another folder.
# Error at the path field: the disk or the network does not answer.
path-dialog-unreachable = This place cannot be reached. Choose another folder.
# Title of the question before a file is written over.
path-dialog-replace-title = Replace the file?
# Text of that question. $file is the name of the file.
path-dialog-replace-text = “{ $file }” exists already. Its content will be lost.
# Button that writes over the file.
path-dialog-replace = Replace
# Title of the question before track from a Project of another scale is pasted.
paste-scale-title = Paste track of another scale?
# Text of that question. $from is the scale of the copied track and $to that of this Project, each with its usual name or ratio, such as "H0" or "1:64".
paste-scale-text = The copied track is of scale { $from }, and this Project is of scale { $to }. The track keeps its size.
# Button that pastes the track nevertheless.
paste-scale-apply = Paste
# Title of a dialog, shown when copied track could not be placed in the Project.
paste-failed-title = Track not pasted
# Text of that dialog. $articles lists the numbers of the articles concerned, such as "24611, 24612", and $count says how many they are. A Project uses each article in one version only.
paste-failed = { $count ->
    [one] This Project uses another version of article { $articles }. Nothing was changed.
   *[other] This Project uses other versions of the articles { $articles }. Nothing was changed.
}
# Title of a dialog, shown when selected track could not be copied.
copy-failed-title = Track not copied
# Text of that dialog. $articles lists the numbers of the articles concerned, such as "24611, 24612", and $count says how many they are. The user can import the data set of these articles again.
copy-failed = { $count ->
    [one] The Catalogue no longer holds article { $articles }. Import its data set again, and then copy the track.
   *[other] The Catalogue no longer holds the articles { $articles }. Import their data sets again, and then copy the track.
}
# Title of a dialog, shown when selected track could not be mirrored.
mirror-failed-title = Track not mirrored
# Text of that dialog. $articles lists the numbers of the articles concerned, such as "24611, 24612", and $count says how many they are. Mirrored, a left turnout becomes the right turnout of the same brand.
mirror-failed = { $count ->
    [one] The Catalogue holds no mirrored counterpart of article { $articles }. Nothing was changed.
   *[other] The Catalogue holds no mirrored counterparts of the articles { $articles }. Nothing was changed.
}

## Files that cannot be opened. $file is the name of the file, without its folder

# Title of the dialog that says why a file was not opened.
project-not-opened-title = Project not opened
# The file does not exist.
project-open-missing = There is no file { $file }. It may have been moved or renamed.
# The user has no right to read the file.
project-open-denied = { $file } is protected and cannot be read.
# The file is larger than any file that the program writes.
project-open-too-large = { $file } is larger than the file of a Project can be. It is not opened.
# The file is something else, or its end is missing.
project-open-no-project = { $file } is not a Project, or a part of the file is missing. If you have a copy, open that.
# The file looks like a Project, but breaks a rule of the format.
project-open-broken = { $file } is damaged or was not written by Spurwerk. If you have a copy, open that.
# A pre-release is a version for testing. Such versions do not read one another's files. $version is its number.
project-open-other-pre-release = { $file } was saved by version { $version }. Versions for testing open only their own files.
# The file was saved by a version that came out after this one.
project-open-newer = { $file } was saved by a newer version of Spurwerk. Update Spurwerk to open it.
# Another reason, such as a drive that was removed.
project-open-unreadable = { $file } cannot be read.

## Projects that open only for viewing

# Title of the dialog that says why a Project cannot be changed.
project-read-only-title = Project opened read-only
# One part of the file is damaged. $part is settings, articles, track or attachments, which are the files that belong to notes.
project-part-damaged = { $part ->
    [settings] The settings of the Project are damaged and missing.
    [articles] The articles of the Project are damaged and missing.
    [attachments] Files that belong to notes are damaged and missing.
   *[track] The track plan is damaged and missing.
}
# One part of the file was saved by a newer version. $part is settings, articles, track or attachments, which are the files that belong to notes.
project-part-newer = { $part ->
    [settings] The settings of the Project were saved by a newer version and are missing.
    [articles] The articles of the Project were saved by a newer version and are missing.
    [attachments] Files that belong to notes were saved by a newer version and are missing.
   *[track] The track plan was saved by a newer version and is missing.
}
# One part of the file was saved by an earlier version, and this version cannot convert it.
# $part is settings, articles, track or attachments, which are the files that belong to notes.
project-part-not-migrated = { $part ->
    [settings] An earlier version saved the settings of the Project. They could not be converted and are missing.
    [articles] An earlier version saved the articles of the Project. They could not be converted and are missing.
    [attachments] An earlier version saved files that belong to notes. They could not be converted and are missing.
   *[track] An earlier version saved the track plan. It could not be converted and is missing.
}
# Below the parts that are damaged or could not be converted. The dialog then has the button "Save a copy…".
project-read-only-damaged = You can save a copy without what is missing and go on with it. The file itself stays as it is.
# Shown when a newer version of the program saved the file.
project-read-only-newer = A newer version of Spurwerk saved this file. You can look at the Project here. Update Spurwerk to change it.
# Button that saves what was read into another file. It asks for the file.
project-save-copy = Save a copy…

## Files that cannot be saved. $file is the name of the file, without its folder

# Title of the dialog that says why the Project was not saved.
project-not-saved-title = Project not saved
# The folder does not exist any more.
project-save-no-folder = The folder for { $file } does not exist. Save the Project in another folder.
# The user has no right to write the file.
project-save-denied = { $file } or its folder is protected. Save the Project in another folder or under another name.
# The disk is full.
project-save-no-space = There is no space left for { $file }. Free some space or save the Project on another drive.
# The Project is larger than the format allows.
project-save-too-large = The Project is too large for a file. { $file } was not changed.
# The user chose the file of another Project that is open.
project-save-other-project = { $file } belongs to another open Project and is not replaced. Save under another name.
# The user chose the damaged file itself for the copy.
project-save-damaged-original = { $file } is the damaged file itself and is not replaced. Save the copy under another name.
# Another reason, such as a drive that was removed.
project-save-not-written = { $file } cannot be written. Save the Project in another folder.

## Earlier versions, which the program keeps by itself, and what is left after a crash

# How long ago a version was kept. $unit is now, minutes, hours or days, $count how many of them.
version-age = { $unit ->
    [now] less than a minute ago
    [minutes] { $count ->
        [one] { $count } minute ago
       *[other] { $count } minutes ago
    }
    [hours] { $count ->
        [one] { $count } hour ago
       *[other] { $count } hours ago
    }
   *[days] { $count ->
        [one] { $count } day ago
       *[other] { $count } days ago
    }
}
# Title of the dialog that comes after a start if the program ended without saving.
recovery-title = Restore unsaved changes?
# Text of that dialog. $name is the name of the Project, $age is the text of "version-age", such as "5 minutes ago".
recovery-text = Spurwerk ended before the changes of { $name } were saved. It kept a version { $age }. The file of the Project has not been changed.
# Button of that dialog: opens the version that was kept. Also the button that puts an earlier version of the Collection in its place.
recovery-open = Restore
# Button of that dialog: closes it, and the program asks again after the next start.
recovery-later = Not now
# Title of the dialog with all versions that the program kept.
versions-title = Earlier versions
# Text above the list in that dialog.
versions-hint = A version opens as a new Project without a file. The file it comes from stays as it is.
# Shown instead of the list while there are none.
versions-empty = There are no earlier versions yet. Spurwerk keeps some while you work and whenever you save.
# Name of the list, for screen readers.
versions-list = Versions
# Title of the column with the name of the Project.
versions-project = Project
# Title of the column that says how long ago the version was kept.
versions-kept = Kept
# Title of the column that says whether the version holds changes that were never saved.
versions-changes = Changes
# Title of the dialog that lists the open Projects, and the name of the list. Its columns are those of the earlier versions: "Project" and "Changes".
projects-title = Open Projects
# Button of that dialog: goes to the selected Project.
projects-show = Show
# In the column "Changes": the Project or the version holds changes that were never saved.
versions-unsaved = Not saved
# Button that opens the selected version.
versions-open = Open
# Title of the dialog that says that the program could not keep a version.
autosave-failed-title = No version kept
# The disk is full.
autosave-no-space = There is no space left to keep versions of your Project. If the program ends now, unsaved changes are lost. Save the Project.
# The Project is larger than the format allows.
autosave-too-large = The Project is too large to keep versions of it. If the program ends now, unsaved changes are lost.
# Another reason, such as a folder without the right to write.
autosave-not-written = Spurwerk cannot write its versions of your Project. If the program ends now, unsaved changes are lost. Save the Project.
# Title of the dialog that appears when a fault of the program ended the part of it that reads and writes files.
files-lost-title = Files can no longer be used
# First paragraph of the dialog "Files can no longer be used".
files-lost = A fault in Spurwerk ended the part that reads and writes files. Until the next start, nothing can be opened, saved, imported or exported.
# Second paragraph of the dialog "Files can no longer be used". Versions are the earlier versions that the program keeps by itself.
files-lost-restart = Close Spurwerk and start it again. It then offers the last version that it kept of unsaved changes. What you changed after that is lost.

## The dialog with the settings of the Project

# Title of the dialog.
project-settings-title = Project settings
# Label of the field for the name of the layout.
project-settings-name = Name of the layout
# Explains the field for the name of the layout.
project-settings-name-hint = Stands on printed plans and lists.
# Heading of the fields for scale and gauge.
project-settings-track = Track
# Label of the choice of a usual size of models, such as H0 or N. It sets scale and gauge.
project-settings-size = Size
# Label of the choice between standard gauge and narrow gauges of the chosen size.
project-settings-line = Line
# Choice in the field "Line". $name is the name of the track, such as H0. $standard is the standard with the gauge, such as NEM 010.
line-standard-gauge = { $name }, standard gauge ({ $standard })
# Choice in the field "Line": narrow gauge from 850 mm in the original. $name is the name of the track, such as H0m. $standard is the standard with the gauge, such as NEM 010.
line-metre-gauge = { $name }, metre gauge ({ $standard })
# Choice in the field "Line": narrow gauge from 650 mm in the original. $name is the name of the track, such as H0e. $standard is the standard with the gauge, such as NEM 010.
line-narrow-gauge = { $name }, narrow gauge ({ $standard })
# Choice in the field "Line": narrow gauge from 400 mm in the original. $name is the name of the track, such as H0i. $standard is the standard with the gauge, such as NEM 010.
line-industrial-railway = { $name }, industrial railway ({ $standard })
# Choice in the field "Line": narrow gauge from 300 mm in the original. $name is the name of the track, such as H0p. $standard is the standard with the gauge, such as NEM 010.
line-park-railway = { $name }, park railway ({ $standard })
# Choice in the field "Line": American narrow gauge. $name is the name of the track, such as HOn3. $inches is the gauge of the original in inches, such as 36. $standard is the standard with the gauge, such as NMRA S-3.2.
line-inch-gauge = { $name }, { $inches }-inch gauge ({ $standard })
# Choice in the field "Line": track of large scales for models of standard and of narrow gauge. $name is the name of the track, such as LS. $standard is the standard with the gauge, such as NMRA S-3.2.
line-any-gauge = { $name }, every gauge ({ $standard })
# Stands below a field with a value of a standard. $standard is its number, such as NEM 010. $edition is the year, month or day of its edition. $date is the day on which the value was read there.
standard-origin = { $standard }, edition { $edition }, read on { $date }.
# Stands in the choices of size and line while the numbers below are none of the usual ones.
project-settings-own-value = Own value
# Label of the field for the number behind the colon of the scale, 87 for 1:87.
project-settings-scale = Scale 1:
# Label of the field for the distance between the rails.
project-settings-gauge = Gauge
# Label of the box that switches the smallest allowed radius of curves on.
project-settings-limit-radius = Limit the radius of curves
# Explains the box that switches the smallest allowed radius on.
project-settings-limit-radius-hint = Curves below the smallest radius are marked as errors on the plan.
# Label of the field for the smallest allowed radius of curves.
project-settings-minimum-radius = Smallest radius
# Heading of the fields that say when two ends of track count as joined.
project-settings-joints = Joints
# Label of the field for the greatest distance between two ends of track that are joined.
project-settings-joint-gap = Largest gap
# Label of the field for the greatest angle between two ends of track that are joined.
project-settings-joint-kink = Largest kink
# Label of a field: up to which distance the command "Join" moves track to close the gap between two ends.
project-settings-closing-gap = Gap that moving closes
# Label of a field: up to which angle the command "Join" turns track to bring two ends together.
project-settings-closing-kink = Kink that turning closes
# Heading of the fields for what helps to draw the plan.
project-settings-plan = Plan
# Label of the field for the distance between the dots behind the plan.
project-settings-grid = Grid spacing
# Stands in a field or a choice without a value.
value-not-set = Not set

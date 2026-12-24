# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

### The Catalogue: the articles that a plan is built from, and where they come from

## Programs whose files can be imported

# Name of an importer; "XTrackCAD" is the name of a program and stays as it is.
import-xtrackcad-name = XTrackCAD
# Hint below the name of the importer. "Parameter files" is XTrackCAD's own word for its lists of
# track and other articles.
import-xtrackcad-description = Reads the track from the parameter files of XTrackCAD.
# Type of file in the platform's dialog: files with the extension "xtp".
file-type-xtp = XTrackCAD parameter file

## The dialog with the data sets that were imported from other programs

# Command in the menu "File" that opens this dialog.
command-data-sets = Imported articles…
# Title of the dialog, also the name of its list for screen readers.
data-sets-title = Imported articles
# Text above the list. A data set holds the articles of one file of another program.
data-sets-hint = Each data set comes from one file of another program. It stays on this computer; Projects only refer to its articles.
# Shown instead of the list while it is empty.
data-sets-empty = Nothing is imported yet. Import a file that a program on this computer brings, such as a parameter file of XTrackCAD.
# Title of the column with the name that the file gives itself.
data-sets-name = Data set
# Title of the column with the program that the file belongs to.
data-sets-program = Program
# Title of the column with the number of articles.
data-sets-articles = Articles
# Title of the column that says whether a later import has taken the place of the data set.
data-sets-state = State
# In that column: a later import of another version has taken its place. Projects that use it still find it.
data-sets-earlier = Earlier version
# Button that asks for a file and then shows what it would bring. Also in the dialog about missing articles.
data-sets-import = Import…
# Button that removes the selected data set after a question.
data-sets-remove = Remove…
# Title of that question.
data-set-remove-title = Remove data set?
# Text of that question. $name is the name of the data set. Pieces are pieces of track.
data-set-remove-text = Every Project shows its pieces from { $name } without their track until you import the file again.
# Button of that question.
data-set-remove = Remove data set

## What an import would bring, before it changes anything

# Title of the dialog and of the platform's dialog for the file.
import-title = Import articles
# First text of the dialog. $name is the name of the data set, $count the number of articles in it.
import-found = { $count ->
    [one] { $name } holds { $count } article that can be imported.
   *[other] { $name } holds { $count } articles that can be imported.
}
# The same without any article.
import-nothing = { $name } holds no article that can be imported.
# Added where the Catalogue has the data set in another version.
import-other-version = Another version of this data set is already imported. Projects keep the version that they use.
# Added where the Catalogue has the very same data set.
import-same-version = This file is already imported.
# Added where entries cannot be read. $count is their number.
import-left-out = { $count ->
    [one] { $count } entry is left out. It comes first in the list.
   *[other] { $count } entries are left out. They come first in the list.
}
# Added where the file holds other things than track, which cannot be imported yet. $count is their number.
import-other-entries = { $count ->
    [one] { $count } entry is no track, such as a building or a vehicle, and is not imported.
   *[other] { $count } entries are no track, such as buildings and vehicles, and are not imported.
}
# Name of the list, for screen readers.
import-list = Entries
# Title of the column with the name of the entry.
import-entry = Entry
# Title of the column with the maker's number of the article.
import-number = Number
# Title of the column that says what becomes of the entry.
import-result = Result
# In that column: the entry becomes an article.
import-taken = Is imported
# In that column, for an entry that is left out: it names no scale or an unknown one. $line is the line of the file where it begins.
import-no-scale = Scale not known (line { $line })
# In that column: a line of the entry breaks the format. $line as above.
import-unreadable-entry = Not readable (line { $line })
# In that column: the parts of the track do not join. $line as above.
import-no-shape = Track has gaps (line { $line })
# Button that imports the articles. $count is their number.
import-action = { $count ->
    [one] Import { $count } article
   *[other] Import { $count } articles
}
# Short message after the import. $name is the name of the data set.
import-done = { $name } is imported.

## A file that cannot be imported

# Title of the dialog.
import-failed-title = File not imported
# The file is gone. $file is its name.
import-missing = There is no file { $file }. It may have been moved or renamed.
# The user may not read the file. $file as above.
import-denied = { $file } is protected and cannot be read.
# The content is not what the ending of the name promises. $file as above.
import-other-kind = { $file } is a file of another kind. Choose a parameter file.
# The file is over the limit of its kind. $file as above.
import-too-large = { $file } is larger than such a file can be. It is not imported.
# The system cannot read the file for another reason. $file as above.
import-unreadable = { $file } cannot be read.

## Articles that a Project refers to and this computer does not have

# Title of the dialog after the Project is opened.
missing-articles-title = Articles missing
# First text of the dialog. The names of the data sets follow, each in a paragraph of its own.
missing-articles = Some pieces show without their track, because these data sets are not on this computer:
# A data set. $name is its name, $program the program that it belongs to.
missing-data-set = { $name } ({ $program })
# The same where the Catalogue has another version of it.
missing-data-set-version = { $name } ({ $program }), imported in another version
# Last text of the dialog.
missing-articles-advice = Import the same files that the Project was planned with. The pieces stay in the Project either way.

## The Catalogue on the disk

# Title of the dialog after an import or a removal that failed.
catalogue-not-changed-title = Catalogue not changed
# Text of that dialog where the disk is full.
catalogue-no-space = There is no space left on the disk. Nothing was changed.
# Text of that dialog where the import is over the limit.
catalogue-too-large = The data set is larger than the Catalogue can hold. Nothing was changed.
# Text of that dialog for every other reason.
catalogue-not-written = Spurwerk cannot write its Catalogue. Nothing was changed.
# Title of the dialog after a start with files that cannot be used.
catalogue-unread-title = Catalogue incomplete
# $count is the number of files.
catalogue-unread = { $count ->
    [one] { $count } imported data set is damaged or comes from a newer version of Spurwerk. It is left as it is and not used. If articles are missing, import their file again.
   *[other] { $count } imported data sets are damaged or come from a newer version of Spurwerk. They are left as they are and not used. If articles are missing, import their files again.
}

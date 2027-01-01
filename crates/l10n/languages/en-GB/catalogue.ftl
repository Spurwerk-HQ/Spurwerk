# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

### The Catalogue: the articles that a plan is built from, and where they come from

## Programs whose files can be imported

# Name of an importer; "XTrackCAD" is the name of a program and stays as it is.
import-xtrackcad-name = XTrackCAD
# Hint below the name of the importer. "Parameter files" is XTrackCAD's own word for its lists of
# track and other articles.
import-xtrackcad-description = Reads the track from the parameter files of XTrackCAD.
# Name of an importer; CSV is the name of a file format and stays as it is.
import-csv-name = CSV
# Hint below the name of that importer.
import-csv-description = Reads lists of articles from CSV files.
# Name of an importer; "AnyRail" is the name of a program and stays as it is.
import-anyrail-name = AnyRail
# Hint below the name of the importer.
import-anyrail-description = Reads the articles of the track in plans of AnyRail.
# Type of file in the platform's dialog: every file from which articles can be imported.
article-file-kind = Files with articles
# Type of file in the platform's dialog: files with the extension "xtp".
file-type-xtp = XTrackCAD parameter file
# Type of file: files with the extension "cus", in which XTrackCAD keeps the articles that its user made.
file-type-cus = Own articles of XTrackCAD
# Type of file: files with the extension "xtq", in which XTrackCAD keeps its scales and basic articles.
file-type-xtq = Basic data of XTrackCAD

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
# Button that takes the selected data set out at once; the next button brings it back.
data-set-remove = Remove data set
# Button that takes the last change of the list back. $edit is that change: import or removal.
data-sets-undo = { $edit ->
    [import] Undo import
   *[removal] Undo removal
}
# Button that does the change again that was taken back last. $edit as above.
data-sets-redo = { $edit ->
    [import] Redo import
   *[removal] Redo removal
}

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
# Title of the column that says what kind of track an entry is, with its measures, or why the entry is left out.
import-track-or-reason = Track or reason
# In that column: a straight. $length is its length with the unit.
track-straight = Straight, { $length }
# In that column: a curve. $radius is its radius with the unit, $angle how far it turns with the degree sign.
track-curve = Curve, { $radius }, { $angle }
# In that column: any other track, such as a turnout. $ends is the number of its ends, $length the length of its longest way with the unit.
track-other = { $ends ->
    [one] Track with { $ends } end, { $length }
   *[other] Track with { $ends } ends, { $length }
}
# Title of the column that says what becomes of the entry.
import-result = Result
# In the column "Track or reason", for an entry that is left out: it names no scale or an unknown one. $place is "line" if the file consists of lines, and $line is the line where the entry begins.
import-no-scale = { $place ->
    [line] Scale not known (line { $line })
   *[none] Scale not known
}
# In that column: the entry breaks the format. $place and $line as above.
import-unreadable-entry = { $place ->
    [line] Not readable (line { $line })
   *[none] Not readable
}
# In that column: the parts of the track do not join. $place and $line as above.
import-no-shape = { $place ->
    [line] Track has gaps (line { $line })
   *[none] Track has gaps
}
# In that column: the file holds several pieces of track with this number, and their shapes differ, for example because one was cut.
import-other-shapes = Different shapes with this number
# In that column: the entry is flexible track, which the user bends and cuts.
import-flexible = Flexible track, has no fixed shape
# In that column: the entry only names another file, whose articles the user can import from there. $place and $line as above.
import-other-file = { $place ->
    [line] Another file, import it as well (line { $line })
   *[none] Another file, import it as well
}
# In that column: a name or a number of the entry has more characters than a Project can store. $place and $line as above.
import-long-text = { $place ->
    [line] Name or number too long (line { $line })
   *[none] Name or number too long
}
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
# The file is of a kind that no importer of articles reads, or its content is not what the ending of its name promises. $file as above. "Parameter files" is XTrackCAD's own word.
import-foreign-file = { $file } holds no articles that Spurwerk can import. It reads parameter files of XTrackCAD and plans of AnyRail.
# Another version of the other program wrote the file. $file as above, $version is the version of the format.
import-unread-version = { $file } has version { $version } of its format, which Spurwerk does not read.
# The content contradicts itself. $file as above.
import-damaged = { $file } is damaged and cannot be imported.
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
# The same for data sets that come with Spurwerk. $count as above; it follows the text above where both happen.
catalogue-shipped-unread = { $count ->
    [one] { $count } data set that comes with Spurwerk cannot be used, so its articles are missing. The log says why. Install Spurwerk again to repair it.
   *[other] { $count } data sets that come with Spurwerk cannot be used, so their articles are missing. The log says why. Install Spurwerk again to repair them.
}

## The panel "Catalogue"

# Text of the panel while it holds no article. A button below it opens the imported data sets.
catalogue-empty = The Catalogue holds no articles yet. Import a file that another program brings, such as a parameter file of XTrackCAD.
# Name of the field that searches the articles; it shows while the field is empty.
catalogue-search = Search articles
# Name of the button in the search field that takes the typed text away.
catalogue-clear-search = Clear search
# Below the search field: how many articles match the search and the filters.
catalogue-results = { $count ->
    [one] { $count } article
   *[other] { $count } articles
}
# Label of the list that chooses for which scale and gauge articles are shown.
catalogue-size = Size
# First option of the list of sizes: articles of every scale and gauge.
catalogue-size-all = All sizes
# A size of track in the list. $scale is its usual name or ratio, such as "H0" or "1:64", $gauge its gauge with the unit.
catalogue-size-name = { $scale }, { $gauge }
# A scale without a usual name.
catalogue-scale = 1:{ $ratio }
# A scale of American models with its usual name. $name is the name, such as HO, which looks like the H0 of Europe. $ratio is the number behind the colon, such as 87.1.
catalogue-scale-name = { $name } (1:{ $ratio })
# Label of the list that chooses the brand whose articles are shown, and title of the column with the brand.
catalogue-brand = Brand
# First option of the list of brands: articles of every brand.
catalogue-brand-all = All brands
# Name of the table of articles for screen readers.
catalogue-articles = Articles
# Title of the column with the article number.
catalogue-number = Number
# Title of the column with the name of the article.
catalogue-name = Name
# Above the table, while the open Project can only be looked at.
catalogue-read-only = This Project is read-only, so nothing can be placed.
# Above the table, while the active layer is hidden or locked.
catalogue-no-layer = The active layer is hidden or locked. Choose another one in the panel “Layers” to place track.
# Above the table, after the user chose an article that the Project already uses in another version, which this computer does not have.
catalogue-other-version = The Project uses another version of this article, which is missing here. Import that version to place more of them.

## The details of an article

# Button above the table of articles. It opens the dialog with everything that is known about the current article.
article-details = Details…
# Title of that dialog. $number is the number of the article.
article-title = Article { $number }
# Name of the table in the dialog, for screen readers.
article-values = Properties of the article
# Title of the column that names the property, such as "Radius".
article-property = Property
# Title of the column with the value of the property.
article-value = Value
# Title of the column that says whether the value is confirmed.
article-certainty = Status
# Title of the column that says where the value comes from.
article-source = Source
# Name of a row: the number under which the article is sold, with its brand.
article-number = Article number
# Name of a row: a number that the article had earlier, with its brand.
article-former-number = Former number
# Name of a row: the name of the article.
article-name = Name
# Name of a row: the track system of the maker that the article belongs to.
article-system = Track system
# In the column "Value": the value and how far an article may differ from it, both with their unit.
article-with-tolerance = { $value } ± { $tolerance }
# In the column "Value": no source states the value.
article-unknown = Not known
# In the column "Value": such an article cannot have the value.
article-inapplicable = Does not apply
# In the column "Status": the value still waits for its confirmation.
article-provisional = Provisional
# In the column "Status": a second look confirmed the value.
article-confirmed = Confirmed
# In the column "Source": a printed or published source. $title is its title, $edition its edition or issue.
article-source-edition = { $title }, { $edition }
# Title of the column with the day on which the value was last compared with its source.
article-checked = Checked

## The measures of track, as rows of that dialog

# How long the track is from end to end.
measure-length = Length
# The length of the track that crosses.
measure-crossing-length = Length of the crossing track
# The radius of the centre line.
measure-radius = Radius
# The radius of the inner of two curves.
measure-inner-radius = Inner radius
# The radius of the outer of two curves.
measure-outer-radius = Outer radius
# How far the track turns, or the angle between two tracks.
measure-angle = Angle
# How far the inner of two curves turns.
measure-inner-angle = Inner angle
# How far the outer of two curves turns.
measure-outer-angle = Outer angle
# The way from the end of a turnout to the place where its curve begins.
measure-lead = Way to the curve
# The diameter of the bridge of a turntable.
measure-diameter = Diameter
# The angle between two neighbouring tracks at a turntable.
measure-division = Angle between tracks
# The distance between two neighbouring tracks at a transfer table.
measure-spacing = Distance between tracks
# How many tracks lead to a transfer table.
measure-tracks = Number of tracks
# The side to which the track leads away.
measure-side = Side

# Command in the menu "File". It opens the dialog update-title.
command-update-articles = Update articles…
# Title of the dialog that shows which articles of the Project the Catalogue holds in another version.
update-title = Update articles
# Text of the dialog when there is nothing to update.
update-nothing = The Project uses every article as the Catalogue offers it, or the Catalogue does not hold it. Such articles stay as they are.
# Label of the choice of articles to update in the dialog update-title.
update-choice = Articles
# Option of update-choice that takes every article.
update-all = All
# Text above the list of changes in the dialog update-title when no joint comes apart.
update-no-joints = Every joint holds. Pieces stay where they are; nothing changes until you choose Update.
# Text above the list of changes in the dialog update-title. $count is the number of joints whose ends no longer meet after the update; the list names them first.
update-joints = { $count ->
    [one] One joint comes apart; it stands first. Pieces stay where they are; nothing changes until you choose Update.
   *[other] { $count } joints come apart; they stand first. Pieces stay where they are; nothing changes until you choose Update.
}
# Name of the list of changes for assistive technology.
update-list = What changes
# Heading of the column with the number of the article, or with the two pieces of a joint.
update-article = Article
# Heading of the column with the value that the Project uses now.
update-in-project = In the Project
# Heading of the column with the value that the Catalogue offers.
update-in-catalogue = In the Catalogue
# First cell of a joint that comes apart. $one and $other are the names of the two pieces.
update-pieces = { $one } and { $other }
# Property of a row of the list: how two pieces are joined.
update-joint = Joint
# Value of update-joint now.
update-joined = Joined
# Value of update-joint after the update.
update-parted = Comes apart
# Property of a row of the list: which version of the article is meant. It is used when the values of the version in the Project cannot be shown.
update-version = Version
# Value of update-version for the version that the Project uses.
update-not-here = Missing on this computer
# Value of update-version for the version of the Catalogue.
update-offered = Present
# Property of a row of the list: what the values rest on. It is used when no value changes.
update-evidence = Sources
# Value of update-evidence.
update-same-values = All values are the same
# Property of a row of the list: the length of the longest way through the piece.
update-track-length = Length of the track
# Property of a row of the list: the shape of the piece. It is used when the length stays the same.
update-shape = Shape
# Value of update-shape in the Catalogue.
update-other-shape = Other shape
# Button that takes the versions of the Catalogue into the Project.
update-apply = Update

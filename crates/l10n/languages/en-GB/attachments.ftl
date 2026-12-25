# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

### Files that belong to notes on the plan. The Project holds a copy of each file.

# Command that lists the files of the selected note.
command-attachments = Attached files…
# Title of the dialog, also the name of its list for screen readers.
attachments-title = Attached files
# Text above the list. The Project is the file of the user's layout.
attachments-hint = The Project holds a copy of each file. Whoever gets the Project gets them too.
# Shown instead of the list while it is empty.
attachments-empty = No file belongs to this note yet. The Project takes a copy of a file that you attach, such as a photo, a drawing or a manual.
# Button that asks for a file, which then belongs to the note.
attachments-attach = Attach…
# Button that opens a dialog for the title of the selected file and for what an image shows.
attachments-describe = Describe…
# Button that writes the selected file for other programs.
attachments-export = Export…
# Button that takes the selected file away from the note. It can be undone.
attachments-remove = Remove
# Title of the column, and label of the field, with what the user calls the file.
attachment-title = Title
# Title of the column with the kind of file.
attachment-kind = Kind
# Title of the column with the size of the file.
attachment-size = Size
# Title of the column with what an image shows, for people who do not see it.
attachment-alternative = Description
# In the column "Title": the user has not given one.
attachment-untitled = Untitled
# In the column "Kind".
attachment-kind-jpeg = JPEG image
# In the column "Kind".
attachment-kind-png = PNG image
# In the column "Kind".
attachment-kind-pdf = PDF document
# In the column "Kind": a file of plain text.
attachment-kind-text = Text
# In the column "Kind": a document of a word processor.
attachment-kind-document = Text document
# In the column "Kind".
attachment-kind-spreadsheet = Spreadsheet
# In the column "Kind": any other file.
attachment-kind-other = File
# The size of a file or a folder. $size is a number of kilobytes.
attachment-kilobytes = { $size } kB
# The size of a file or a folder. $size is a number of megabytes.
attachment-megabytes = { $size } MB
# In the column "Description": the user has not said yet what the image shows.
attachment-not-described = Missing
# In the column "Description": the image has no meaning of its own.
attachment-is-decorative = Decorative

# Title of the dialog for the title and the description of one file.
attachment-describe-title = Describe file
# Check box: the image has no meaning of its own, so nobody misses anything who does not see it.
attachment-decorative = The image is only decoration
# Text below that check box.
attachment-decorative-hint = Screen readers then leave it out of exported documents.
# Label of the field with the description of an image.
attachment-description = What the image shows, for people who do not see it
# Text below the fields of an image. Metadata are facts about a photo that cameras and programs store in its file.
attachment-image-metadata = The copy holds no metadata such as the place, the time or the camera.
# Text below the title of a file that is no image. Metadata are facts about a document that programs store in its file.
attachment-own-metadata = The file keeps its own metadata, for example the name of its author. Whoever gets the Project can read them.

# Title of the dialog that asks for a file to attach.
attach-title = Attach a file
# Title of the dialog that asks where to write an attached file.
attachment-export-title = Export attached file
# What the dialog for a file calls files of any kind.
any-file-kind = All files

# Title of the dialog that says why a file was not attached.
attach-failed-title = File not attached
# There is no file with the name $file.
attach-missing = There is no file { $file }. It may have been moved or renamed.
# The user may not read the file. $file as above.
attach-denied = { $file } is protected and cannot be read.
# The file is over the limit. $file as above.
attach-too-large = { $file } is larger than 50 MiB. A Project does not take it.
# There is nothing in the file. $file as above.
attach-empty = { $file } is empty.
# The file is an image that the program cannot free of its metadata. $file as above.
attach-image = { $file } is damaged, or the program does not know this form of image. It cannot take the metadata out, so it does not attach the image.
# The image is over the limit. $file as above.
attach-too-many-pixels = { $file } has more than 100 million pixels. Attach a smaller version of the image.
# The system cannot read the file for another reason. $file as above.
attach-unreadable = { $file } cannot be read.

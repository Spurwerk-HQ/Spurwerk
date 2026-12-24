# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The dialog that asks what is exported

# Title of the dialog, and of the platform's dialog that asks for the file.
export-title = Export
# Label of the choice of what is exported and in which format.
export-what = What to export
# Button of the dialog; the platform's dialog for the file follows.
export-choose-file = Choose file…

## What can be exported

# The parts list as a CSV file, which spreadsheet programs open.
export-parts-csv-name = Parts list for spreadsheets (CSV)
# Hint below the choice.
export-parts-csv-description = Each part is a row. The columns have English names.
# The parts list as a JSON file.
export-parts-json-name = Parts list for programs (JSON)
# Hint below the choice.
export-parts-json-description = The user guide links to the description of this format.

# A plan as an SVG file.
export-svg-name = SVG for drawing programs
# Hint below the choice.
export-svg-description = The plan as lines and text that can be edited. One unit is a millimetre on paper.
# A document as a PDF file.
export-pdf-name = PDF for printing and passing on
# Hint below the choice.
export-pdf-description = Every page, with a structure that screen readers follow.

## Types of files, as the platform's dialog lists them

# Files with the extension "csv".
file-type-csv = CSV table
# Files with the extension "json".
file-type-json = JSON file
# Files with the extension "pdf".
file-type-pdf = PDF document
# Files with the extension "svg".
file-type-svg = SVG drawing

## Exports that fail. $file is the name of the file, without its folder

# Title of the dialog that says why nothing was exported.
export-failed-title = Not exported
# The folder does not exist any more.
export-no-folder = The folder for { $file } does not exist. Export into another folder.
# The user has no right to write the file.
export-denied = { $file } or its folder is protected. Export into another folder or under another name.
# The disk is full.
export-no-space = There is no space left for { $file }. Free some space or export to another drive.
# The user chose the file of the Project itself.
export-own-file = { $file } holds the Project itself and is not replaced. Export under another name.
# Another reason, such as a drive that was removed.
export-not-written = { $file } cannot be written. Export into another folder.

# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The dialog that asks what is exported

# Title of the dialog, and of the platform's dialog that asks for the file.
export-title = Export
# Label of the choice of what is exported and in which format.
export-what = What to export
# Label of the choice of the format of the file.
export-format = Format
# Label of the choice of the size of the paper, such as A4.
export-paper = Paper
# Choice of colours for the document and its preview, independent of the window theme.
export-edition = Document colours
# Default edition for reading on screen.
export-edition-dark = Dark (screen)
# White page for routine printing.
export-edition-light = Light (paper)
# White text on a black page.
export-edition-dark-contrast = Dark with high contrast
# Black text on a white page.
export-edition-light-contrast = Light with high contrast
# Label of the choice how the paper is held.
export-orientation = Orientation
# The longer side of the paper is upright.
export-portrait = Portrait
# The longer side of the paper is level.
export-landscape = Landscape
# Label of the choice of the scale of the plan on paper. Scales that need more than one page are offered only for files that can hold several.
export-scale = Scale
# A scale in that choice. $ratio is the number behind the colon.
export-scale-ratio = 1:{ $ratio }
# The same where the plan is larger than the paper and is split into parts. $pages is how many pages it takes, at least two.
export-scale-ratio-on-pages = 1:{ $ratio } on { $pages } pages
# Label of the choice of the size in pixels, shown only for a format such as PNG.
export-picture-size = Size of the picture
# A size in that choice.
export-pixels = { $width } × { $height } pixels
# Check box: the track of each layer has the colour of the layer.
export-layer-colours = Layers in their colours
# Hint below the check box.
export-layer-colours-hint = Switch this off for a printer without colour. All track is black then.
# Label of the field for the title of the Project, shown only where the Project has none.
export-document-title = Title
# Error below the field: the chosen format, a PDF, is only written with a title.
export-title-needed = Enter a title. This format is written only with one.
# Hint below the field where the format is also written without a title.
export-title-advised = Screen readers read the title first. The Project keeps it.
# Label of the single line above a calibrated track plan.
export-sheet-title = Short sheet title
# Hint under the sheet title field. This choice is local to the current export.
export-sheet-hint = This title appears above the drawing. The file keeps the full Project name.
# Error under the field when the translated sheet title needs more than one line.
export-sheet-needed = Enter a shorter title that fits on one line.
# Explanation in place of a preview when the sheet title wraps.
export-sheet-preview = The title needs more than one line. Shorten it to keep the drawing at its chosen scale.
# Preview error for a document that cannot be laid out.
export-layout-failed = The document could not be laid out. Check the language and fonts.
# Label of the choice of the language in which the exported file is written. The options are the names of languages.
export-language = Language of the file
# Label of the choice of the data that a PDF holds as a file inside it, beside its pages. The options are export-data-none and formats such as export-csv-name.
export-data = Data in the file
# The first option: the file holds only its pages.
export-data-none = None
# Hint below the choice.
export-data-hint = Other programs can take the list out of the file. PDF viewers show it as an attachment.
# Label of a box in the export dialog. When ticked, the images that the user attached to notes are printed below the plan.
export-pictures = Images of the notes
# Label of a field for the description of an image. $picture is the line above the image, such as "Image to note 3: Depot".
export-picture-description = Description: { $picture }
# Below that field: what the description is for.
export-picture-hint = Say what can be seen. Screen readers read it out. The Project keeps it.
# Below that field while it is empty and the format demands a description.
export-picture-needed = Describe the image or mark it as decoration. This format is written only then.
# Label of a box below that field. Ticked for an image that tells the reader nothing. $picture is the same as in the label of the field.
export-picture-decorative = Only decoration: { $picture }
# Error in place of the preview: no scale is small enough for the chosen paper.
export-no-fit = The plan is too large for this paper. Choose a larger one.
# In place of the preview, for a format such as CSV.
export-no-preview = This format has no pages to preview.
# Below that, for a format that has no place for some of what this Project holds. Each kind follows as a text of its own, export-loss-….
export-losses = This file cannot hold everything. It lacks:
# Warning below the format, for a CSV file. The texts follow, each as a text of its own. They come from a list that the user opened or from articles, and a spreadsheet program could take them for formulas and execute them. $count is the number of different texts.
export-formulas = { $count ->
    [one] { $count } entry looks like a formula. A spreadsheet program could execute it, so import its column as text:
   *[other] { $count } entries look like formulas. A spreadsheet program could execute them, so import their columns as text:
}
# Below the first of these texts. $count is the number of the others, at least one.
export-formulas-more = and { $count } more
# Pieces of track whose shape is unknown because their article is not on this computer. $count is their number.
export-loss-shapes = { $count ->
    [one] { $count } piece whose article is missing on this computer
   *[other] { $count } pieces whose articles are missing on this computer
}
# Pieces of track that are articles of a maker. The file calls them by maker and number but does not say that these are articles. $count is the number of pieces.
export-loss-articles = { $count ->
    [one] The article of { $count } piece; its maker and number remain as a name
   *[other] The articles of { $count } pieces; their maker and number remain as a name
}
# The name of the layout, its scale, its grid and the like.
export-loss-settings = The name and the settings of the Project
# Everything drawn on the plan beside the track. $count is their number.
export-loss-drawings = { $count ->
    [one] { $count } drawing, text or note
   *[other] { $count } drawings, texts and notes
}
# Files that the user attached to notes. $count is their number.
export-loss-attachments = { $count ->
    [one] { $count } attached file
   *[other] { $count } attached files
}
# The layers of the plan. The track of all layers is in the file, but not to which layer it belongs. $count is their number, at least two.
export-loss-layers = The division into { $count } layers

# Ends of track without a height beside others that have one. $count is their number.
export-loss-heights = { $count ->
    [one] The hint that the height of { $count } end is unknown; other programs take it for 0
   *[other] The hint that the heights of { $count } ends are unknown; other programs take them for 0
}
# Pieces of track on roadbed or without visible sleepers. $count is their number.
export-loss-beds = { $count ->
    [one] Roadbed and covered sleepers of { $count } piece
   *[other] Roadbed and covered sleepers of { $count } pieces
}
# Joints of which one rail is insulated and the other is not. $count is their number.
export-loss-rails = { $count ->
    [one] Which rail is insulated at { $count } joint
   *[other] Which rail is insulated at { $count } joints
}
# Read aloud as the name of the picture of a page. $page is its number, $pages how many there are.
export-preview = Preview of page { $page } of { $pages }
# Label of the choice of the page that the preview shows.
export-shown-page = Page in the preview
# A page in that choice. $page is its number, $pages how many there are.
export-page = { $page } of { $pages }
# Button of the dialog; the platform's dialog for the file follows.
export-choose-file = Choose file…

## What can be exported

# The plan of the track, on paper or as a picture.
export-track-plan = Track plan
# The list of the parts that the layout needs.
export-parts-list = Parts list
# The parts of the list that the user has opened from a file.
export-listed-parts = Parts from the file
# What the plan needs beside what that list holds.
export-parts-comparison = Comparison of plan and file

## The formats

# A list as a CSV file, which spreadsheet programs open.
export-csv-name = CSV for spreadsheets
# Hint below the choice.
export-csv-description = Each part is a row. The columns have English names.
# A list as a JSON file.
export-json-name = JSON for programs
# Hint below the choice.
export-json-description = The user guide links to the description of this format.
# A plan as an SVG file.
export-svg-name = SVG for drawing programs
# Hint below the choice.
export-svg-description = The plan as lines and text that can be edited. One unit is a millimetre on paper.
# A plan as a PNG file.
export-png-name = PNG for web pages and messages
# Hint below the choice.
export-png-description = The plan as a picture that every device can show.
# The track plan as a file of the Open Model Railroad Interchange Format, which several programs for planning and running a layout read. "OMRIF" is its short name.
export-omrif-name = OMRIF for other track programs
# Hint below the choice.
export-omrif-description = The track with its joints, heights and insulated sections, without what is drawn beside it.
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
# Files with the extension "png".
file-type-png = PNG picture
# Files with the extension "svg".
file-type-svg = SVG drawing

## The end of an export. $file is the name of the file, without its folder

# Message at the corner of the window that goes by itself.
export-done = { $file } is exported.
# Title of the dialog that says why nothing was exported.
export-failed-title = Not exported
# The folder does not exist any more.
export-no-folder = The folder for { $file } does not exist. Export into another folder.
# The user has no right to write the file.
export-denied = { $file } or its folder is protected. Export into another folder or under another name.
# The disk is full.
export-no-space = There is no space left for { $file }. Free some space or export to another drive.
# The user chose the file of a Project that is open.
export-open-project = { $file } holds an open Project and is not replaced. Export under another name.
# Another reason, such as a drive that was removed.
export-not-written = { $file } cannot be written. Export into another folder.

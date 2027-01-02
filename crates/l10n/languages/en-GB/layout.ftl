# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Opening a layout of another program as a Project

# Name of the component that reads the layouts of XTrackCAD, a program for planning track. "XTrackCAD" is its name.
import-xtrackcad-layout-name = XTrackCAD layouts
# Hint below the name of that component.
import-xtrackcad-layout-description = Opens layouts of XTrackCAD as Projects.
# Type of file: files with the extension "xtc".
file-type-xtc = XTrackCAD layout
# Type of file: files with the extension "xtce", which hold a layout with the pictures and documents that belong to it.
file-type-xtce = XTrackCAD layout with attachments
# Type of file: files with the extension "xti", to which XTrackCAD exports a part of a layout.
file-type-xti = XTrackCAD part of a layout
# Type of file: files with the extension "bkp" or "ckp", in which XTrackCAD saves a layout by itself.
file-type-xtc-backup = XTrackCAD backup of a layout

# Name of the component that reads the plans of WinTrack, a program for planning track. "WinTrack" is its name.
import-wintrack-name = WinTrack plans
# Hint below the name of that component.
import-wintrack-description = Opens plans of WinTrack as Projects.
# Type of file: files with the extension "tra".
file-type-tra = WinTrack plan

# Name of the component that reads the plans of AnyRail, a program for planning track. "AnyRail" is its name.
import-anyrail-layout-name = AnyRail plans
# Hint below the name of that component.
import-anyrail-layout-description = Opens plans of AnyRail as Projects.
# Type of file: files with the extension "any".
file-type-any = AnyRail plan

# Name of the component that reads plans in the Open Model Railroad Interchange Format, which several programs write. "OMRIF" is its short name.
import-omrif-name = OMRIF plans
# Hint below the name of that component.
import-omrif-description = Opens plans that other programs exported as OMRIF as Projects.
# Type of file: files with the extension "omrif", opened and exported.
file-type-omrif = OMRIF plan

# Command in the menu "File". It asks for a file of another program and shows the dialog layout-title.
command-import-layout = Import layout…
# Title of the platform's dialog for the file and of the dialog that shows what the file holds.
layout-title = Import layout
# Type of file in the platform's dialog: every layout of another program that can be opened.
layout-file-kind = Layouts of other programs

## What the file holds, before anything becomes a Project

# First text of the dialog. $name is the name of the layout, $count the number of its pieces of track.
layout-found = { $count ->
    [one] { $name } holds { $count } piece of track.
   *[other] { $name } holds { $count } pieces of track.
}
# The same if nothing of the layout can be opened.
layout-empty = { $name } holds nothing that can be imported.
# The same if the layout only holds drawings, texts and notes.
layout-only-drawings = { $name } holds no track, but drawings or notes.
# Second text: the Catalogue holds every piece as an article of a maker.
layout-all-articles = All of it refers to articles of the Catalogue.
# Second text: the Catalogue holds some pieces as articles. $count is their number.
layout-some-articles = { $count ->
    [one] { $count } piece refers to an article of the Catalogue. All others become free track of the same shape.
   *[other] { $count } pieces refer to articles of the Catalogue. All others become free track of the same shape.
}
# Second text: the Catalogue holds none of the pieces.
layout-no-articles = None of it refers to an article of the Catalogue. It becomes free track of the same shape.
# Added where the file does not name the makers' articles, but the program derived some from its numbers. $count is the number of pieces.
layout-suggestions = { $count ->
    [one] The file does not name articles of makers. For { $count } piece its number suggests one. The list names it.
   *[other] The file does not name articles of makers. For { $count } pieces their numbers suggest one. The list names them.
}
# Check box below that. Checked, the suggested articles count as if the file named them.
layout-confirm = Use the suggested articles
# Hint below the check box.
layout-confirm-hint = Check some of them first. A piece becomes the article only if the Catalogue has it in the same shape.
# Added where the file names articles that the Catalogue does not hold. "Imported articles" is the command command-data-sets.
layout-advice = To have more articles recognised, cancel, import them with File > Imported articles, and import the layout again.
# Added where something in the file is wrong or missing. $count is the number of places.
layout-problems = { $count ->
    [one] { $count } place in the file needs your attention. It comes first in the list.
   *[other] { $count } places in the file need your attention. They come first in the list.
}
# In place of the first text if the file holds vehicles, but nothing of a layout. $name is its name.
layout-only-vehicles = { $name } holds no layout, but vehicles. You can add them to your Collection.
# Name of the list, for screen readers.
layout-list = Contents of the file
# Title of the column that names something in the file.
layout-entry = In the file
# Title of the column that says how often the file has it.
layout-count = Count
# Title of the column that says what becomes of it.
layout-result = Result
# Button that opens the layout as a new Project. Nothing is written to the disk.
layout-open = Open as Project
# Button in its place if the file only holds vehicles. Opens the dialog vehicle-import-title.
layout-choose-vehicles = Choose vehicles…

## The first column of that list

# A place in the file. $line is the number of the line.
layout-line = Line { $line }
# A place in a file without lines. $number counts its objects from 1.
layout-object = Object { $number }
# In place of layout-line for what concerns the whole file.
layout-whole-file = Whole file
# Pieces of track with the maker's $number and the $name in the file.
layout-piece = { $number } – { $name }
# Pieces of track and the article that they probably are. $piece is their name in the file, $brand the maker, $number the article number.
layout-suggested = { $piece }, probably { $brand } { $number }
# Pieces of track that the file does not name.
layout-nameless = Track without a name
# Locomotives, carriages and wagons in the file.
layout-vehicles = Vehicles
# Heights that belong to no end of track, such as those of buildings.
layout-heights = Heights beside the track
# What the file says about vehicles beside their name and size: what they cost, how worn they are, when they were bought and serviced.
layout-vehicle-values = Prices, condition and dates of vehicles
# Signals, sensors, switch motors and blocks.
layout-controls = Signals and control
# Lines, areas, dimensions and texts.
layout-drawings = Drawings and texts
# Notes on the plan.
layout-notes = Notes
# Marks on the plan at the places of buildings, trees and other objects that the file names by a number alone.
layout-markers = Markers for buildings and other objects
# Lines and texts that cannot be seen, such as a line without a length.
layout-unseen-drawings = Drawings with nothing to see
# The width and height of the timber that the benchwork of the layout is made of.
layout-timber = Sizes of benchwork timber
# A frame around a text.
layout-text-frames = Frames of texts
# The font and the size of texts.
layout-text-look = Font and size of texts
# Lines and areas that let what lies below them shine through.
layout-transparency = Transparency of lines and areas
# How track is drawn: its own colour, the width of its rails, marks for its centre.
layout-track-look = Look of track
# Settings of a layer beyond name, colour, visibility and lock.
layout-layer-settings = Settings of layers
# Pictures and documents that the file holds beside the layout.
layout-attachments = Pictures and documents in the file
# The size of the room or of the plan.
layout-room = Size of the room
# What part of the plan the other program shows.
layout-view = View of the plan
# Anything else that has no name here.
layout-other = Other contents

## The last column of that list

# The pieces refer to an article.
layout-recognised = Article of the Catalogue
# The Catalogue has an article with this number, but of another shape.
layout-other-shape = Free track; the article has another shape
# The Catalogue has no article with this number.
layout-unknown = Free track; the article is not in the Catalogue
# The file names no article.
layout-free = Free track
# The file only says where the ends of the piece are, so the program drew the track between them.
layout-derived = Free track, drawn between its ends
# Drawings, texts and notes that the Project keeps.
layout-taken-over = Is taken over
# This has no place in a Project yet.
layout-left-out = Is left out
# The vehicles of the file: after this dialog another one asks which of them go into the Collection.
layout-vehicles-offered = You choose them for the Collection next
# The same if the Collection can only be read.
layout-vehicles-left-out = Are left out; the Collection cannot be changed
# No track can join the ends of the piece, or they lie too far apart for a plan.
layout-unshaped = No track fits the ends; the piece is left out
# A note names a document on the computer of its author. $name is the name of the file.
layout-missing-document = Its document { $name } is not in the file; attach it to the note
# The end of the file is missing.
layout-cut-off = The file ends too early; the rest is missing
# $scale is the name of the scale in the file.
layout-unknown-scale = The scale { $scale } is not known; set it in the Project settings
# The file says neither scale nor gauge.
layout-no-scale = No scale or gauge; set them in the Project settings
# The file tells a gauge that no track can have, such as zero or a kilometre.
layout-no-gauge = The gauge in the file makes no sense; set it in the Project settings
# A text, note or name in the file has more than 10,000 characters, the most that a Project stores.
layout-cut-text = A text is too long; everything after 10,000 characters is missing
# The article number or name of a piece or drawing has more than 10,000 characters. The piece or drawing itself is kept.
layout-long-label = The name of the article is too long and is left out
# The file does not say where some ends of a piece are. $count is their number.
layout-missing-ends = { $count ->
    [one] The place of { $count } end is unknown; the piece lacks it
   *[other] The places of { $count } ends are unknown; the piece lacks them
}
# An entry that breaks the format.
layout-damaged = Not readable; the entry is left out
# $kind is the word with which the entry begins.
layout-unknown-kind = Entries of the kind { $kind } are not known; it is left out
# An end of track names a neighbour that is not there.
layout-loose-end = The end is joined to nothing; it stays open
# Two joined ends do not lie at the same place. $gap is the distance between them with its unit.
layout-gap = Two joined ends lie { $gap } apart; they stay joined
# The ways through a piece do not begin and end at its ends.
layout-broken-ways = The track misses its ends; it is drawn between them again

## A layout that cannot be opened

# The file is no layout of a program whose layouts can be opened. $file is its name.
layout-foreign-file = { $file } is no layout that Spurwerk can import. It reads layouts of XTrackCAD, plans of WinTrack and AnyRail, and OMRIF plans.

# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Why a command cannot start now. Shown in a tooltip beside the greyed item of a menu and read out by screen readers after its name

# The command "Undo".
obstacle-nothing-to-undo = Nothing has been changed yet.
# The command "Redo".
obstacle-nothing-to-redo = Nothing has been undone.
# The command "Open Projects…", which goes from one open Project to another.
obstacle-one-project = No other Project is open.
# The command "Save as…" for a Project from a newer version of the program: a copy would lose what this version cannot read.
obstacle-newer-parts = A newer version of Spurwerk wrote this Project, and a copy would lose what this version cannot read.
# An import or export that this build of the program was made without.
obstacle-not-in-build = This build of Spurwerk cannot do that.
# Every command that changes the Project, while the Project is open for viewing only.
obstacle-read-only = This Project can only be looked at.
# The commands that change the Collection, the user's own vehicles, while its file is damaged or from another version of the program.
obstacle-collection-read-only = The Collection cannot be changed.
# Every command that works on the track plan. "Plan" is the name of a workspace, shown as a tab.
obstacle-other-workspace = Works only in the workspace Plan.
# The command "Paste".
obstacle-nothing-copied = Nothing has been copied yet.
# Commands that add something to the plan. New objects lie on the active layer.
obstacle-no-layer = Every layer is hidden or locked, so none takes new objects.
# Commands for the selected objects.
obstacle-nothing-selected = Select something on the plan first.
# Commands that change the selected objects.
obstacle-selection-locked = Something in the selection is locked, or its layer is.
# Commands that need the shape of the selected objects. An article is a product of a track maker.
obstacle-article-missing = The article of a selected piece is missing here, so its shape is unknown.
# Commands for which no better reason is known.
obstacle-other-selection = Does not work with this selection.
# The command "Select all".
obstacle-empty-plan = The plan holds nothing to select.
# The commands "Select connected track" and "Select up to the turnouts" with only drawing objects selected.
obstacle-needs-track = Select a piece of track.
# The command "Select shortest way".
obstacle-needs-way = Select two pieces that track connects.
# The command "Select same articles".
obstacle-needs-article = Select a piece from the Catalogue.
# The command "Lock".
obstacle-all-locked = The selection is locked already.
# The command "Unlock".
obstacle-none-locked = Nothing in the selection is locked.
# The commands "Add straight" and "Add curve".
obstacle-needs-free-end = Select one piece with a free end, or nothing at all.
# The command "Change shape…".
obstacle-needs-free-track = Select one piece of free or flexible track.
# The command "Change length…".
obstacle-needs-straights = Select straight track, one piece or several that are joined.
# The command "Slide turnout…".
obstacle-needs-turnout = Select one turnout.
# The command "Separate", which parts the selected pieces from all other track.
obstacle-joined-to-nothing = The selection is joined to no other track.
# The command "Parallel track…".
obstacle-needs-plain-track = Select track that is no turnout or crossing.
# The command "Easement…", which makes the way from a straight into an arc gradual.
obstacle-needs-arc = Select a straight and an arc, or two arcs, that are joined. Both have to be free or flexible track.
# The command "Join".
obstacle-needs-two-free-ends = Select two pieces that each have a free end.
# The command "Cut in the middle".
obstacle-needs-one-way = Select one piece that is no turnout or crossing.
# The command "Make one piece".
obstacle-needs-joined-track = Select two joined pieces of free track, or two of the same flexible track.
# The commands "Align in a row", "Align in a column" and "Align directions".
obstacle-needs-two = Select at least two objects.
# The command "Change drawing object…".
obstacle-needs-drawing = Select one drawing object.
# The command "Open link" for a note on the plan.
obstacle-needs-link = Select one note that has a link.
# The command "Attached files…" for a note on the plan.
obstacle-needs-files = Select one note. If you cannot change it, it has to hold files.

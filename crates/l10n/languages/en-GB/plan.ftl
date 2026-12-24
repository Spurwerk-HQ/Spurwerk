# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The plan of the layout and the pieces of track on it

# Name of the drawing of the layout, read by screen readers.
plan-canvas = Plan

# Name of a piece of track, in lists and for screen readers. $kind is its kind, $number a number that the program gave it. "Easement" is track whose curve gets tighter evenly; "bent" is track in any other shape.
piece-name = { $kind ->
    [straight] Straight { $number }
    [curve] Curve { $number }
    [turnout] Turnout { $number }
    [flex] Flex track { $number }
    [easement] Easement { $number }
    [bent] Bent track { $number }
   *[other] Track piece { $number }
}
# Name of a piece of track that is an article of a manufacturer. $article is the number of the article, such as 24611; $kind and $number are those of "piece-name".
piece-name-with-article = { piece-name }, { $article }

# Said by screen readers about a piece of track that is selected.
piece-selected = Selected
# Said by screen readers about a piece of track that is locked against changes.
piece-locked = Locked
# Said by screen readers about a piece of track that is selected and locked against changes.
piece-selected-and-locked = Selected, locked

# Label beside the pointer while pieces are dragged. $right and $up are how far they have moved, with the unit, negative to the left and down.
plan-moved = Right { $right }, up { $up }
# Label beside the pointer while dragged pieces are about to join the end of another. $angle is how far they turn for it, $gap the distance that closes, with the unit.
plan-joining = Joins: turn { $angle }°, gap { $gap }
# Label beside the pointer while a straight is drawn. $length is its length with the unit.
plan-drawn-straight = Straight: { $length }
# Label beside the pointer while a curve is drawn. $length is its length and $radius its smallest radius, both with the unit.
plan-drawn-curve = Curve: { $length }, radius { $radius }

## Commands for the plan, in the menus "Edit" and "View"

# Command that selects every piece of the plan except those on hidden or locked layers.
command-select-all = Select all
# Command that takes the selected pieces of the plan away.
command-delete = Delete
# Command that locks the selected pieces against changes.
command-lock = Lock
# Command that lets the selected pieces be changed again.
command-unlock = Unlock
# Command that shows the plan larger.
command-zoom-in = Zoom in
# Command that shows the plan smaller.
command-zoom-out = Zoom out
# Command that shows the plan in its real size on the screen.
command-zoom-full-size = Zoom to 100 %
# Command that shows the whole plan.
command-zoom-fit = Zoom to fit

## The panel "Objects", a table of everything in the plan

# Shown instead of the table while the plan has nothing in it.
objects-empty = The plan is empty.
# Title of the column with the names of the objects, such as "Straight 2".
objects-name = Name
# Title of the column with the layer of the plan that each object lies on.
objects-layer = Layer
# Name of a layer of the plan that the user gave no name. $number is a number that the program gave it.
layer-without-name = Layer { $number }
# Title of the column that says what is special about an object, such as "Locked".
objects-state = State
# State of a piece of track whose article this computer does not have, so that its shape is unknown.
objects-missing = Article missing
# State of a piece of track that is locked against changes and whose article this computer does not have.
objects-missing-and-locked = Article missing, locked

## The panel "Inspector", a form with the values of the selected objects

# Shown instead of the form while nothing is selected.
inspector-empty = Select something in the plan to see its values.
# Heading of the form while several objects are selected. $count is how many.
inspector-several = { $count ->
    [one] { $count } object
   *[other] { $count } objects
}
# Name of the first part of the form, with the measures of the track.
inspector-track = Track
# Length of a piece of track along its longest way.
inspector-length = Length
# Length of all selected pieces of track together.
inspector-total-length = Total length
# Radius of a curve of track, up to the middle of the track.
inspector-radius = Radius
# Angle by which a curve of track turns.
inspector-angle = Angle
# The least radius that a piece of track has along its way.
inspector-smallest-radius = Smallest radius
# Heading of the part of the form that says where the object lies.
inspector-position = Position
# How far the start of the object lies to the right of the origin of the plan.
inspector-x = X
# How far the start of the object lies above the origin of the plan.
inspector-y = Y
# Direction of the track at its start, 0 to the right and 90 to the top of the plan.
inspector-direction = Direction
# Heading of the part of the form with the joints between the object and the track beside it.
inspector-joints = Joints
# Label of the choice of what a joint does. $number is the number of the end of the object, from 1.
inspector-joint = End { $number }
# The joint conducts in both rails.
joint-conducting = Conducting
# The joint is insulated in the left rail, seen in the direction in which the track leaves the object.
joint-insulated-left = Left rail insulated
# The joint is insulated in the right rail, seen in the direction in which the track leaves the object.
joint-insulated-right = Right rail insulated
# The joint is insulated in both rails.
joint-insulated-both = Both rails insulated
# Heading of the part of the form with the layer and the lock.
inspector-arrangement = Arrangement
# The layer of the plan on which the object lies.
inspector-layer = Layer
# Check box: the object cannot be moved, changed or deleted.
inspector-locked = Locked

## The menu "Track"

# Tool in the menu "Track": the mouse selects and moves pieces.
command-tool-select = Select and move
# Tool in the menu "Track": the mouse draws new track.
command-tool-draw = Draw track
# Tool in the menu "Track": a click cuts a piece of track in two.
command-tool-cut = Cut track
# Command that adds a straight at the free end of the selected piece.
command-add-straight = Add straight
# Command that adds a curve to the left at the free end of the selected piece.
command-add-curve-left = Add curve to the left
# Command that adds a curve to the right at the free end of the selected piece.
command-add-curve-right = Add curve to the right
# Command that joins the free ends of the two selected pieces, with new track between them if they are apart.
command-join-track = Join
# Command that parts the selected pieces from all track that they are joined to.
command-separate-track = Separate
# Command that cuts the selected piece in its middle.
command-halve-track = Cut in the middle
# Command that makes one piece of track of the two that are selected.
command-merge-track = Make one piece

## What the checks of the plan find

# How bad a finding of the checks is: the layout breaks a limit or cannot work.
severity-error = Error
# How bad a finding of the checks is: the layout may not work as planned.
severity-warning = Warning
# How bad a finding of the checks is: something that is often intended, such as the end of a siding.
severity-note = Note
# Name of the marker of a finding on the plan, read by screen readers. $severity is "Error", "Warning" or "Note", $text says what was found, $pieces names the pieces of track.
finding-marker = { $severity }: { $text }, { $pieces }
# The two pieces of track that a finding is about, by their names.
finding-pieces = { $one } and { $other }
# Finding: a piece of track is curved too tightly. $radius is its smallest radius, $minimum the smallest that the user allows, both with the unit.
finding-radius = Radius { $radius } is below the minimum of { $minimum }
# Finding: two ends of track nearly meet but are not joined. $gap is their distance with the unit.
finding-gap = Gap of { $gap }
# Finding: nothing is joined to an end of track.
finding-loose-end = Free end
# Name of the check that compares radii with the minimum of the project.
check-minimum-radius-name = Minimum radius
# What the check "Minimum radius" does.
check-minimum-radius-description = Finds track with a radius below the minimum of the project.
# Name of the check that looks for ends of track without a connection.
check-loose-ends-name = Free ends and gaps
# What the check "Free ends and gaps" does.
check-loose-ends-description = Finds ends of track that nothing is joined to.

## The panel "Findings", a table of what the checks found

# Shown instead of the table while the checks find nothing.
findings-empty = The checks find nothing.
# Title of the column that says how bad a finding is.
findings-severity = Severity
# Title of the column that says what was found.
findings-text = Finding
# Title of the column that names the pieces of track.
findings-pieces = Where

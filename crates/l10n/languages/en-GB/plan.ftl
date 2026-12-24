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

# Label beside the pointer while pieces are dragged. $right and $up are how far they have moved, negative to the left and down.
plan-movement = Right { $right } mm, up { $up } mm
# Label beside the pointer while dragged pieces are about to join the end of another. $angle is how far they turn for it, $gap the distance that closes.
plan-joint = Joins: turn { $angle }°, gap { $gap } mm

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

# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## What stands on every printed or exported document

# Title of a document. $first is the name of the Project, $second what the document is, such as "Parts list".
print-title = { $first } – { $second }
# What the document with the parts list is, in its title and in the title block.
print-parts-list = Parts list
# What the document with the plan of the track is, in its title and in the title block.
print-track-plan = Track plan
# In place of the plan, where all layers with track are hidden or there is no track.
print-plan-empty = The plan shows no track.
# Read aloud in place of the drawing. $count is how many pieces of track it shows, $width and $height are how large the layout is, with their unit.
print-plan-alternative = { $count ->
    [one] Track plan, { $width } by { $height }, with { $count } piece of track
   *[other] Track plan, { $width } by { $height }, with { $count } pieces of track
 }
# In the legend of a plan, next to a line of track.
print-legend-track = Track
# In the legend of a plan, next to the mark where two pieces of track meet.
print-legend-joint = Joint
# In the legend of a plan, next to the mark of a joint that interrupts rails electrically.
print-legend-insulated-joint = Insulated joint, thick line at the interrupted rail
# In the legend of a plan, next to a line of the grid. $spacing is the distance between two lines on the layout, with its unit.
print-legend-grid = Grid, { $spacing }
# In the title block at the foot of a page. $page is its number, $pages how many there are.
print-page = Page { $page } of { $pages }
# In the title block of a page with a plan. $ratio is the number behind the colon.
print-scale = Scale 1:{ $ratio }
# The day in the title block; $date is written as the language does.
print-date = { $date }
# Next to each other in the title block. $first is the day, $second the size of the paper, such as "A4".
print-date-and-paper = { $first } · { $second }

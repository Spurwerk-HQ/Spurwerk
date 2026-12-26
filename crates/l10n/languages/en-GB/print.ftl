# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## What stands on every printed or exported document

# Title of a document. $first is the name of the Project, $second what the document is, such as "Parts list".
print-title = { $first } – { $second }
# What the document with the parts list is, in its title and in the title block.
print-parts-list = Parts list
# What the document with the parts of a list from a file is, in its title and in the title block. $file is the name of the file.
print-listed-parts = Parts from { $file }
# What the document is that shows what the plan needs beside what the list from the file $file holds, in its title and in the title block.
print-parts-comparison = Plan compared with { $file }
# What the document with the plan of the track is, in its title and in the title block.
print-track-plan = Track plan
# In place of the plan, where all layers with track are hidden or there is no track.
print-plan-empty = The plan shows no track.
# Read aloud in place of the drawing. $count is how many pieces of track it shows, $width and $height are how large the layout is, with their unit.
print-plan-alternative = { $count ->
    [one] Track plan, { $width } by { $height }, with { $count } piece of track
   *[other] Track plan, { $width } by { $height }, with { $count } pieces of track
 }
# Read aloud in place of the drawing, where the user wrote texts on the plan. $count is how many pieces of track it shows, $width and $height are how large the layout is, with their unit, and $texts are the texts, separated by semicolons.
print-plan-alternative-with-texts = { $count ->
    [one] Track plan, { $width } by { $height }, with { $count } piece of track. Texts on the plan: { $texts }
   *[other] Track plan, { $width } by { $height }, with { $count } pieces of track. Texts on the plan: { $texts }
 }
# Above the drawing of the whole plan, where the plan itself follows in several parts on pages of their own. $ratio is the number behind the colon.
print-plan-overview = Overview of the parts, scale 1:{ $ratio }
# Above a part of a plan that is larger than its paper. $number is the number of the part, $parts how many there are, $row and $column say where it lies, counted from the top left.
print-plan-part = Part { $number } of { $parts }, row { $row }, column { $column }
# Read aloud in place of a part of the plan. $number is the number of the part, $parts how many there are, $count is how many pieces of track reach into it.
print-plan-part-alternative = { $count ->
    [one] Part { $number } of { $parts } of the track plan, with { $count } piece of track
   *[other] Part { $number } of { $parts } of the track plan, with { $count } pieces of track
 }
# Read aloud in place of a part of the plan on which the user wrote texts. The values as above, and $texts are the texts, separated by semicolons.
print-plan-part-alternative-with-texts = { $count ->
    [one] Part { $number } of { $parts } of the track plan, with { $count } piece of track. Texts on it: { $texts }
   *[other] Part { $number } of { $parts } of the track plan, with { $count } pieces of track. Texts on it: { $texts }
 }
# The heading above the user's notes, which follow a plan as a numbered list.
print-notes = Notes
# A note of the user in the list below a plan. $text is what the user wrote, $link the address of the web page that the note leads to.
print-note-with-link = { $text } ({ $link })
# Above an image that the user attached to a note, below the list of notes. $number is the number of the note.
print-picture = Image to note { $number }
# The same where the user gave the image a title. $title is that title.
print-picture-with-title = Image to note { $number }: { $title }
# In the legend of a plan, next to a line of track.
print-legend-track = Track
# In the legend of a plan, next to the mark where two pieces of track meet.
print-legend-joint = Joint
# In the legend of a plan, next to the mark of a joint that interrupts rails electrically.
print-legend-insulated-joint = Insulated joint
# In the legend of a plan, next to a dashed line of track that cannot be seen from above, as in a tunnel.
print-legend-hidden-track = Hidden track
# In the legend of a plan, next to a line of track between two thin lines, the edges of the bridge that it lies on.
print-legend-bridge = Track on a bridge
# In the legend of a part of a plan, next to the cross that lies on the same place of the next part. The number beside a cross is that of the other part.
print-legend-alignment = Glue mark, next part
# In the legend of a plan, next to the crossed square that stands for a piece of track whose article is not installed.
print-legend-placeholder = Missing article
# In the legend of a plan, next to the cross that marks the place of a note. The number beside a cross on the plan leads to the text in the list of notes.
print-legend-note = Note with its number
# In the legend of a plan, next to the diamond that marks the place of something from another program, such as a building, which that program names by a number alone.
print-legend-marker = Object from another program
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

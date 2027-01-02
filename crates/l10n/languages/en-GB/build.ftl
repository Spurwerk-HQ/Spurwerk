# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The parts that a layout needs

# Shown in the panel "Parts" while the plan holds no track.
parts-empty = The plan has no track that needs parts.
# Button below that text; it goes to the workspace "Plan", where track is laid.
parts-show-plan = Go to the plan
# Label of the field above the list that says for which track it counts. Keep it short.
parts-of = Parts for
# In that field: the track of all layers. The other choices are the names of the layers.
parts-of-all = All layers
# In that field: only the track that is selected in the plan.
parts-of-selection = Selection
# Shown instead of the list while the field says "Selection" and no track is selected.
parts-none-selected = No track is selected.
# Shown instead of the list while the chosen layer holds no track.
parts-none-on-layer = This layer has no track.
# Title of the column with how many of a part are needed.
parts-quantity = Quantity
# Title of the column with what a part is called.
parts-name = Part
# Title of the column with the article number of a part.
parts-number = Number
# Title of the column with the brand of a part.
parts-brand = Brand
# Title of the column with how much track is laid of a part, for track that is cut to length.
parts-length = Track laid
# How many of a part are needed, alone in a cell.
part-quantity = { $count }
# In place of how many of a part are needed, where the length in which it is sold is not known.
part-quantity-unknown = Unknown
# Name of a track article that has no name of its own.
part-article = Track article
# Name of a flex track article that has no name of its own.
part-flex = Flex track
# Name of an article whose data belongs to another program. $tool is the program, such as XTrackCAD, $collection what the data is called there.
part-of-third-party = Article from { $tool }, { $collection }
# Name of an article of which the Project's file lost everything.
part-lost = Unknown article
# Name of all the track for which no article is chosen.
part-free-track = Track without an article
# Name of the small metal parts that connect the rails of two pieces of track. $system is the track system that they belong to.
part-rail-joiner-of = Rail joiner for { $system }
# The same where the pieces belong to no common track system, or to none that is known.
part-rail-joiner-any = Rail joiner, system unknown
# Name of the small plastic parts that hold two rails together and keep them apart electrically. $system as above.
part-insulated-rail-joiner-of = Insulated rail joiner for { $system }
# The same where the pieces belong to no common track system, or to none that is known.
part-insulated-rail-joiner-any = Insulated rail joiner, system unknown
# In place of the article number of a rail joiner that is not known.
part-number-unknown = Unknown

## The parts of a list from a file

# Command in the menu "File" that asks for a file with parts.
command-import-parts = Import parts list…
# Shown in the panel "Parts from a file" while no list is open.
parts-file-empty = Import a CSV file with articles and quantities. You see it here beside the parts of the plan and can compare both.
# Button in that panel that asks for a file.
parts-file-import = Import…
# Button in that panel that puts the list away. The file stays.
parts-file-close = Close list
# Above the list. $file is the name of the file. The parts of the plan are in another panel.
parts-file-source = From { $file }, not from the plan
# Label of the field above the list. Keep it short.
parts-file-view = Show
# In that field: only what the file holds.
parts-file-view-list = List of the file
# In that field: what the plan needs beside what the file holds.
parts-file-view-comparison = Comparison with the plan
# Title of the column with how many of an article the plan needs. Keep it short.
parts-needed = Needed
# Title of the column with how many of an article the file holds. Keep it short.
parts-held = In file
# Title of the column with the difference between both.
parts-balance = Difference
# In that column: the file holds fewer than the plan needs. $count is how many more are needed.
balance-missing = { $count ->
        [one] { $count } missing
       *[other] { $count } missing
    }
# In that column: the file holds as many as the plan needs.
balance-exact = As needed
# In that column: the file holds more than the plan needs. $count is how many are too many.
balance-spare = { $count ->
        [one] { $count } left over
       *[other] { $count } left over
    }
# Below the comparison. $count is the number of parts of the plan that cannot be compared.
comparison-gaps = { $count ->
        [one] { $count } part of the plan has no article number and is not compared.
       *[other] { $count } parts of the plan have no article number and are not compared.
    }

## What a parts list holds, before it is opened

# Title of the dialog and of the platform's dialog for the file.
parts-list-title = Import parts list
# Label of the field for the column with what the parts are called.
parts-list-name = Name of the part
# Choice in that field: the file has no such column.
parts-list-no-name = Not in the file
# Shown instead of the list until every field has a value.
parts-list-incomplete = Say which columns hold the number and the quantity, and name the brand. Then you see here what the file holds.
# Shown when no row names a part.
parts-list-nothing = No part can be read in this file.
# Paragraph above the list. $count is the number of rows whose article is known.
parts-list-matched = { $count ->
        [one] The article of { $count } row is in the Catalogue or in the plan.
       *[other] The articles of { $count } rows are in the Catalogue or in the plan.
    }
# Paragraph above the list. $count is the number of rows whose article is not known.
parts-list-unmatched = { $count ->
        [one] The article of { $count } row is unknown. It stays in the list with the text of the file.
       *[other] The articles of { $count } rows are unknown. They stay in the list with the text of the file.
    }
# Paragraph above the list. $count is the number of rows that name an article that stands in an earlier row.
parts-list-repeated = { $count ->
        [one] { $count } row names an article again. Its quantity is added.
       *[other] { $count } rows name an article again. Their quantities are added.
    }
# Button that opens the list. $count is the number of its articles.
parts-list-action = { $count ->
        [one] Open list with { $count } article
       *[other] Open list with { $count } articles
    }
# In the column "Result": what stands in the row is no whole number of pieces. $line is its line in the file.
part-row-quantity = No whole quantity (line { $line })
# In that column: neither the Catalogue nor the plan has such an article.
part-row-unknown = Unknown article
# In that column: the Catalogue or the plan has the article.
part-row-known = Known article
# In that column: the quantity goes to the row in the line $line, which names the same article.
part-row-added = Added to line { $line }

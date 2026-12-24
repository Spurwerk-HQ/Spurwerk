# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## The parts that a layout needs

# Shown in the panel "Parts" while the plan holds no track.
parts-empty = The plan has no track that needs parts.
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

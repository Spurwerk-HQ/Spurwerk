# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Accessories: the panel in which turnouts and other accessories are switched by their address

# Label of the field above the accessories for the DCC address of an accessory, such as a turnout.
accessory-address = Accessory address
# Hint below the field. $first and $last are the lowest and the highest address.
accessory-address-hint = { $first } to { $last }
# Error below the field when no accessory can have the address. $first and $last are the lowest and
# the highest address.
accessory-address-error = Enter a whole number from { $first } to { $last }.
# Error below the field when the accessory is in the panel already. $address is the DCC address.
accessory-address-taken = Accessory { $address } is already in the panel.
# Button beside the field that adds the accessory with that address to the panel.
accessory-take = Add
# In the panel instead of the accessories while nothing connected can switch any.
accessory-no-station = No connected command station can switch accessories.
# In the panel below the field while it holds no accessory.
accessory-none = Enter the address of a turnout to switch it.
# Title of an accessory in the panel and its name for assistive technology. $address is the DCC
# address.
accessory-name = Accessory { $address }
# Button that sets a turnout so that the way goes straight on. A signal shows proceed then.
accessory-straight = Straight
# Button that sets a turnout so that the way branches off. A signal shows stop then.
accessory-diverging = Diverging
# How an accessory is set, as the command station reported it. $position is "straight", "diverging"
# or "unknown".
accessory-state = { $position ->
    [straight] Reported: straight
    [diverging] Reported: diverging
   *[unknown] Position unknown
}
# The same while the accessory was told to switch and has not reported it yet. $position is what was
# reported last, $target is "straight" or "diverging".
accessory-switching = { $position ->
    [straight] { $target ->
        [straight] Reported: straight, told again: straight
       *[diverging] Reported: straight, told: diverging
    }
    [diverging] { $target ->
        [straight] Reported: diverging, told: straight
       *[diverging] Reported: diverging, told again: diverging
    }
   *[unknown] { $target ->
        [straight] Position unknown, told: straight
       *[diverging] Position unknown, told: diverging
    }
}
# Button that takes an accessory out of the panel. The accessory stays as it is.
accessory-remove = Remove
# Above the accessories, read aloud at once: the command station no longer answers.
accessory-lost = Connection lost. Spurwerk cannot switch accessories and does not know how they are set.
# Above the accessories: the emergency stop is triggered and not released.
accessory-stopped = The emergency stop is active. Release it to switch accessories again.
# Above the accessories: the track has no power, from which most accessory decoders are fed.
accessory-no-power = Track power is off. Accessories that are fed from the track do not move.

## Feedback: the panel with everything that the detectors report

# In the panel while nothing connected reports feedback.
feedback-no-station = No connected command station reports feedback.
# Name of the field above the table that filters it, also shown in the field while it is empty.
feedback-search = Filter feedback
# Name of the button in that field that empties it.
feedback-search-clear = Clear filter
# Below the field. $shown is the number of rows in the table, $count the number without the filter.
feedback-results = { $shown } of { $count } shown
# In place of the table when nothing matches the filter.
feedback-no-match = Nothing matches the filter.
# Title of the column that names the input or the locomotive.
feedback-source = Source
# Title of the column with what is reported.
feedback-state = State
# Title of the column by which the table is sorted, for assistive technology. $column is the title.
feedback-ascending = { $column }, sorted ascending
# The same for the reverse order.
feedback-descending = { $column }, sorted descending
# What assistive technology says of the row that the user chose.
feedback-selected = Selected
# An input of a feedback module, as in "Input 1.3" for the third one of the first module. $module and
# $contact are its numbers. Keep it short: the column is narrow.
feedback-input = Input { $module }.{ $contact }
# A locomotive whose decoder told its address. $address is the DCC address.
feedback-locomotive = Locomotive { $address }
# State of an input: a vehicle is on its track.
feedback-occupied = Occupied
# State of an input: nothing is on its track.
feedback-free = Free
# State of an input that the command station has not reported yet.
feedback-unknown = Unknown
# State of a locomotive whose decoder answers through RailCom, without a known place.
feedback-railcom = Detected
# The same when the place is known. $module and $contact are the numbers of the input there.
feedback-railcom-at = At input { $module }.{ $contact }

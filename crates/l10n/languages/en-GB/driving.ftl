# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Throttles: the panel in which locomotives are driven by hand

# Label of the field above the throttles for the DCC address of a locomotive.
throttle-address = Locomotive address
# Hint below the field. $first and $last are the lowest and the highest address.
throttle-address-hint = { $first } to { $last }
# Error below the field when no locomotive can have the address. $first and $last are the lowest and
# the highest address.
throttle-address-error = Enter a whole number from { $first } to { $last }.
# Error below the field when the locomotive has a throttle already. $address is the DCC address.
throttle-address-taken = Locomotive { $address } already has a throttle.
# Button beside the field that adds a throttle for the locomotive with that address.
throttle-take = Drive
# In the panel instead of the throttles while nothing connected can drive locomotives.
throttle-no-station = No connected command station can drive locomotives.
# In the panel below the field while no locomotive is driven.
throttle-none = Enter the address of a locomotive to drive it.
# Title of a throttle and its name for assistive technology. $address is the DCC address.
throttle-name = Locomotive { $address }
# Name of the control for the speed, read by assistive technology only.
throttle-speed = Speed
# The speed in large digits. $percent is the share of the highest speed.
throttle-readout = { $percent } %
# The speed step below the speed. $step and $last are whole numbers.
throttle-step = Step { $step } of { $last }
# The value of the speed control for assistive technology. $percent is the share of the highest speed,
# $step the speed step and $last the highest one.
throttle-speed-value = { $percent } %, step { $step } of { $last }
# In place of the speed in large digits while the command station has not reported it.
throttle-readout-unknown = –
# Below the speed, and read as the value of the speed control, while the speed is not known.
throttle-speed-unknown = Speed unknown
# Label above the choice between backwards and forwards.
throttle-direction = Direction
# Option of the direction: the rear end leads. Also read aloud after the user chose it.
throttle-reverse = Reverse
# Option of the direction: the front end leads. Also read aloud after the user chose it.
throttle-forward = Forward
# Button that stops this one locomotive at once. The emergency stop for everything is another control.
throttle-stop = Stop
# Name of the group of the function buttons, read by assistive technology only.
throttle-functions = Functions
# Label of a function button, such as F0. $number is the number of the function.
throttle-function = F{ $number }
# Button that removes the throttle.
throttle-let-go = Let go
# Hint below the button while it is not available.
throttle-let-go-hint = Bring the locomotive to a stop first.
# Read aloud after the user added a throttle. $address is the DCC address.
throttle-said-taken = Throttle for locomotive { $address } added
# Read aloud after the user stopped the locomotive with its button or the space bar. $address is the
# DCC address.
throttle-said-stop = Locomotive { $address } told to stop
# Read aloud after the user switched a function on. $function is the label of its button.
throttle-said-on = { $function } on
# Read aloud after the user switched a function off. $function is the label of its button.
throttle-said-off = { $function } off
# Why a throttle does nothing, read aloud at once: the command station no longer answers.
throttle-lost = Connection lost. Spurwerk cannot control this locomotive, and it may still be moving.
# Why the locomotive does not drive: the emergency stop is triggered and not released.
throttle-stopped = The emergency stop is active. Release it to drive again.
# Why only the button "Stop" works: the command station has not reported the state of the locomotive.
throttle-unknown = The command station has not reported this locomotive yet. Until then you can only stop it.
# Why the locomotive does not drive: the track has no power.
throttle-no-power = Track power is off, so the locomotive does not move.

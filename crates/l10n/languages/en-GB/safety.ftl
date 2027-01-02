# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Track power: the control at the trailing end of the row above the panels

# Name of the control that shows and switches the power of all connected command stations. Read by
# assistive technology only.
track-power = Track power
# State label of the control: no track has power. Shown with a warning symbol.
track-power-off = Track power off
# The same state where the window is too narrow for the whole label.
track-power-off-short = Off
# State label of the control: every track has power.
track-power-on = Track power on
# The same state where the window is too narrow for the whole label.
track-power-on-short = On
# State label of the control until every command station confirms that it switched the power on.
track-power-switching-on = Switching track power on…
# The same state where the window is too narrow for the whole label.
track-power-switching-on-short = Switching on…
# Very narrow power control. Waiting for confirmation that power is on.
track-power-switching-on-compact = On…
# State label of the control until every command station confirms that it switched the power off.
track-power-switching-off = Switching track power off…
# The same state where the window is too narrow for the whole label.
track-power-switching-off-short = Switching off…
# Very narrow power control. Waiting for confirmation that power is off.
track-power-switching-off-compact = Off…
# State label of the control: some of the connected command stations have power on. Shown with a
# warning symbol.
track-power-partly-on = Track power partly on
# The same state where the window is too narrow for the whole label.
track-power-partly-on-short = Partly on
# Very narrow power control. Some stations supply power, others do not.
track-power-partly-on-compact = Part
# State label of the control: at least one command station does not report its power. Shown with a
# warning symbol.
track-power-unknown = Track power unknown
# The same state where the window is too narrow for the whole label.
track-power-unknown-short = Unknown
# Very narrow power control. At least one station has not reported its state.
track-power-unknown-compact = ?

# Message in the dialog of notices when the operation takes no more commands.
operation-busy = The command was not carried out, because the operation has too much to do. Check the layout, then try again.

## Emergency stop: the control at the trailing end of the row above the panels, and the band that
## opens below it while the layout is stopped

# Label of the red control, and the name of the band as assistive technology reads it.
emergency-stop = Emergency stop
# Label of the red control while the layout is stopped.
emergency-stop-active = Emergency stop active
# Very narrow emergency stop beside the octagonal symbol. Pressing it always triggers a stop.
emergency-stop-short = Stop
# Title of the band, read aloud at once: the user pressed the control in a window.
emergency-stop-cause-control = Emergency stop triggered by the control on the screen.
# Title of the band, read aloud at once: the user pressed the keyboard shortcut.
emergency-stop-cause-shortcut = Emergency stop triggered by the keyboard shortcut.
# Title of the band, read aloud at once: no window reacted for three seconds.
emergency-stop-cause-window-watchdog = The app stopped responding. The watchdog triggered the emergency stop.
# Title of the band, read aloud at once: the part of the program that runs the layout did not react
# for a second.
emergency-stop-cause-runtime-watchdog = The operation of the layout stopped responding. The watchdog triggered the emergency stop.
# Title of the band, read aloud at once: the user quits the program while trains could run.
emergency-stop-cause-quitting = Quitting triggered the emergency stop.
# Title of the band, read aloud at once: the operating system ends the program, because the user signs
# out or the computer shuts down.
emergency-stop-cause-system-end = The end of the session triggered the emergency stop.
# Title of the band, read aloud at once: someone stopped the layout at a command station itself, such
# as with its stop key. $name is the name that the user gave the connection to it.
emergency-stop-cause-station = Emergency stop triggered at { $name }.
# Title of the band, read aloud at once: a command station no longer answers while its tracks may have
# power. $name is the name that the user gave the connection to it.
emergency-stop-cause-lost-connection = Connection to { $name } lost. This triggered the emergency stop.
# Below the title of the band, with a warning symbol, until every command station has confirmed the
# stop. The device is the command station.
emergency-stop-unconfirmed = Not every command station has confirmed the stop. Trains may still run. Use the stop on the device itself.
# Below the title of the band once every command station has confirmed the stop.
emergency-stop-complete = Confirmed: all locomotives stopped, track power off.
# Line of the band: the stop is on its way. $name is the name that the user gave the connection to a
# command station.
emergency-stop-sending = { $name }: sending
# Line of the band: the stop is written and not confirmed yet. $name is the name of the connection.
emergency-stop-sent = { $name }: sent
# Line of the band: the command station has stopped the layout. $name is the name of the connection.
emergency-stop-confirmed = { $name }: confirmed
# Line of the band, read aloud at once: the command station does not answer. $name is the name of the
# connection.
emergency-stop-lost = { $name }: lost. No confirmation. Use the stop on the device itself.
# Line of the band while the program is connected to nothing.
emergency-stop-no-station = No command station is connected.
# Button of the band. The track power stays off afterwards.
emergency-stop-release = Release emergency stop
# Short message at the lower corner of the window after the user has released the stop, when every
# command station has confirmed it and says that the track power is off.
emergency-stop-released = Emergency stop released. Track power is off.
# The same short message when nothing proves that the track power is off.
emergency-stop-released-only = Emergency stop released.
# Title of the band that stays after the release while a command station has not confirmed the stop,
# read aloud at once. The device is the command station.
emergency-stop-released-unconfirmed = Emergency stop released, but not confirmed by every command station. Trains may still run. Use the stop on the device itself.
# Button of that band. It only closes the band; the command station still gets the stop later.
emergency-stop-close-warning = Close warning
# Keyboard-focusable list of full emergency stop messages in a small window.
emergency-stop-details = Stop details
# Short button label in the stop band. Releases the stop without switching on power.
emergency-stop-release-short = Release
# Short button label to dismiss the warning after release.
emergency-stop-close-short = Close
# Fixed summary when all stations have confirmed the stop.
emergency-stop-confirmed-short = OK
# Fixed warning when confirmation is missing. Trains may still move.
emergency-stop-pending-short = Risk
# Short summary when no command station is connected.
emergency-stop-none-short = None

## Status bar: the row at the bottom of the main window while a command station is connected

# Name of the bar. Read by assistive technology only.
status-bar = Status
# The command station stops the layout by itself when the program crashes or the connection breaks.
# $name is the name that the user gave the connection.
connection-watchdog-on = { $name }: connection watchdog on
# The command station could stop the layout by itself, but does not say that it will. Shown with a
# warning symbol. $name is the name of the connection.
connection-watchdog-off = { $name }: connection watchdog not on
# The command station goes on when the program crashes or the connection breaks. $name is the name of
# the connection.
connection-watchdog-none = { $name }: no connection watchdog
# The command station no longer answers. Shown with a warning symbol. $name is the name of the
# connection.
connection-lost = { $name }: connection lost
# Shown with a warning symbol while a track has power and the layout could only be stopped in the
# window: no stop key of a command station counts as within reach.
no-stop-input = No emergency-stop input outside the app is enabled

## Quitting: the question before the program lets go of a layout whose tracks may have power

# Title of the dialog.
quit-stops-title = Stop the layout and quit?
# What happens when the user quits. Trains must not go on without the program.
quit-stops-layout = Quitting stops the whole layout: all locomotives stop and track power goes off.
# Button that stops the layout at once and closes the program when every command station has confirmed.
quit-stop = Stop and quit

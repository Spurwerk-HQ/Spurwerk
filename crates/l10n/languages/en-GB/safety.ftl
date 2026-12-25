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
# State label of the control until every command station confirms that it switched the power off.
track-power-switching-off = Switching track power off…
# The same state where the window is too narrow for the whole label.
track-power-switching-off-short = Switching off…
# State label of the control: some of the connected command stations have power on. Shown with a
# warning symbol.
track-power-partly-on = Track power partly on
# The same state where the window is too narrow for the whole label.
track-power-partly-on-short = Partly on
# State label of the control: at least one command station does not report its power. Shown with a
# warning symbol.
track-power-unknown = Track power unknown
# The same state where the window is too narrow for the whole label.
track-power-unknown-short = Unknown

# Message in the dialog of notices when the operation takes no more commands.
operation-busy = The command was not carried out, because the operation has too much to do. Check the layout, then try again.

## Emergency stop: the control at the trailing end of the row above the panels, and the band that
## opens below it while the layout is stopped

# Label of the red control, and the name of the band as assistive technology reads it.
emergency-stop = Emergency stop
# Label of the red control while the layout is stopped.
emergency-stop-active = Emergency stop active
# Title of the band, read aloud at once: the user pressed the control in a window.
emergency-stop-by-control = Emergency stop triggered by the control on the screen. All locomotives stopped, track power off.
# Title of the band, read aloud at once: the user pressed the keyboard shortcut.
emergency-stop-by-shortcut = Emergency stop triggered by the keyboard shortcut. All locomotives stopped, track power off.
# Title of the band, read aloud at once: no window reacted for three seconds.
emergency-stop-by-window-watchdog = The app stopped responding. The watchdog stopped all locomotives and switched the track power off.
# Title of the band, read aloud at once: the part of the program that runs the layout did not react
# for a second.
emergency-stop-by-runtime-watchdog = The operation of the layout stopped responding. The watchdog stopped all locomotives and switched the track power off.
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
# Short message at the lower corner of the window after the user has released the stop.
emergency-stop-released = Emergency stop released. Track power is off.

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
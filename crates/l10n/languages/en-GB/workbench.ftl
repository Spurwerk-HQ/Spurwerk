# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

## Workspaces: the activities the main window is divided into

# Name of the workspace for the track plan, heights, wiring and scenery. Shown as a tab.
workspace-plan = Plan
# What the workspace "Plan" is for. Shown in the workspace while it is empty and in the component list.
workspace-plan-description = Draw the track plan and design heights, wiring and scenery

# Name of the workspace for test runs without real trains. Shown as a tab.
workspace-simulate = Simulate
# What the workspace "Simulate" is for. Shown in the workspace while it is empty and in the component list.
workspace-simulate-description = Run trains on the virtual layout

# Name of the workspace for lists, documents and commissioning. Shown as a tab.
workspace-build = Build
# What the workspace "Build" is for. Shown in the workspace while it is empty and in the component list.
workspace-build-description = Get lists, templates and documents for building the layout

# Name of the workspace for rolling stock, decoders and maintenance. Shown as a tab.
workspace-manage = Manage
# What the workspace "Manage" is for. Shown in the workspace while it is empty and in the component list.
workspace-manage-description = Look after rolling stock, decoders and maintenance

# Name of the workspace for the control panel, throttles and automation. Shown as a tab.
workspace-operate = Operate
# What the workspace "Operate" is for. Shown in the workspace while it is empty and in the component list.
workspace-operate-description = Control trains, turnouts, routes and signals

## Menu bar and commands

# Name of the menu bar for screen readers.
menu-bar = Menu bar

# Title of the first menu, with the commands for files and for the program itself.
menu-file = File

# Item in the menu of the program on macOS that hides the windows of Spurwerk. Use the word that macOS uses in every program.
menu-hide = Hide Spurwerk

# Item in the menu of the program on macOS that hides the windows of all other programs. Use the words that macOS uses in every program.
menu-hide-others = Hide Others

# Item in the menu of the program on macOS that shows the windows of all programs again. Use the words that macOS uses in every program.
menu-show-all = Show All

# Notice at the start on macOS when the system does not take the menus. The window shows them instead.
menu-bar-refused = macOS did not take the menus. You find them at the top of the window.

# Title of the menu that chooses what the window shows.
menu-view = View

# Name of the row of tabs that switches between the workspaces, for screen readers.
workspaces = Workspaces

# Command that opens the settings. $platform is windows, macos or linux, each with a name of its own.
command-settings = { $platform ->
    [linux] Preferences
    [macos] Settings…
   *[windows] Settings
}

# Command in the menu "View" and in the menu of a panel. It opens a dialog when there are several monitors. $state is "full" while the window fills a monitor and "normal" otherwise.
command-full-screen = { $state ->
    [full] Leave full screen
   *[normal] Full screen…
}

# Title of the last menu, with the command that opens the user guide.
menu-help = Help

# Command that opens the user guide in the web browser, and title of the dialog that says why it does not open.
command-guide = User guide

# Shown when the user guide is not where the program was installed.
guide-missing = The user guide is missing in this installation. Install Spurwerk again to get it back.

# Shown when no web browser opened the user guide. $file is the path of the page.
guide-not-opened = No program opened the user guide. Open this file in a web browser: { $file }

# Command that ends the program.
command-quit = Quit

## Panels: the views and tools that the user arranges in the window

# Title of the panel with the plan of the layout.
panel-track-plan = Track plan
# What belongs in the panel "Track plan". Shown in the panel while it is empty.
panel-track-plan-description = The plan of the layout is drawn here

# Title of the panel with the objects of the plan as a table.
panel-objects = Objects
# What belongs in the panel "Objects". Shown in the panel while it is empty.
panel-objects-description = Lists everything in the plan

# Title of the panel with the values of what is selected.
panel-inspector = Inspector
# What belongs in the panel "Inspector". Shown in the panel while it is empty.
panel-inspector-description = Shows the values of the selection

# Title of the panel with the diagram on which turnouts, routes and signals are operated.
panel-control-panel = Control panel
# What belongs in the panel "Control panel". Shown in the panel while it is empty.
panel-control-panel-description = Turnouts, routes and signals are operated here

# Title of the panel with the controls for driving trains.
panel-throttles = Throttles
# What belongs in the panel "Throttles". Shown in the panel while it is empty.
panel-throttles-description = Trains are driven here

# Title of the panel in which turnouts and other accessories are switched by their address.
panel-accessories = Accessories
# What belongs in the panel "Accessories". Shown in the panel while it is empty.
panel-accessories-description = Turnouts and other accessories are switched here by their address

# Title of the panel with everything that the detectors of the track report.
panel-feedback = Feedback
# What belongs in the panel "Feedback". Shown in the panel while it is empty.
panel-feedback-description = Lists what the detectors on the track report

# Title of the panel with the messages between the program and the command stations.
panel-monitor = Protocol monitor
# What belongs in the panel "Protocol monitor". Shown in the panel while it is empty.
panel-monitor-description = Shows what Spurwerk sends to the command stations and what they answer

# Title of the panel with the parts that the layout needs.
panel-parts = Parts
# What belongs in the panel "Parts". Shown in the panel while it is empty.
panel-parts-description = Lists what the layout needs

# Title of the panel with the documents for building the layout.
panel-documents = Documents
# What belongs in the panel "Documents". Shown in the panel while it is empty.
panel-documents-description = Holds templates and plans for building

# Title of the panel with the vehicles of the collection.
panel-rolling-stock = Rolling stock
# What belongs in the panel "Rolling stock". Shown in the panel while it is empty.
panel-rolling-stock-description = Lists every vehicle

# Title of the panel with the decoders in the vehicles and their settings.
panel-decoders = Decoders
# What belongs in the panel "Decoders". Shown in the panel while it is empty.
panel-decoders-description = Shows the decoders and their settings

# Name of a row of panel titles, of which one panel is shown at a time, for screen readers.
panel-titles = Panels

# Name of the button that opens the menu of a panel. $panel is the title of the panel.
panel-menu = Menu of { $panel }

# Name of the line between two panels, which the user moves to change their sizes, for screen readers. $panel is the title of the panel before the line.
panel-separator = Size of { $panel }

# Item in the menu of a panel that opens a dialog in which the user says where the panel goes.
panel-move = Move to…

# Item in the menu of a panel that gives the panel a window of its own.
panel-float = Float

# Title of the dialog that moves a panel. $panel is the title of the panel.
panel-move-title = Move { $panel }

# Label of a list in the dialog that moves a panel: the window it goes to.
panel-move-window = Window

# Label of a list in the dialog that moves a panel: the panel it goes next to.
panel-move-beside = Panel there

# Label of a list in the dialog that moves a panel: how it lies to the panel chosen above.
panel-move-side = Position

# Choice in the list "Position": in the same place as the other panel, one shown at a time.
panel-side-same = In the same group

# Choice in the list "Position": to the left of the other panel.
panel-side-left = Left of it

# Choice in the list "Position": to the right of the other panel.
panel-side-right = Right of it

# Choice in the list "Position": above the other panel.
panel-side-above = Above it

# Choice in the list "Position": below the other panel.
panel-side-below = Below it

# Button that moves the panel to the chosen place.
panel-move-confirm = Move

# Name of the main window in the list of windows that a panel can go to.
main-window = Main window

# Adds another panel to a list of panel titles, which names a floating window. $panels is the list so far, $panel is the title of the next panel.
panel-list = { $panels }, { $panel }

# Title of a floating window. $panels lists the titles of its panels. Spurwerk is the name of the program.
panel-window-title = { $panels } – Spurwerk

# Shown in the main window when every panel is in a window of its own.
panels-all-float = Every panel is in a window of its own. Close such a window to bring its panels back.

# Name of the notice that comes up when a panel gets a window of its own while a screen reader is in use, for screen readers.
floating-notice = Floating window

# The notice that comes up when a panel gets a window of its own while a screen reader is in use. "Move to…" is the item of the panel's menu.
floating-notice-text = Screen readers cannot read the new window yet. Close it, or use “Move to…” in the panel’s menu, to bring the panel back into the main window.

# Button of a notice that keeps it from coming up again.
notice-never-again = Don’t show again

## Notices

# Title of a dialog at the start that lists what the program runs without, such as a damaged settings file.
notices-title = Started with problems

# Button that closes a dialog and has no other effect.
dialog-close = Close

# Button that closes a dialog without doing what the dialog is for.
dialog-cancel = Cancel

## Full screen: a window that fills a monitor

# Title of the dialog that asks which monitor the window fills, and its button that does it.
full-screen-title = Full screen

# Label of the list of monitors in the dialog "Full screen".
full-screen-monitor = Monitor

# Says below the list of monitors how they are numbered.
full-screen-order = Monitors are counted from left to right.

# A monitor in the list of the dialog "Full screen". $number counts from 1, $width and $height are its size in pixels.
monitor-name = Monitor { $number } ({ $width } × { $height })

# The monitor in the list of the dialog "Full screen" that shows the window now. $number counts from 1, $width and $height are its size in pixels.
monitor-name-here = Monitor { $number } ({ $width } × { $height }), here

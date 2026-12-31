# The workbench {#the-workbench}

The main window has a menu bar at the top, a tab for each workspace below it, and the panels of the
current workspace in the rest of the window. On macOS the menus are in the menu bar of the screen.

On Windows and Linux, Tab reaches the menu bar in one step in the tab order. F10 or the left Alt
key also takes you there. If you open a menu with a click or tap, select a command before
pressing Enter. Escape takes you back to the previous focus when you leave the menu.

In standard drop-down lists, press Down on the last option to reach the first. Press Up on the
first option to reach the last. To dismiss the list without choosing an option, press Escape or
click and release outside it.

## Workspaces {#workspaces}

A workspace holds the panels for one kind of work.

| Workspace | What it is for | Keys on Windows and Linux |
|---|---|---|
| Plan | Draw the track plan and design heights, wiring and scenery | Ctrl+1 |
| Simulate | Run trains on the virtual layout | Ctrl+2 |
| Build | Get lists, templates and documents for building the layout | Ctrl+3 |
| Manage | Look after rolling stock, decoders and maintenance | Ctrl+4 |
| Operate | Control trains, turnouts, routes and signals | Ctrl+5 |

Choose a workspace by its tab, in the menu *View* or with its keys. On macOS, hold ⌘ instead of
Ctrl.

## Stop the layout {#emergency-stop}

The red control *Emergency stop* is at the top right of every window. It stops all locomotives and
switches the track power off on every connected command station. There are three ways to trigger it:

- press the red control
- press Shift+Esc
- press Pause, if your keyboard has the key

The keys work wherever you are in Spurwerk, also in a dialog or while you type. The dialogs of your
system for opening and saving files would take the keys, so they do not open while a command station is
connected.

A band below the control then says what triggered the stop and what each command station does. Trains
may still run until it says that the stop is confirmed. Use the stop on the device itself if that does
not happen at once, or if the band says *lost* for a command station.

Choose *Release emergency stop* in the band when the layout is safe again. The track power stays off
and no train moves until you switch the power on and drive. If a command station has not confirmed the
stop, a warning stays after the release. It goes when the command station answers again and confirms the
stop. You can also choose *Close warning*. The command station still gets the stop when it answers
again.

### If Spurwerk stops responding {#watchdog}

While a command station is connected, Spurwerk watches over itself. It triggers the emergency stop when
its windows do not respond for three seconds, or when the operation of the layout does not respond for
one second. On Windows, a system menu that stays open for three seconds has the same effect.

Some command stations also stop the layout by themselves when Spurwerk is gone. The bar at the bottom
of the window says for each of them:

- *connection watchdog on*: it stops the layout by itself.
- *connection watchdog not on*: it could, but does not say that it will.
- *no connection watchdog*: the trains go on when Spurwerk or the connection fails.

The bar also warns *No emergency-stop input outside the app is enabled* while a track has power and no
stop key of a command station is known to be within your reach. Then only Spurwerk itself can stop the
layout, so keep the plug of the command station's power supply within reach.

Spurwerk also triggers the emergency stop when

- the connection to a command station is lost while its tracks have power or may have it. The command
  station that no longer answers cannot be told, so use the stop on the device itself. It gets the
  stop as soon as it answers again.
- someone stops the layout with the stop key of a command station
- you quit Spurwerk while the track power is on. Spurwerk asks you first, and only after that whether to save
  your changes. If you quit it from the Dock of macOS, it does not ask.
- you sign out or shut the computer down while the track power is on. Spurwerk does not ask then, and
  the computer waits only a few seconds. Better stop the layout yourself before that.

A computer that goes to sleep watches over nothing. Stop the layout before that.

On macOS, the first press or click may only close a menu that is open in the menu bar. Press
Shift+Esc again until Spurwerk shows the stop, and keep another way to stop the layout within reach.

The emergency stop works only while your computer, Spurwerk and the connection to the command station
work. Keep the stop key of the command station within reach. What else it cannot do is on the page
[Safety](safety.md).

## Arrange the panels {#panels}

Every panel has a header with its title and a button for its menu.
If a workspace or panel tab shows a short title or just its icon, rest the pointer on it to read the full title.

- **Move a panel with the mouse:** drag its title to another place. Spurwerk marks where it will go.
- **Move a panel with the keyboard:** open the menu of the panel and choose *Move to…*. Then choose
  the window, the panel it goes next to and the position.
- **Change the size:** drag the line between two panels, or go to the line with Tab and press the
  arrow keys.
- **Go from panel to panel:** press F6, or Shift+F6 to go back.

Spurwerk remembers the arrangement of each workspace.

## Give a panel a window of its own {#floating}

Choose *Float* in the menu of the panel, for example to show it on a second monitor. Close the
window to bring the panel back into the main window. A floating window belongs to its workspace and
is hidden while you work in another one.

Use the arrow keys to move between table cells. Whether you hear the row number and total depends on your system and screen reader.

Screen readers cannot read a floating window yet. Keep panels in the main window if you use one.

On Linux with Wayland, the desktop decides where a window appears, so Spurwerk cannot put windows
back in their places. You also cannot drop a panel from one window on another in every desktop; use
*Move to…* instead. If you turn on *Run through XWayland* in the preferences, windows return to
their places from the next start on. Text can then look blurred on a desktop with a fractional
scale.

## Fill a monitor {#full-screen}

Choose *View > Full screen…*, or press F11 on Windows and Linux. If you have several monitors, a
dialog asks which one to use. The same command ends full screen.

## Change the shortcuts {#shortcuts}

1. Open the settings with *File > Settings*. On Linux, they are called *Preferences*.
2. Choose the tab *Shortcuts*.
3. Choose a command and press its new keys. Delete removes a shortcut, Esc keeps it.

Spurwerk refuses keys that another command or the system needs. The keys of the emergency stop stop
the layout here too. *Restore all shortcuts* brings the original ones back.

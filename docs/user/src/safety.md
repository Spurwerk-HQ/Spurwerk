# Safety {#safety}

Read this page before you let Spurwerk drive real trains.

**Spurwerk is not a safety device.** It is a program on a computer, and a computer can fail at any
moment. The protection of the layout itself stays the last line: the short-circuit protection of the
command station and the boosters, and a way to cut the power by hand.

This version of Spurwerk cannot connect to a command station yet. The page already holds for the first
version that can.

## Keep a physical stop within reach {#physical-stop}

Always have something within reach that stops the layout without the computer:

- the stop key of the command station or of a throttle that is plugged into it, or
- the plug or the switch of the power supply of the tracks.

Try it before the first train runs. Never leave a layout alone while the track power is on.

## Use the emergency stop in a small window {#short-labels}

When space is tight and the system text is very large, *Emergency stop* reads *Stop*.
The *Track power* control shows a short status such as *On* or *Off*. Both controls keep the
full text size. Assistive technology still receives their full names.

Pressing *Stop* triggers the emergency stop immediately. Pressing it again never releases the stop.
The band below the button shows whether the command stations have confirmed the stop. In a narrow
band, this status, its symbol and the *Release* button stay in view. Choose *Release* only when the
layout is safe again.

Scroll through *Stop details* to read the cause of the stop, the reports from each command station
and any warnings. Press Tab until you reach *Stop details*, or use F6 to reach *Release* and then
press Shift+Tab. Once *Stop details* has focus, use Page Up and Page Down to scroll.

## What the emergency stop cannot do {#limits}

[The emergency stop](workbench.md#emergency-stop) of Spurwerk takes a path of its own through the
program, so that a busy or hanging part of Spurwerk does not hold it up. It still cannot help in these
cases:

- **The computer hangs, crashes or loses its power.** Then nothing sends the stop. Only a command station
  with a connection watchdog that is on stops the layout by itself.
- **The connection is cut.** The command station cannot be told. It gets the stop only when it answers
  again.
- **The command station does not obey**, because it is defective or does something else.
- **A locomotive runs on.** A stop needs its way too. A decoder with an energy store can go on for a
  moment without track power, and a decoder that did not understand the command goes on until the power
  is off.
- **Something else is in danger**, such as a hand under a lifting bridge or a wagon that rolls down a
  grade without a locomotive.

Do not trust a position or an occupied track that Spurwerk shows more than your own eyes. It knows only
what the command station reports.

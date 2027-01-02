# Drive trains {#drive-trains}

The panels *Throttles*, *Accessories*, *Feedback* and *Protocol monitor* in the workspace *Operate* work
through a command station. Choose one by its title. This version of Spurwerk cannot connect to a
command station yet, so the panels are still without a function. Before you drive real trains, read
[Safety](safety.md).

## Add a throttle {#throttles}

Enter the address of a locomotive in the field *Locomotive address* and press Enter or choose
*Drive*. Add a throttle for every locomotive that you want to drive. All of them work at the same
time.

In a narrow panel, scroll below the speed control to find the speed, *Stop* and the direction buttons.

## Drive a locomotive {#drive}

Click the speed control or go into the throttle with Tab. Then the keys below work.

| Keys | What they do |
|---|---|
| ↑ and ↓ | Go one speed step faster or slower |
| Page Up and Page Down | Go a tenth of the full speed faster or slower |
| Home | Let the locomotive slow down and stop |
| ← and → | Choose *Reverse* or *Forward* |
| Space | Stop this locomotive at once |
| 0 to 9 | Switch the functions F0 to F9 on or off |

You can also drag the speed control, or turn the mouse wheel over it. If you change the direction
while the locomotive moves, it first slows down and stops. Set the speed again to drive on.

The large number is the speed that the command station has reported. If someone changes the speed, the
direction or a function with another controller, the throttle shows that too.

*Stop* stops only this locomotive. To stop the whole layout, use
[the emergency stop](workbench.md#emergency-stop).

## If the locomotive does not drive {#not-driving}

The throttle says why:

- **The emergency stop is active:** choose *Release emergency stop* in the red band, then switch the
  track power on.
- **The command station has not reported the locomotive yet:** wait a moment. Until then only *Stop*
  works.
- **The track power is off:** switch it on at the top of the window.
- **The connection is lost:** the locomotive may still be moving. Use the stop on the command station
  itself.

## Let a locomotive go {#let-go}

Bring the locomotive to a stop and choose *Let go* at the bottom of its throttle.

## Switch turnouts and other accessories {#accessories}

Open the panel *Accessories*. Enter the address of a turnout, a signal or another accessory in the
field *Accessory address* and press Enter or choose *Add*. Then choose *Straight* or *Diverging*. For
a signal, *Straight* means proceed and *Diverging* means stop.

If the panel is narrow, *Diverging* appears below *Straight*.

The line above the buttons shows the position that the command station has reported, not the one that
you chose. Until the command station answers, it shows both. If no answer comes within three seconds,
the position is unknown.

Many turnouts do not report their real position. The command station then reports only what it sent.
Look at the turnout itself before you run a train over it.

*Remove* takes the accessory out of the panel and does not switch it.

## See what the track reports {#feedback}

The panel *Feedback* lists every feedback input of the command station and every locomotive that
RailCom has detected. *Input 1.3* is the third input of the first feedback module.

An input is *Occupied*, *Free* or *Unknown*. It is unknown until the command station has reported it,
and again after the connection was lost. An unknown track can be occupied.

Use the search field with the magnifying glass to filter the list. In *Filter feedback*,
type *occupied* or *1.3*, for example. Click a column title to sort the list. Click it
again to reverse the order.

## See the messages on a connection {#protocol-monitor}

The panel *Protocol monitor* lists what Spurwerk sends to the command station and what it answers, the
newest message first. This helps when something does not work and you want to report it. The time is
counted in seconds since Spurwerk started. Choose a message to read it in full below the list.

Spurwerk records messages only while the panel is in view and *Record* is on, and keeps the last 5,000. If
messages come too fast, a row says how many are missing. The commands of the emergency stop do not
appear, because they take a path of their own.

Use *Filter messages* beside the magnifying glass to narrow the list.

*Save…* writes all recorded messages into a CSV file that you choose, also those that the filter hides.
The file holds the names of your connections and what you switched and drove, but no passwords and no
keys.

# Motion

> **Doc type:** Living spec — version 1b. Last reviewed: 2026-12-09.

When the UI moves, how fast, and what replaces motion when the user asks for less. Sources: the
[synthesis](../research/05-synthesis.md) §2.2 rule 7 and part 03 §7 of the research.

## 1. Tokens

| Token | Value | Used for |
|---|---|---|
| `motion.instant` | 0 ms | Everything not listed below |
| `motion.fast` | 100 ms | Small feedback: a disclosure opening, a tooltip appearing |
| `motion.normal` | 200 ms | A panel or popover opening or closing, a message sliding in |
| `motion.slow` | 300 ms | A canvas view moving to a new position, such as "zoom to fit" |
| `easing.enter` | Bézier (0, 0) (0.58, 1) | Elements arriving: fast start, slow end |
| `easing.exit` | Bézier (0.42, 0) (1, 1) | Elements leaving: slow start, fast end |
| `easing.move` | Bézier (0.42, 0) (0.58, 1) | Elements moving from one place to another |

Nothing lasts longer than 300 ms; part 03 §7 of the research finds that 500 ms already drags.

Delays are not motion; they set how long something waits or stays:

| Token | Value | Used for |
|---|---|---|
| `delay.tooltip` | 500 ms | Before a tooltip shows on hover ([12](12-components-containers.md) §8) |
| `delay.toast` | 6000 ms | How long a toast stays where the platform reports no message duration ([12](12-components-containers.md) §10) |

## 2. When the UI moves

- Only to show where something came from or went, when the change would otherwise be missed.
- Never on frequent actions: hover, selection, focus, a tool change, typing, scrolling, undo.
- Never as decoration: no bounce, spring, parallax or idle animation.
- Never as the only carrier of information: every animated change ends in a still state that says
  the same.

## 3. Operation

- A view of the layout never moves ahead of feedback: a turnout changes its drawn position when its
  feedback or the command station confirms it, not when the command is sent (synthesis §2.10).
- Occupancy advancing and trains moving on the control panel are information, not decoration, and
  are shown under reduced motion too, as steps instead of slides.
- The emergency stop's feedback is immediate and still.

## 4. Reduced motion

When the platform reports reduced motion (R-UI-26), or the user chooses it, every duration token
is 0 ms (04 §7.8). A state that would animate keeps a still form: a busy state shows a still symbol
and a text such as "Loading layout", not a spinner.

## 5. Blinking

- An indicator may blink while a condition is not acknowledged, at most twice per second (WCAG 2.2
  SC 2.3.1 allows three).
- It turns steady on acknowledgement, and in any case after five seconds (SC 2.2.2).
- Under reduced motion it does not blink at all and is steady from the start; its symbol and label
  carry the alarm.

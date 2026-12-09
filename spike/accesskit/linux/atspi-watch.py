#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Logs what the AccessKit spike window exposes through AT-SPI: its tree and its events.

Usage: atspi-watch.py <out-prefix> <seconds> <dump-at>...
Writes <out-prefix>-events.txt and <out-prefix>-tree-<n>.txt, one dump per time in dump-at.
"""

import sys
import time

import pyatspi
from gi.repository import GLib

TITLE = "Spurwerk spike: AccessKit"
STATES = [
    pyatspi.STATE_FOCUSABLE,
    pyatspi.STATE_FOCUSED,
    pyatspi.STATE_SELECTABLE,
    pyatspi.STATE_SELECTED,
    pyatspi.STATE_CHECKABLE,
    pyatspi.STATE_CHECKED,
    pyatspi.STATE_PRESSED,
    pyatspi.STATE_EXPANDABLE,
    pyatspi.STATE_EXPANDED,
    pyatspi.STATE_MODAL,
    pyatspi.STATE_EDITABLE,
]

prefix, seconds = sys.argv[1], float(sys.argv[2])
dump_at = [float(x) for x in sys.argv[3:]]
start = time.monotonic()
events = open(f"{prefix}-events.txt", "w", encoding="utf-8")


def log(text):
    events.write(f"{time.monotonic() - start:9.3f}s  {text}\n")
    events.flush()


def describe(acc):
    """Role, name and the states and attributes a screen reader reads from one object."""
    try:
        states = acc.getState()
        parts = [f'{acc.getRoleName()} "{acc.name}"']
        parts += [pyatspi.stateToString(s) for s in STATES if states.contains(s)]
        if acc.description:
            parts.append(f'description="{acc.description}"')
        parts += [a for a in acc.getAttributes() if "live" in a or a.startswith("level")]
        try:
            parts.append(f"value={acc.queryValue().currentValue:g}")
        except NotImplementedError:
            pass
        try:
            text = acc.queryText()
            parts.append(f'text="{text.getText(0, min(text.characterCount, 80))}"')
        except NotImplementedError:
            pass
        return " ".join(parts)
    except Exception as e:  # noqa: BLE001 - a dead object must not stop the log
        return f"error {type(e).__name__}"


def find_window():
    for app in pyatspi.Registry.getDesktop(0):
        if app is None:
            continue
        for window in app:
            if window is not None and window.name == TITLE:
                return window
    return None


def dump(window, n):
    lines = []

    def walk(acc, depth):
        if acc is None or depth > 40:
            return
        lines.append("  " * depth + describe(acc))
        for i in range(acc.childCount):
            walk(acc.getChildAtIndex(i), depth + 1)

    walk(window, 0)
    with open(f"{prefix}-tree-{n}.txt", "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    log(f"tree dump {n} written")


window = None
for _ in range(50):
    window = find_window()
    if window is not None:
        break
    time.sleep(0.2)
if window is None:
    log("window not found")
    sys.exit(1)
app_pid = window.getApplication().get_process_id()
log("watching " + describe(window))


def on_event(event):
    src = event.source
    try:
        if src.getApplication().get_process_id() != app_pid:
            return
    except Exception:  # noqa: BLE001
        return
    if event.type.startswith("object:state-changed:") and not event.detail1:
        return
    data = f" data={event.any_data!r}" if event.any_data not in (None, 0, "") else ""
    log(f"{event.type}{data}: {describe(src)}")


pyatspi.Registry.registerEventListener(
    on_event,
    "object:state-changed:focused",
    "object:state-changed:selected",
    "object:announcement",
    "object:property-change:accessible-name",
    "window:activate",
)
for i, at in enumerate(dump_at, start=1):
    GLib.timeout_add(int(at * 1000), lambda n=i: dump(window, n) or False)
GLib.timeout_add(int(seconds * 1000), lambda: pyatspi.Registry.stop() or False)
pyatspi.Registry.start()

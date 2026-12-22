#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Logs what every window of the docking spike exposes through AT-SPI: trees and events.

Usage: atspi-floats.py <out-prefix> <seconds> <pid> <dump-at>...
Writes <out-prefix>-events.txt and <out-prefix>-tree-<n>.txt, one dump of all windows of the
process per time in dump-at, in seconds after the start.
"""

import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib  # noqa: E402

STATES = [
    Atspi.StateType.ACTIVE,
    Atspi.StateType.FOCUSABLE,
    Atspi.StateType.FOCUSED,
    Atspi.StateType.CHECKED,
    Atspi.StateType.PRESSED,
]
EVENTS = [
    "object:state-changed:focused",
    "object:state-changed:active",
    "object:announcement",
    "object:children-changed",
    "window:activate",
    "window:deactivate",
]
MAX_DEPTH = 40

prefix, seconds, spike_pid = sys.argv[1], float(sys.argv[2]), int(sys.argv[3])
dump_at = [float(x) for x in sys.argv[4:]]
start = time.monotonic()
events = open(f"{prefix}-events.txt", "w", encoding="utf-8")


def log(text):
    events.write(f"{time.monotonic() - start:9.3f}s  {text}\n")
    events.flush()


def describe(acc):
    """Role, name and the states and values a screen reader reads from one object."""
    try:
        states = acc.get_state_set()
        parts = [f'{acc.get_role_name()} "{acc.get_name()}"']
        parts += [s.value_nick for s in STATES if states.contains(s)]
        parts += [a for a in acc.get_attributes_as_array() or [] if "live" in a]
        value = acc.get_value_iface()
        if value is not None:
            parts.append(f"value={Atspi.Value.get_current_value(value):g}")
        text = acc.get_text_iface()
        if text is not None:
            count = Atspi.Text.get_character_count(text)
            parts.append(f'text="{Atspi.Text.get_text(text, 0, min(count, 80))}"')
        return " ".join(parts)
    except GLib.Error as e:
        return f"error {e.message}"


def windows():
    found = []
    desktop = Atspi.get_desktop(0)
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app is None or app.get_process_id() != spike_pid:
            continue
        for j in range(app.get_child_count()):
            window = app.get_child_at_index(j)
            if window is not None:
                found.append(window)
    return found


def dump(n):
    lines = []

    def walk(acc, depth):
        if acc is None or depth > MAX_DEPTH:
            return
        lines.append("  " * depth + describe(acc))
        for i in range(acc.get_child_count()):
            walk(acc.get_child_at_index(i), depth + 1)

    try:
        found = windows()
        for window in found:
            walk(window, 0)
        log(f"tree dump {n}: {len(found)} windows")
    except GLib.Error as e:
        log(f"tree dump {n} failed: {e.message}")
    with open(f"{prefix}-tree-{n}.txt", "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    return False


def on_event(event):
    try:
        if event.source.get_application().get_process_id() != spike_pid:
            return
    except (GLib.Error, AttributeError):
        return
    data = f" data={event.any_data!r}" if event.any_data not in (None, 0, "") else ""
    log(f"{event.type} {event.detail1}{data}: {describe(event.source)}")


Atspi.init()
listener = Atspi.EventListener.new(on_event)
for name in EVENTS:
    listener.register(name)
for i, at in enumerate(dump_at, start=1):
    GLib.timeout_add(int(at * 1000), lambda n=i: dump(n))
GLib.timeout_add(int(seconds * 1000), lambda: Atspi.event_quit() or False)
Atspi.event_main()

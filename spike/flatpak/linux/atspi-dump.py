#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Finds the spike's window on the host's accessibility bus and logs its tree and focus events.

Uses libatspi's GObject binding (``gi.repository.Atspi``), as Orca does. The window is found
through the first focus event whose source is the named control, because a sandboxed app's
process id on the bus is not the one the host sees and the window's accessible name may be empty.
Usage: atspi-dump.py <out-prefix> <seconds> <control name>
Writes <out-prefix>-tree.txt (dumped once the control is found) and <out-prefix>-events.txt.
"""

import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib  # noqa: E402

prefix, seconds, marker = sys.argv[1], float(sys.argv[2]), sys.argv[3]
MAX_DEPTH = 30
EVENTS = ("object:state-changed:focused", "object:state-changed:checked", "window:activate")
start = time.monotonic()
events = open(f"{prefix}-events.txt", "w", encoding="utf-8")
found = {}


def log(text):
    events.write(f"{time.monotonic() - start:9.3f}s  {text}\n")
    events.flush()


def describe(acc):
    try:
        states = acc.get_state_set()
        flags = [s.value_nick for s in (Atspi.StateType.FOCUSABLE, Atspi.StateType.FOCUSED,
                                        Atspi.StateType.CHECKED) if states.contains(s)]
        return f'{acc.get_role_name()} "{acc.get_name()}" {" ".join(flags)}'.rstrip()
    except GLib.Error as e:
        return f"error {e.message}"


def top_level(acc):
    """Returns the child of the application that contains ``acc``."""
    while True:
        parent = acc.get_parent()
        if parent is None or parent.get_role() == Atspi.Role.APPLICATION:
            return acc
        acc = parent


def applications():
    desktop = Atspi.get_desktop(0)
    names = [describe(desktop.get_child_at_index(i)) for i in range(desktop.get_child_count())]
    log("applications: " + "; ".join(names))
    return False


def dump(app, window):
    log(f"application {describe(app)} pid {app.get_process_id()}")
    log(f"toolkit {app.get_toolkit_name()} {app.get_toolkit_version()}")
    log("window " + describe(window))
    lines = []

    def walk(acc, depth):
        if acc is None or depth > MAX_DEPTH:
            return
        lines.append("  " * depth + describe(acc))
        for i in range(acc.get_child_count()):
            walk(acc.get_child_at_index(i), depth + 1)

    walk(window, 0)
    with open(f"{prefix}-tree.txt", "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    log(f"tree written, {len(lines)} nodes")


def on_event(event):
    try:
        source = event.source
        pid = source.get_application().get_process_id()
        if "pid" not in found:
            if event.type != EVENTS[0] or not event.detail1 or source.get_name() != marker:
                return
            found["pid"] = pid
            dump(source.get_application(), top_level(source))
        elif pid != found["pid"]:
            return
        if event.type.startswith("object:state-changed:") and not event.detail1:
            return
        log(f"{event.type}: {describe(source)}")
    except GLib.Error as e:
        log(f"{event.type}: error {e.message}")


def finish():
    if "pid" not in found:
        log(f'no focus event from a control named "{marker}" on the accessibility bus')
    Atspi.event_quit()
    return False


Atspi.init()
listener = Atspi.EventListener.new(on_event)
for name in EVENTS:
    listener.register(name)
GLib.timeout_add(int(seconds * 500), applications)
GLib.timeout_add(int(seconds * 1000), finish)
Atspi.event_main()

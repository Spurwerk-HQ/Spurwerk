#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Logs what the AccessKit spike window exposes through AT-SPI: its tree and its events.

Uses the GObject introspection binding of libatspi (``gi.repository.Atspi``), which Orca itself
uses, so no package beyond Orca's dependencies is needed.

Usage: atspi-watch.py <out-prefix> <seconds> <pid> <dump-at>...
Watches the first window of the spike process <pid>: AccessKit's window node has no name, and
under X11 GNOME's frame process exposes a window with the spike's title. Writes
<out-prefix>-events.txt and <out-prefix>-tree-<n>.txt, one dump per time in dump-at.
"""

import sys
import time

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi, GLib  # noqa: E402

STATES = [
    Atspi.StateType.FOCUSABLE,
    Atspi.StateType.FOCUSED,
    Atspi.StateType.SELECTABLE,
    Atspi.StateType.SELECTED,
    Atspi.StateType.CHECKABLE,
    Atspi.StateType.CHECKED,
    Atspi.StateType.PRESSED,
    Atspi.StateType.EXPANDABLE,
    Atspi.StateType.EXPANDED,
    Atspi.StateType.MODAL,
    Atspi.StateType.EDITABLE,
]
EVENTS = [
    "object:state-changed:focused",
    "object:state-changed:selected",
    "object:state-changed:expanded",
    "object:selection-changed",
    "object:children-changed",
    "object:announcement",
    "object:property-change:accessible-name",
    "object:property-change:accessible-description",
    "object:text-changed:insert",
    "window:activate",
]

prefix, seconds, spike_pid = sys.argv[1], float(sys.argv[2]), int(sys.argv[3])
dump_at = [float(x) for x in sys.argv[4:]]
start = time.monotonic()
events = open(f"{prefix}-events.txt", "w", encoding="utf-8")


def log(text):
    events.write(f"{time.monotonic() - start:9.3f}s  {text}\n")
    events.flush()


def describe(acc):
    """Role, name and the states and attributes a screen reader reads from one object."""
    try:
        states = acc.get_state_set()
        parts = [f'{acc.get_role_name()} "{acc.get_name()}"']
        parts += [s.value_nick for s in STATES if states.contains(s)]
        description = acc.get_description()
        if description:
            parts.append(f'description="{description}"')
        attributes = acc.get_attributes_as_array() or []
        parts += [a for a in attributes if "live" in a or a.startswith("level")]
        value = acc.get_value_iface()
        if value is not None:
            parts.append(f"value={Atspi.Value.get_current_value(value):g}")
            value_text = Atspi.Value.get_text(value)
            if value_text:
                parts.append(f'value-text="{value_text}"')
        text = acc.get_text_iface()
        if text is not None:
            count = Atspi.Text.get_character_count(text)
            parts.append(f'text="{Atspi.Text.get_text(text, 0, min(count, 80))}"')
        selection = acc.get_selection_iface()
        if selection is not None:
            count = Atspi.Selection.get_n_selected_children(selection)
            names = [
                Atspi.Selection.get_selected_child(selection, i).get_name() for i in range(count)
            ]
            if names:
                parts.append(f"selected-children={names!r}")
        return " ".join(parts)
    except GLib.Error as e:
        return f"error {e.message}"


def find_window():
    desktop = Atspi.get_desktop(0)
    for i in range(desktop.get_child_count()):
        app = desktop.get_child_at_index(i)
        if app is None or app.get_process_id() != spike_pid:
            continue
        for j in range(app.get_child_count()):
            window = app.get_child_at_index(j)
            if window is not None:
                return window
    return None


def dump(window, n):
    lines = []

    def walk(acc, depth):
        if acc is None or depth > 40:
            return
        lines.append("  " * depth + describe(acc))
        for i in range(acc.get_child_count()):
            walk(acc.get_child_at_index(i), depth + 1)

    walk(window, 0)
    with open(f"{prefix}-tree-{n}.txt", "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")
    log(f"tree dump {n} written")
    return False


Atspi.init()
window = None
for _ in range(100):
    window = find_window()
    if window is not None:
        break
    time.sleep(0.2)
if window is None:
    log("window not found")
    sys.exit(1)
app_pid = window.get_application().get_process_id()
log("watching " + describe(window))


def on_event(event):
    src = event.source
    try:
        if src.get_application().get_process_id() != app_pid:
            return
    except GLib.Error:
        return
    if event.type.startswith("object:state-changed:") and not event.detail1:
        return
    data = f" data={event.any_data!r}" if event.any_data not in (None, 0, "") else ""
    log(f"{event.type}{data}: {describe(src)}")


listener = Atspi.EventListener.new(on_event)
for name in EVENTS:
    listener.register(name)
for i, at in enumerate(dump_at, start=1):
    GLib.timeout_add(int(at * 1000), lambda n=i: dump(window, n))
GLib.timeout_add(int(seconds * 1000), lambda: Atspi.event_quit() or False)
Atspi.event_main()

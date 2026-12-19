#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Presses a button of an open dialog through AT-SPI, for dialogs the keyboard cannot reach.

Usage: press.py <button name> [application name part]; without a name part every application
but GNOME Shell is searched.
"""

import sys

import gi

gi.require_version("Atspi", "2.0")
from gi.repository import Atspi  # noqa: E402

MAX_DEPTH = 25
SKIPPED = "gnome-shell"
button = sys.argv[1]
app_part = sys.argv[2].lower() if len(sys.argv) > 2 else ""


def find(acc, depth):
    if acc is None or depth > MAX_DEPTH:
        return None
    if acc.get_role() == Atspi.Role.PUSH_BUTTON and acc.get_name() == button:
        return acc
    for i in range(acc.get_child_count()):
        hit = find(acc.get_child_at_index(i), depth + 1)
        if hit is not None:
            return hit
    return None


desktop = Atspi.get_desktop(0)
apps = [desktop.get_child_at_index(i) for i in range(desktop.get_child_count())]
apps = [a for a in apps if a is not None]
for app in apps:
    name = app.get_name()
    if name == SKIPPED or app_part not in name.lower():
        continue
    hit = find(app, 0)
    if hit is not None:
        hit.get_action_iface().do_action(0)
        print(f'pressed "{button}" in {name}')
        sys.exit(0)
print(f'no button "{button}"; applications: {[a.get_name() for a in apps]}')
sys.exit(1)

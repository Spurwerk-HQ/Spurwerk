#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Presses keys in the logged-in GNOME session through Mutter's remote-desktop D-Bus interface,
so that the keys reach the focused window and Orca as typed keys do.

Usage: keys.py "<command>; <command>; ..."
Commands:
  key <name> [shift|ctrl|alt...]  press and release a key (space, Return, Escape, Down, Up...)
  sleep <ms>
Every command is printed with the wall-clock time before it runs, to line up with Orca's log.
"""

import sys
import time
from datetime import datetime

from gi.repository import Gio, GLib

KEYSYMS = {
    "space": 0x20,
    "Return": 0xFF0D,
    "Escape": 0xFF1B,
    "Tab": 0xFF09,
    "Down": 0xFF54,
    "Up": 0xFF52,
    "Home": 0xFF50,
    "End": 0xFF57,
}
MODIFIERS = {"shift": 0xFFE1, "ctrl": 0xFFE3, "alt": 0xFFE9}
MUTTER = "org.gnome.Mutter"


def call(bus, name, path, iface, method, args=None):
    return bus.call_sync(
        name, path, iface, method, args, None, Gio.DBusCallFlags.NONE, 5000, None
    ).unpack()


def first_connector(bus):
    """Connector of the first logical monitor, for the screen-cast stream."""
    _serial, _monitors, logical, _props = call(
        bus,
        f"{MUTTER}.DisplayConfig",
        "/org/gnome/Mutter/DisplayConfig",
        f"{MUTTER}.DisplayConfig",
        "GetCurrentState",
    )
    return sorted(logical)[0][5][0][0]


class Session:
    """A remote-desktop session with one screen-cast stream, as in the docking spike."""

    def __init__(self, bus):
        self.bus = bus
        self.rd = call(
            bus,
            f"{MUTTER}.RemoteDesktop",
            "/org/gnome/Mutter/RemoteDesktop",
            f"{MUTTER}.RemoteDesktop",
            "CreateSession",
        )[0]
        session_id = call(
            bus,
            f"{MUTTER}.RemoteDesktop",
            self.rd,
            "org.freedesktop.DBus.Properties",
            "Get",
            GLib.Variant("(ss)", (f"{MUTTER}.RemoteDesktop.Session", "SessionId")),
        )[0]
        sc = call(
            bus,
            f"{MUTTER}.ScreenCast",
            "/org/gnome/Mutter/ScreenCast",
            f"{MUTTER}.ScreenCast",
            "CreateSession",
            GLib.Variant(
                "(a{sv})", ({"remote-desktop-session-id": GLib.Variant("s", session_id)},)
            ),
        )[0]
        call(
            bus,
            f"{MUTTER}.ScreenCast",
            sc,
            f"{MUTTER}.ScreenCast.Session",
            "RecordMonitor",
            GLib.Variant("(sa{sv})", (first_connector(bus), {})),
        )
        self.rd_call("Start")
        time.sleep(1.0)

    def rd_call(self, method, signature=None, args=None):
        variant = GLib.Variant(signature, args) if signature else None
        return call(
            self.bus,
            f"{MUTTER}.RemoteDesktop",
            self.rd,
            f"{MUTTER}.RemoteDesktop.Session",
            method,
            variant,
        )

    def key(self, keysym, pressed):
        self.rd_call("NotifyKeyboardKeysym", "(ub)", (keysym, pressed))

    def stop(self):
        self.rd_call("Stop")


def run(session, commands):
    for command in commands:
        print(f"{datetime.now().strftime('%H:%M:%S.%f')} {command}", flush=True)
        word, *rest = command.split()
        if word == "key":
            held = [MODIFIERS[m] for m in rest[1:]]
            for modifier in held:
                session.key(modifier, True)
            session.key(KEYSYMS[rest[0]], True)
            session.key(KEYSYMS[rest[0]], False)
            for modifier in reversed(held):
                session.key(modifier, False)
        elif word == "sleep":
            time.sleep(float(rest[0]) / 1000.0)
        else:
            print(f"unknown command {word}")


def main():
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    commands = [c.strip() for c in " ".join(sys.argv[1:]).split(";") if c.strip()]
    session = Session(bus)
    try:
        run(session, commands)
    finally:
        session.stop()


main()

#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Drives the pointer and the keyboard of the logged-in GNOME session through Mutter's
remote-desktop D-Bus interface, so that drags across windows and monitors can be repeated.

Usage: pointer.py "<command>; <command>; ..."
Coordinates are logical desktop pixels, as GNOME's display settings lay the monitors out.
Commands:
  monitors                    print the logical monitors
  move <x> <y>                put the pointer at (x, y)
  glide <x> <y> <steps> <ms>  move there from the last point in <steps> steps over <ms> ms
  down | up                   press or release the left button
  key <name> [shift|ctrl|alt|super...]  press and release a key (Tab, Escape, F4, Down...)
  sleep <ms>
Every command is printed with the monotonic time in seconds before it runs.
"""

import sys
import time

from gi.repository import Gio, GLib

BTN_LEFT = 0x110
KEYSYMS = {
    "Tab": 0xFF09,
    "Escape": 0xFF1B,
    "Return": 0xFF0D,
    "space": 0x20,
    "Down": 0xFF54,
    "Up": 0xFF52,
    "Left": 0xFF51,
    "Right": 0xFF53,
    "F4": 0xFFC1,
    "F10": 0xFFC7,
}
MODIFIERS = {"shift": 0xFFE1, "ctrl": 0xFFE3, "alt": 0xFFE9, "super": 0xFFEB}
MUTTER = "org.gnome.Mutter"


def call(bus, name, path, iface, method, args=None):
    return bus.call_sync(
        name, path, iface, method, args, None, Gio.DBusCallFlags.NONE, 5000, None
    ).unpack()


def logical_monitors(bus):
    """Logical monitors as (x, y, width, height, scale, connector), left to right."""
    _serial, monitors, logical, _props = call(
        bus,
        f"{MUTTER}.DisplayConfig",
        "/org/gnome/Mutter/DisplayConfig",
        f"{MUTTER}.DisplayConfig",
        "GetCurrentState",
    )
    modes = {}
    for spec, monitor_modes, _monitor_props in monitors:
        for mode in monitor_modes:
            if mode[6].get("is-current"):
                modes[spec[0]] = (mode[1], mode[2])
    found = []
    for x, y, scale, _transform, _primary, specs, _props in logical:
        connector = specs[0][0]
        width, height = modes.get(connector, (0, 0))
        found.append((x, y, round(width / scale), round(height / scale), scale, connector))
    return sorted(found)


class Session:
    def __init__(self, bus):
        self.bus = bus
        self.monitors = logical_monitors(bus)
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
        self.streams = []
        for monitor in self.monitors:
            stream = call(
                bus,
                f"{MUTTER}.ScreenCast",
                sc,
                f"{MUTTER}.ScreenCast.Session",
                "RecordMonitor",
                GLib.Variant("(sa{sv})", (monitor[5], {})),
            )[0]
            self.streams.append(stream)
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

    def move(self, x, y):
        for (mx, my, mw, mh, scale, _connector), stream in zip(self.monitors, self.streams):
            if mx <= x < mx + mw and my <= y < my + mh:
                # Monitor streams take physical pixels of the monitor when the stage is scaled.
                local = ((x - mx) * scale, (y - my) * scale)
                self.rd_call("NotifyPointerMotionAbsolute", "(sdd)", (stream, *local))
                return
        print(f"({x}, {y}) is on no monitor")

    def button(self, pressed):
        self.rd_call("NotifyPointerButton", "(ib)", (BTN_LEFT, pressed))

    def key(self, keysym, pressed):
        self.rd_call("NotifyKeyboardKeysym", "(ub)", (keysym, pressed))

    def stop(self):
        self.rd_call("Stop")


def run(session, commands):
    last = (0.0, 0.0)
    for command in commands:
        print(f"{time.monotonic():.3f} {command}", flush=True)
        word, *rest = command.split()
        if word == "monitors":
            for monitor in session.monitors:
                print(f"monitor {monitor}")
        elif word == "move":
            last = (float(rest[0]), float(rest[1]))
            session.move(*last)
        elif word == "glide":
            x, y, steps, ms = float(rest[0]), float(rest[1]), int(rest[2]), float(rest[3])
            x0, y0 = last
            for step in range(1, steps + 1):
                f = step / steps
                session.move(x0 + (x - x0) * f, y0 + (y - y0) * f)
                time.sleep(ms / steps / 1000.0)
            last = (x, y)
        elif word == "down":
            session.button(True)
        elif word == "up":
            session.button(False)
        elif word == "key":
            keysym = KEYSYMS[rest[0]]
            held = [MODIFIERS[m] for m in rest[1:]]
            for modifier in held:
                session.key(modifier, True)
            session.key(keysym, True)
            session.key(keysym, False)
            for modifier in reversed(held):
                session.key(modifier, False)
        elif word == "sleep":
            time.sleep(float(rest[0]) / 1000.0)
        else:
            print(f"unknown command {word}")


def main():
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    commands = [c.strip() for c in " ".join(sys.argv[1:]).split(";") if c.strip()]
    if commands == ["monitors"]:
        for monitor in logical_monitors(bus):
            print(f"monitor {monitor}")
        return
    session = Session(bus)
    try:
        run(session, commands)
    finally:
        session.stop()


main()

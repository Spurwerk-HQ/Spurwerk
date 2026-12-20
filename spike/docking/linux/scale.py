#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors
"""Sets the scale of every monitor through Mutter's DisplayConfig interface, keeping the monitors
side by side in their current order and modes, as GNOME's display settings would (temporarily,
until the next login). Usage: scale.py <scale> | list
"""

import sys

from gi.repository import Gio, GLib

MUTTER = "org.gnome.Mutter.DisplayConfig"
PATH = "/org/gnome/Mutter/DisplayConfig"
TEMPORARY = 1


def call(bus, method, args=None):
    return bus.call_sync(
        MUTTER, PATH, MUTTER, method, args, None, Gio.DBusCallFlags.NONE, 10000, None
    ).unpack()


def main():
    bus = Gio.bus_get_sync(Gio.BusType.SESSION, None)
    serial, monitors, logical, _props = call(bus, "GetCurrentState")
    current = {}
    for spec, modes, _monitor_props in monitors:
        for mode in modes:
            if mode[6].get("is-current"):
                current[spec[0]] = mode
    if sys.argv[1] == "list":
        for spec, modes, _monitor_props in monitors:
            mode = current[spec[0]]
            print(f"{spec[0]}: mode {mode[0]} supported scales {[round(s, 4) for s in mode[5]]}")
        for entry in logical:
            print(f"logical x {entry[0]} y {entry[1]} scale {entry[2]} primary {entry[4]} {entry[5][0][0]}")
        return
    wanted = float(sys.argv[1])
    ordered = sorted(logical, key=lambda e: e[0])
    configs = []
    x = 0
    for entry in ordered:
        connector = entry[5][0][0]
        mode = current[connector]
        scale = min(mode[5], key=lambda s: abs(s - wanted))
        configs.append(
            (x, 0, scale, 0, entry[4], [(connector, mode[0], {})])
        )
        x += round(mode[1] / scale)
    call(
        bus,
        "ApplyMonitorsConfig",
        GLib.Variant("(uua(iiduba(ssa{sv}))a{sv})", (serial, TEMPORARY, configs, {})),
    )
    for config in configs:
        print(f"applied {config[5][0][0]} at x {config[0]} scale {config[2]}")


main()

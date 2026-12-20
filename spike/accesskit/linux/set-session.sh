#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

# Sets the test account's GNOME session through AccountsService, without sudo; it takes effect at
# the next login. Usage: set-session.sh gnome-xorg | gnome
set -eu
user="/org/freedesktop/Accounts/User$(id -u)"
busctl --system call org.freedesktop.Accounts "$user" org.freedesktop.Accounts.User SetSession s "$1"
busctl --system get-property org.freedesktop.Accounts "$user" org.freedesktop.Accounts.User Session

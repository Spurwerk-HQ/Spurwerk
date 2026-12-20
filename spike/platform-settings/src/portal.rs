// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Linux: the settings the XDG settings portal reports at start-up and every change it signals.

use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::OwnedValue;

use crate::log::Log;

const KEYS: [(&str, &str); 5] = [
    ("org.gnome.desktop.interface", "text-scaling-factor"),
    ("org.gnome.desktop.interface", "scaling-factor"),
    ("org.gnome.desktop.interface", "enable-animations"),
    ("org.freedesktop.appearance", "contrast"),
    ("org.freedesktop.appearance", "color-scheme"),
];

fn proxy(conn: &Connection) -> zbus::Result<Proxy<'static>> {
    Proxy::new(
        conn,
        "org.freedesktop.portal.Desktop",
        "/org/freedesktop/portal/desktop",
        "org.freedesktop.portal.Settings",
    )
}

fn run(log: &Log) -> zbus::Result<()> {
    let conn = Connection::session()?;
    let settings = proxy(&conn)?;
    for (ns, key) in KEYS {
        let v: zbus::Result<OwnedValue> = settings.call("ReadOne", &(ns, key));
        match v {
            Ok(v) => log.line(format!("PORTAL ReadOne {ns} {key} = {}", *v)),
            Err(e) => log.line(format!("PORTAL ReadOne {ns} {key} failed: {e}")),
        }
    }
    for msg in settings.receive_signal("SettingChanged")? {
        match msg.body().deserialize::<(String, String, OwnedValue)>() {
            Ok((ns, key, v)) => log.line(format!("PORTAL SettingChanged {ns} {key} = {}", *v)),
            Err(e) => log.line(format!("PORTAL SettingChanged undecodable: {e}")),
        }
    }
    Ok(())
}

/// Reads the portal once and logs its change signals on a thread of its own.
pub fn start(log: &Log) {
    let log = log.clone();
    std::thread::spawn(move || {
        if let Err(e) = run(&log) {
            log.line(format!("PORTAL failed: {e}"));
        }
    });
}

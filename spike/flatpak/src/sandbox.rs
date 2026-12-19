// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the sandbox looks like from inside: permissions, environment and visible paths.

use std::path::PathBuf;

use crate::failure::Failure;
use crate::log::Log;

/// Environment variables that tell where the app may write and which buses it reaches.
const VARIABLES: [&str; 9] = [
    "FLATPAK_ID",
    "HOME",
    "XDG_DATA_HOME",
    "XDG_CONFIG_HOME",
    "XDG_RUNTIME_DIR",
    "WAYLAND_DISPLAY",
    "DISPLAY",
    "DBUS_SESSION_BUS_ADDRESS",
    "AT_SPI_BUS_ADDRESS",
];

/// Logs `/.flatpak-info`, the environment and which host places the app sees without a portal.
///
/// # Errors
///
/// Never fails; unreadable places are logged.
pub fn report(log: &Log) -> Result<(), Failure> {
    match std::fs::read_to_string("/.flatpak-info") {
        Ok(info) => info
            .lines()
            .filter(|l| !l.trim().is_empty())
            .for_each(|l| log.line(format!("flatpak-info: {l}"))),
        Err(e) => log.line(format!("no /.flatpak-info: {e}")),
    }
    for name in VARIABLES {
        let value = std::env::var(name).unwrap_or_else(|_| "(unset)".to_owned());
        log.line(format!("env {name}={value}"));
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    let uid_dir = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_default();
    let places = [
        home.clone(),
        home.join("Documents"),
        home.join("JMRI"),
        home.join(".jmri"),
        home.join("Backups"),
        PathBuf::from("/usr/share/xtrkcad"),
        uid_dir.join("doc"),
        PathBuf::from("/dev/dri"),
    ];
    for place in places {
        match std::fs::read_dir(&place) {
            Ok(entries) => {
                let mut names: Vec<String> = entries
                    .filter_map(Result::ok)
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect();
                names.sort();
                log.line(format!("visible {}: {names:?}", place.display()));
            }
            Err(e) => log.line(format!("not visible {}: {e}", place.display())),
        }
    }
    let serial: Vec<String> = std::fs::read_dir("/dev")
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with("ttyS") || n.starts_with("ttyUSB") || n.starts_with("ttyACM"))
                .collect()
        })
        .unwrap_or_default();
    log.line(format!("serial devices in /dev: {}", serial.len()));
    Ok(())
}

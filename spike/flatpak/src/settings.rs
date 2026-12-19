// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The settings portal: what it reports and which changes it signals.

use std::time::Duration;

use ashpd::desktop::settings::Settings;
use ashpd::zbus::block_on;
use futures_util::StreamExt;

use crate::failure::Failure;
use crate::log::Log;

/// Namespaces read: the portal's own and GNOME's interface and accessibility settings; a trailing
/// `*` is the portal's glob.
const NAMESPACES: [&str; 3] = [
    "org.freedesktop.appearance",
    "org.gnome.desktop.interface",
    "org.gnome.desktop.a11y*",
];

/// Logs the portal version, every key of [`NAMESPACES`] and the typed appearance values.
///
/// # Errors
///
/// [`Failure::Portal`] if the settings portal cannot be reached.
pub fn report(log: &Log) -> Result<(), Failure> {
    block_on(async {
        let settings = Settings::new().await?;
        log.line(format!("settings portal version {}", settings.version()));
        let all = settings.read_all(&NAMESPACES).await?;
        let mut namespaces: Vec<_> = all.into_iter().collect();
        namespaces.sort_by(|a, b| a.0.cmp(&b.0));
        for (namespace, keys) in namespaces {
            let mut keys: Vec<_> = keys.into_iter().collect();
            keys.sort_by(|a, b| a.0.cmp(&b.0));
            log.line(format!("namespace {namespace}: {} keys", keys.len()));
            for (key, value) in keys {
                log.line(format!("  {key} = {value:?}"));
            }
        }
        log.line(format!("color scheme: {:?}", settings.color_scheme().await));
        log.line(format!("contrast: {:?}", settings.contrast().await));
        log.line(format!("reduced motion: {:?}", settings.reduced_motion().await));
        Ok(())
    })
}

/// Logs every `SettingChanged` signal for `seconds`, then ends the process.
///
/// # Errors
///
/// [`Failure::Portal`] if the settings portal cannot be reached.
pub fn watch(log: &Log, seconds: u64) -> Result<(), Failure> {
    let ender = log.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(seconds));
        ender.line(format!("== watch-settings: ok after {seconds} s"));
        std::process::exit(0);
    });
    block_on(async {
        let settings = Settings::new().await?;
        let mut changes = settings.receive_setting_changed().await?;
        log.line("watching SettingChanged");
        while let Some(setting) = changes.next().await {
            log.line(format!(
                "changed {} {} = {:?}",
                setting.namespace(),
                setting.key(),
                setting.value()
            ));
        }
        Ok(())
    })
}

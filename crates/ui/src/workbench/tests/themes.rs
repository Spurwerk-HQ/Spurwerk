// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The window in each bundled theme.

#[cfg(windows)]
use super::findings::open_with_gap;
use super::*;

/// The plan with a finding in the theme `id`.
#[cfg(windows)]
fn open_in_theme(id: &str) -> Window {
    let mut window = open_with_gap(Preferences {
        look: always(id),
        ..in_language("en-GB")
    });
    window.click_on(Role::Tab, "Findings");
    window
}

#[test]
fn every_bundled_theme_can_be_chosen() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.open_settings("settings-appearance");
    let names = [
        "Dark",
        "Light",
        "Dimmed",
        "High contrast dark",
        "High contrast light",
    ];
    assert_eq!(window.options("settings-theme"), names);
    window.pick_text("Theme", "High contrast light");
    let theme = window.saved.borrow().last().unwrap().look.theme.clone();
    assert_eq!(theme.as_deref(), Some("high-contrast-light"));
    assert!(window.harness.state().kit.theme().is_light());
}

#[cfg(windows)]
#[test]
fn light_looks_as_agreed() {
    draw_alone(|| open_in_theme("light").harness.snapshot("theme-light"));
}

#[cfg(windows)]
#[test]
fn dimmed_looks_as_agreed() {
    draw_alone(|| open_in_theme("dimmed").harness.snapshot("theme-dimmed"));
}

#[cfg(windows)]
#[test]
fn high_contrast_dark_looks_as_agreed() {
    let mut window = open_in_theme("high-contrast-dark");
    let settings = SettingsDialog::default();
    window.harness.state_mut().dialog = Some(OpenDialog::Settings(settings));
    window.harness.run();
    draw_alone(|| window.harness.snapshot("theme-high-contrast-dark"));
}

#[cfg(windows)]
#[test]
fn high_contrast_light_looks_as_agreed() {
    let mut window = open_in_theme("high-contrast-light");
    let settings = SettingsDialog::default();
    window.harness.state_mut().dialog = Some(OpenDialog::Settings(settings));
    window.harness.run();
    draw_alone(|| window.harness.snapshot("theme-high-contrast-light"));
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The check before installing a personal theme.

use super::*;

const PROFILE: &str = r##"schema = 2
id = "night"
name = "Night"
accent = "#008478"
[dark]
canvas = "#121314"
hovered = "#4A4A4A"
error = "#A0A0A0"
"##;

const EXTENSION: &str = r#"[extensions."org.spurwerk.spurwerk"]
version = 1
[extensions."org.spurwerk.spurwerk".data]
base = "dark"
"#;

fn check(source: &str) -> spwk_theme::api::ThemeCheck {
    let (dark, themes) = bundled(Vec::new()).themes;
    spwk_theme::api::check(source, &dark, &themes, &[])
}

fn report(locale: &str, source: &str) -> Window {
    let checked = check(source);
    let start = Start {
        preferences: in_language(locale),
        ..Start::default()
    };
    let mut window = open(start, Vec::new());
    window.choose_pack(CheckedPack {
        pack: Some(pack(PackKind::Theme, "night", "1")),
        replaces: None,
        findings: checked
            .findings
            .into_iter()
            .map(PackFinding::Theme)
            .collect(),
    });
    window
}

#[test]
fn the_selected_finding_names_every_affected_choice_in_full() {
    for (locale, mode, shared, warning) in [
        (
            "en-GB",
            "Dark",
            "Profile default and Dark",
            "status.error would hide a safety control or a safety state. Spurwerk uses the value of the base theme.",
        ),
        (
            "de-DE",
            "Dunkel",
            "Profilvorgabe und Dunkel",
            "status.error würde ein Sicherheitselement oder einen Sicherheitszustand verbergen. Spurwerk verwendet den Wert des Basis-Themes.",
        ),
    ] {
        for (extension, label) in [(EXTENSION, mode), ("", shared)] {
            let window = report(locale, &format!("{PROFILE}{extension}"));
            let expected = format!("{label} — {warning}");
            assert!(window.reads(&expected), "{expected}");
            assert!(
                window.harness.query_by_value(&expected).is_some(),
                "{expected}"
            );
            let no_findings = window.text("pack-without-findings");
            assert!(window.harness.query_by_value(&no_findings).is_none());
        }
    }
}

#[test]
fn the_appearance_notice_follows_only_the_selected_mode() {
    let theme = check(&format!("{PROFILE}{EXTENSION}")).theme.unwrap();
    let mut window = Start {
        platform: Platform::Linux,
        preferences: Preferences {
            look: always(theme.id()),
            ..Preferences::default()
        },
        user_themes: vec![theme],
        ..Start::default()
    }
    .open();
    window.open_settings("settings-appearance");
    let notice = "Some colours or sizes of this theme would hide safety controls or safety \
                  states. Spurwerk uses those of its base theme instead: status.error, \
                  status.error-text";
    assert!(window.harness.query_by_value(notice).is_none());
    window.pick_text("Profile mode", "Dark");
    window.harness.get_by_value(notice);
    window.pick_text("Profile mode", "Profile default");
    assert!(window.harness.query_by_value(notice).is_none());
}

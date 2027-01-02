// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A profile installation only replaces the version shown in the report.

use std::fs;

use spwk_ui::api::PackAnswer;
use spwk_ui::api::PackFinding;
use spwk_ui::api::PackRequest;

use super::Desk;
use super::THEME;

#[test]
fn an_unreadable_profile_is_never_an_empty_destination() {
    let mut desk = Desk::new();
    let folder = desk.folder.path().join("themes/night");
    let profile = folder.join("profile.theme.toml");
    fs::create_dir(&folder).expect("new theme folder");
    fs::write(&profile, "schema = 2").expect("incomplete profile");
    desk.zip("night.zip", &[("profile.theme.toml", THEME)]);
    let checked = desk.check("night.zip");
    assert_eq!(checked.pack, None);
    assert!(matches!(
        checked.findings.as_slice(),
        [PackFinding::Unreadable(reason)] if !reason.is_empty()
    ));
    assert!(matches!(
        desk.ask(PackRequest::Install),
        PackAnswer::Failed(_)
    ));
    assert_eq!(fs::read_to_string(profile).expect("original"), "schema = 2");
}

#[test]
fn a_cached_version_cannot_authorise_replacing_an_unreadable_profile() {
    let mut desk = Desk::new();
    desk.zip("night.zip", &[("profile.theme.toml", THEME)]);
    desk.check("night.zip");
    desk.load(PackRequest::Install);
    let profile = desk.folder.path().join("themes/night/profile.theme.toml");
    fs::write(&profile, "schema = 2").expect("incomplete edit");
    let checked = desk.check("night.zip");
    assert_eq!(checked.pack, None);
    assert_eq!(checked.replaces, None);
    assert_eq!(
        fs::read_to_string(profile).expect("local edit"),
        "schema = 2"
    );
}

#[test]
fn a_new_profile_cannot_replace_a_folder_created_after_the_check() {
    let mut desk = Desk::new();
    desk.zip("night.zip", &[("profile.theme.toml", THEME)]);
    let checked = desk.check("night.zip");
    assert!(checked.pack.is_some());
    assert_eq!(checked.replaces, None);

    let folder = desk.folder.path().join("themes/night");
    let profile = folder.join("profile.theme.toml");
    fs::create_dir(&folder).expect("new theme folder");
    let original = THEME.replace("Night", "Other");
    fs::write(&profile, &original).expect("another profile");
    let answer = desk.ask(PackRequest::Install);
    assert_eq!(fs::read_to_string(profile).expect("original"), original);
    assert!(matches!(answer, PackAnswer::Failed(reason) if !reason.is_empty()));
}

#[test]
fn a_replacement_does_not_discard_an_edit_under_the_same_version() {
    let mut desk = Desk::new();
    desk.zip("night.zip", &[("profile.theme.toml", THEME)]);
    desk.check("night.zip");
    desk.load(PackRequest::Install);
    assert_eq!(desk.check("night.zip").replaces.as_deref(), Some("1.0.0"));
    let profile = desk.folder.path().join("themes/night/profile.theme.toml");
    let edited = THEME.replace("Night", "Midnight");
    fs::write(&profile, &edited).expect("local edit");
    let answer = desk.ask(PackRequest::Install);
    assert_eq!(fs::read_to_string(profile).expect("edited profile"), edited);
    assert!(matches!(answer, PackAnswer::Failed(reason) if !reason.is_empty()));
}

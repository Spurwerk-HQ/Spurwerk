// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Public contracts of the portable profile.

use flieder_design::ThemeFile;

use crate::api::ColourToken;
use crate::api::FindingMode;
use crate::api::GuardedToken;
use crate::api::InstalledTheme;
use crate::api::MAX_FILE_BYTES;
use crate::api::Pack;
use crate::api::ProfileMode;
use crate::api::ThemeCheck;
use crate::api::ThemeError;
use crate::api::ThemeFinding;
use crate::api::bundled_themes;
use crate::api::default_theme;
use crate::api::install;

const COMMON: &str = r##"schema = 2
id = "Nacht_1.2"
name = "Nacht"
accent = "#008478"
[dark]
canvas = "#121314"
"##;

const PRODUCT: &str = r##"[extensions."org.spurwerk.spurwerk"]
version = 1
required = false
[extensions."org.spurwerk.spurwerk".data]
version = "1.2.3"
base = "dimmed"
mode = "dark"
author = "Team"
licence = "MIT"
[extensions."org.spurwerk.spurwerk".data.names]
en-GB = "Night"
[extensions."org.spurwerk.spurwerk".data.tokens.safety]
stop-fill = "#FFFFFF00"
[extensions."org.spurwerk.spurwerk".data.tokens.text]
link = "#303030"
"##;

fn installed(text: &str) -> InstalledTheme {
    let default = default_theme().unwrap();
    let bundled = bundled_themes(&default).unwrap();
    let pack = Pack::parse(text).unwrap();
    let (mut profiles, refused) = install(&default, &bundled, vec![pack]);
    assert!(refused.is_empty(), "{refused:?}");
    profiles.pop().unwrap()
}

#[test]
fn the_shared_document_supplies_all_four_palettes() {
    let file = ThemeFile::parse(COMMON).unwrap();
    let profile = installed(COMMON);
    assert!(!profile.is_bundled());
    assert_eq!(profile.id(), "Nacht_1.2");
    assert_eq!(profile.name("en-GB"), "Nacht");
    assert_eq!(profile.theme(), profile.theme_for(Some(ProfileMode::Dark)));
    for mode in ProfileMode::ALL {
        let theme = profile.theme_for(Some(mode));
        let palette = file.palette(mode);
        let (rendered, _) = theme.portable_colours().unwrap();
        let marker = rendered.error_marker();
        assert_eq!(marker, palette.error_marker());
        assert_eq!(marker.is_some(), mode == ProfileMode::LightContrast);
        assert_eq!(rendered.error, palette.error);
        assert_eq!(theme.is_light(), !mode.is_dark());
        for (token, colour) in [
            (ColourToken::SurfaceWindow, palette.canvas),
            (ColourToken::SurfacePanel, palette.panel),
            (ColourToken::TextPrimary, palette.text),
            (ColourToken::TextSecondary, palette.secondary),
            (ColourToken::TextLink, palette.accent),
            (ColourToken::AccentFill, palette.accent_fill),
            (ColourToken::AccentOnFill, palette.on_accent),
            (ColourToken::SelectionFill, palette.selection),
            (ColourToken::BorderControl, palette.border),
            (ColourToken::StatusError, palette.error),
        ] {
            assert_eq!(
                theme.colour(token).opaque_rgb(),
                Some(colour),
                "{mode:?} {token:?}"
            );
        }
        assert_eq!(profile.replaced_for(Some(mode)), []);
        assert_eq!(profile.contrast_problems_for(Some(mode)), [], "{mode:?}");
    }
    assert!(profile.is_safe());
}

#[test]
fn the_product_default_keeps_personal_values_and_checks_safety_separately() {
    let source = format!("{COMMON}{PRODUCT}");
    let profile = installed(&source);
    let common = installed(COMMON);
    assert_eq!(profile.name("de-DE"), "Nacht");
    assert_eq!(profile.name("en-GB"), "Night");
    let expected = [GuardedToken::Colour(ColourToken::SafetyStopFill)];
    assert_eq!(profile.replaced_for(None), expected);
    assert_ne!(profile.contrast_problems_for(None), []);
    assert_eq!(profile.theme(), profile.theme_for(None));
    let dark = default_theme().unwrap();
    let dimmed = bundled_themes(&dark)
        .unwrap()
        .into_iter()
        .find(|t| t.id() == "dimmed")
        .unwrap();
    assert_eq!(
        profile.theme().colour(ColourToken::SurfacePanel),
        dimmed.theme().colour(ColourToken::SurfacePanel)
    );
    for mode in ProfileMode::ALL {
        assert_eq!(profile.theme_for(Some(mode)), common.theme_for(Some(mode)));
        assert_eq!(
            profile.replaced_for(Some(mode)),
            common.replaced_for(Some(mode))
        );
    }
}

#[test]
fn the_registry_rejects_bad_envelopes_and_preserves_optional_foreign_data() {
    let other = "[extensions.\"org.example.read\"]\nversion = 2\ndata = { rows = [1, 2] }\n";
    let source = format!("{COMMON}{other}{PRODUCT}");
    let mut document = crate::manifest::parse(&source).unwrap();
    let data = document.data("org.example.read").unwrap().clone();
    document.set_name("Day").unwrap();
    let output = document.to_toml().unwrap();
    let reopened = crate::manifest::parse(&output).unwrap();
    assert_eq!(reopened.data("org.example.read"), Some(&data));
    assert_eq!(reopened.version("org.example.read"), Some(2));
    let pack = Pack::parse(&output).unwrap();
    assert_eq!(pack.manifest().name, "Day");
    assert_eq!(pack.manifest().version, "1.2.3");
    assert_eq!(pack.manifest().author, "Team");
    assert_eq!(pack.manifest().licence, "MIT");
    for invalid in [
        COMMON.replace("schema = 2", "schema = 1"),
        COMMON.replace("schema = 2", "schema = 3"),
        COMMON.replace("#121314", "#FFFFFF"),
        source.replace("version = 2", "version = 2\nrequired = true"),
        source.replace("version = 1", "version = 2"),
        source.replace("base =", "unexpected ="),
        source.replace("stop-fill", "stop-icon"),
    ] {
        assert!(Pack::parse(&invalid).is_err(), "{invalid}");
    }
}

#[test]
fn the_document_limit_applies_to_the_complete_source() {
    let exact = format!("{COMMON}#{}", "x".repeat(MAX_FILE_BYTES - COMMON.len() - 1));
    assert!(Pack::parse(&exact).is_ok());
    assert!(Pack::parse(&(exact + "x")).is_err());
}

#[test]
fn the_installation_reserves_names_across_letter_case() {
    let default = default_theme().unwrap();
    assert!(default.is_bundled());
    let names = [
        "DaRk",
        "LIGHT",
        "Dimmed",
        "high-contrast-Light",
        "High-Contrast-Dark",
        "Own",
        "OWN",
    ];
    let packs = names.map(|id| Pack::parse(&COMMON.replace("Nacht_1.2", id)).unwrap());
    let (installed, refused) = install(&default, &[], Vec::from(packs));
    assert_eq!(installed.len(), 1);
    assert_eq!(refused.len(), names.len() - 1);
    assert!(
        refused
            .iter()
            .all(|one| matches!(one.error, ThemeError::Taken(_)))
    );
}

#[test]
fn checking_a_replacement_keeps_the_exact_id_and_refuses_a_case_collision() {
    let default = default_theme().unwrap();
    let bundled = bundled_themes(&default).unwrap();
    let users = [installed(COMMON)];
    let check = |source: &str| crate::api::check(source, &default, &bundled, &users);
    let same = check(COMMON).theme.unwrap();
    assert_eq!(same, users[0]);
    for name in ["nacht_1.2", "NACHT_1.2", "DiMmEd", "LiGHt", "dark"] {
        let report = check(&COMMON.replace("Nacht_1.2", name));
        assert_eq!(report.theme, None);
        let taken = ThemeError::Taken(name.to_owned());
        assert_eq!(report.findings, [ThemeFinding::Refused(taken)]);
    }
}

#[test]
fn the_specification_example_installs_with_its_name_and_product_default() {
    let night = include_str!("../../../docs/spec/theme-pack/2/examples/night/profile.theme.toml");
    let example = installed(night);
    assert_eq!(example.id(), "night");
    assert_eq!(example.name("en-GB"), "Night");
    assert_eq!(example.name("de-DE"), "Nacht");
    assert_eq!(
        example.theme().colour(ColourToken::SurfaceWindow),
        crate::api::Colour::opaque(0x12, 0x13, 0x14)
    );
    assert_ne!(example.theme(), example.theme_for(Some(ProfileMode::Dark)));
    assert!(example.is_safe());
}

#[test]
fn replacing_a_base_with_its_descendant_would_break_reload() {
    let default = default_theme().unwrap();
    let bundled = bundled_themes(&default).unwrap();
    let profile = |id: &str, base: &str| {
        let header = COMMON.replace("Nacht_1.2", id);
        let extension = PRODUCT.replace("dimmed", base);
        format!("{header}{extension}")
    };
    let roots = [profile("A", "dark"), profile("B", "A"), profile("C", "B")];
    let packs = roots
        .iter()
        .map(|text| Pack::parse(text).unwrap())
        .collect();
    let (users, refused) = install(&default, &bundled, packs);
    assert_eq!(refused, []);
    let report = crate::api::check(&profile("A", "C"), &default, &bundled, &users);
    let error = ThemeError::NoBase("C".to_owned());
    assert_eq!(report.findings, [ThemeFinding::Refused(error)]);
    assert_eq!(report.theme, None);
}

#[test]
fn shared_controls_use_the_checked_error_ink_on_custom_hover_surfaces() {
    let source = format!("{COMMON}hovered = \"#4A4A4A\"\nerror = \"#A0A0A0\"\n");
    let file = ThemeFile::parse(&source).unwrap();
    let profile = installed(&source);
    let dark = Some(ProfileMode::Dark);
    let theme = profile.theme_for(dark);
    let (rendered, controls) = theme.portable_colours().unwrap();
    // A grey error is also too close to the colour of a success.
    let expected = [ColourToken::StatusError, ColourToken::StatusErrorText];
    let expected = expected.map(GuardedToken::Colour);
    assert_eq!(profile.replaced_for(dark), expected);
    assert_eq!(profile.replaced(), profile.replaced_for(dark));
    assert_eq!(
        report(&source).findings,
        expected.map(|token| ThemeFinding::Replaced {
            mode: FindingMode::DefaultAndDark,
            token,
            place: None,
        })
    );
    assert_ne!(rendered.error, file.palette(ProfileMode::Dark).error);
    assert_eq!(
        Some(rendered.error),
        theme.colour(ColourToken::StatusErrorText).opaque_rgb()
    );
    assert_eq!(controls, file.controls(ProfileMode::Dark));
    assert!(profile.is_safe());
}

fn report(source: &str) -> ThemeCheck {
    let default = default_theme().unwrap();
    let bundled = bundled_themes(&default).unwrap();
    crate::api::check(source, &default, &bundled, &[])
}

#[test]
fn report_includes_the_explicit_dark_mode_of_a_profile_with_a_separate_default() {
    let source = format!(
        r##"{COMMON}hovered = "#4A4A4A"
error = "#A0A0A0"
[extensions."org.spurwerk.spurwerk"]
version = 1
[extensions."org.spurwerk.spurwerk".data]
base = "dark"
"##
    );
    let checked = report(&source);
    let profile = checked.theme.unwrap();
    let tokens = [ColourToken::StatusError, ColourToken::StatusErrorText];
    let tokens = tokens.map(GuardedToken::Colour);
    assert_eq!(profile.replaced(), []);
    assert_eq!(profile.replaced_for(Some(ProfileMode::Dark)), tokens);
    assert_eq!(
        checked.findings,
        tokens.map(|token| ThemeFinding::Replaced {
            mode: FindingMode::Explicit(ProfileMode::Dark),
            token,
            place: None,
        })
    );
}

#[test]
fn report_covers_each_common_palette_without_borrowing_a_product_line() {
    let source = format!(
        r##"{COMMON}raised = "#414141"
link = "#A0A0A0"
border = "#FFFFFF"
[light]
raised = "#CDCDCD"
link = "#656565"
border = "#000000"
[dark-contrast]
raised = "#333333"
link = "#AAAAAA"
[light-contrast]
raised = "#D1D1D1"
link = "#505050"
[extensions."org.spurwerk.spurwerk"]
version = 1
[extensions."org.spurwerk.spurwerk".data.tokens.text]
link = "#303030"
"##
    );
    let report = report(&source);
    let profile = report.theme.expect("valid shared palettes");
    let mut count = 0;
    for mode in ProfileMode::ALL {
        let problems = profile.contrast_problems_for(Some(mode));
        assert!(
            problems.iter().any(|problem| {
                problem.foreground == [ColourToken::TextLink]
                    && problem.background == ColourToken::SurfaceRaised
            }),
            "{mode:?} {problems:?}"
        );
        count += problems.len();
        for problem in problems {
            let finding = ThemeFinding::Contrast {
                mode: FindingMode::Explicit(mode),
                problem,
                place: None,
            };
            assert!(report.findings.contains(&finding), "{finding:?}");
        }
    }
    let warnings = report
        .findings
        .iter()
        .filter(|finding| {
            matches!(
                finding,
                ThemeFinding::Contrast {
                    mode: FindingMode::Explicit(_),
                    ..
                }
            )
        })
        .count();
    assert_eq!(warnings, count);
}

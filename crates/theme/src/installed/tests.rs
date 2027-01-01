// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use super::*;
use crate::bundled::bundled_themes;
use crate::colour::Colour;
use crate::test_pack::pack;
use crate::token::ColourToken;

const RED: Colour = Colour::opaque(0xda, 0x1a, 0x32);

fn install_all(packs: Vec<Pack>) -> (Vec<InstalledTheme>, Vec<RefusedTheme>) {
    let dark = default_theme().unwrap();
    install(&dark, &bundled_themes(&dark).unwrap(), packs)
}

fn only(packs: Vec<Pack>) -> InstalledTheme {
    let (mut themes, refused) = install_all(packs);
    assert_eq!(refused, []);
    themes.pop().unwrap()
}

#[test]
fn a_theme_with_one_token_inherits_the_rest() {
    let dark = default_theme().unwrap();
    let theme = only(vec![pack(
        "own",
        "dark",
        "[surface]\nwindow = \"#010203\"\n",
    )]);
    let changed: Vec<_> = ColourToken::ALL
        .iter()
        .filter(|token| theme.theme().colour(**token) != dark.theme().colour(**token))
        .collect();
    // The header of a panel refers to the surface of the window.
    let expected = [&ColourToken::SurfaceWindow, &ColourToken::PanelHeaderFill];
    assert_eq!(changed, expected);
    assert_eq!(theme.replaced(), []);
}

#[test]
fn tokens_of_a_base_theme_follow_the_one_they_refer_to() {
    let theme = only(vec![pack("own", "dark", "[status]\nerror = \"#FF9090\"\n")]);
    let border = theme.theme().colour(ColourToken::FieldBorderError);
    assert_eq!(border, Colour::opaque(0xff, 0x90, 0x90));
}

#[test]
fn themes_build_on_one_another_in_any_order() {
    let (themes, refused) = install_all(vec![
        pack("a", "b", "[text]\nlink = \"#FFFFFF\"\n"),
        pack("b", "dark", "[surface]\nwindow = \"#010203\"\n"),
    ]);
    assert_eq!(refused, []);
    let ids: Vec<_> = themes.iter().map(InstalledTheme::id).collect();
    assert_eq!(ids, ["a", "b"]);
    let window = |theme: &InstalledTheme| theme.theme().colour(ColourToken::SurfaceWindow);
    assert!(
        themes
            .iter()
            .all(|theme| window(theme) == Colour::opaque(1, 2, 3))
    );
}

#[test]
fn a_safety_colour_that_cannot_be_read_comes_from_the_base() {
    for colour in ["#1A1B1E", "#FFFFFF00"] {
        let tokens = format!("[safety]\nstop-fill = \"{colour}\"\n");
        let theme = only(vec![pack("own", "dark", &tokens)]);
        assert_eq!(theme.theme().colour(ColourToken::SafetyStopFill), RED);
        let expected = [GuardedToken::Colour(ColourToken::SafetyStopFill)];
        assert_eq!(theme.replaced(), expected);
    }
}

#[test]
fn a_safety_colour_comes_from_the_first_base_where_it_can_be_read() {
    let light = "[canvas]\nbackground = \"#FFFFFF\"\n[control-panel]\noccupied = \"#000000\"\n\
                 short-circuit = \"#B00000\"\nsignal-stop = \"#B00000\"\n";
    let theme = only(vec![
        pack("bright", "dark", light),
        pack("own", "bright", "[control-panel]\noccupied = \"#FEFEFE\"\n"),
    ]);
    let occupied = theme.theme().colour(ColourToken::ControlPanelOccupied);
    assert_eq!(occupied, Colour::opaque(0, 0, 0));
}

#[test]
fn a_theme_whose_surfaces_hide_a_safety_colour_is_refused() {
    for tokens in [
        "[canvas]\nbackground = \"#FFFFFF\"\n",
        "[surface]\npanel = \"safety.stop-fill\"\n",
        "[surface]\npanel = \"#00000080\"\n",
    ] {
        let (themes, refused) = install_all(vec![pack("own", "dark", tokens)]);
        assert!(themes.is_empty(), "{tokens}");
        let error = &refused.first().unwrap().error;
        assert!(matches!(error, ThemeError::Unreadable(_)), "{error}");
    }
}

#[test]
fn a_user_theme_can_inherit_every_colour_from_each_bundled_theme() {
    let dark = default_theme().unwrap();
    for base in bundled_themes(&dark).unwrap() {
        let theme = only(vec![pack("own", base.id(), "")]);
        assert!(theme.replaced().is_empty(), "{}", base.id());
        for token in ColourToken::ALL {
            assert_eq!(
                theme.theme().colour(*token),
                base.theme().colour(*token),
                "{} in {}",
                token.name(),
                base.id()
            );
        }
    }
}

#[test]
fn the_first_available_base_can_be_a_bundled_theme() {
    let own = only(vec![pack(
        "own",
        "light",
        "[safety]\nstop-fill = \"#FFFFFF00\"\n",
    )]);
    assert_eq!(
        own.theme().colour(ColourToken::SurfacePanel),
        Colour::opaque(255, 255, 255)
    );
    assert_eq!(own.theme().colour(ColourToken::SafetyStopFill), RED);
    assert_eq!(
        own.replaced(),
        [GuardedToken::Colour(ColourToken::SafetyStopFill)]
    );
}

#[test]
fn a_low_contrast_elsewhere_is_only_a_warning() {
    let theme = only(vec![pack("own", "dark", "[text]\nlink = \"#303030\"\n")]);
    assert_eq!(theme.replaced(), []);
    let problems = theme.contrast_problems();
    assert_ne!(problems, []);
    let is_link = |problem: &ContrastProblem| problem.foreground == [ColourToken::TextLink];
    assert!(problems.iter().all(is_link));
}

#[test]
fn a_theme_that_does_not_end_at_the_default_is_refused() {
    let (themes, mut refused) = install_all(vec![
        pack("a", "b", ""),
        pack("b", "a", ""),
        pack("c", "missing", ""),
        pack("dark", "dark", ""),
        pack(
            "e",
            "dark",
            "[text]\nlink = \"text.primary\"\nprimary = \"text.link\"\n",
        ),
        pack("f", "e", ""),
    ]);
    assert_eq!(themes, []);
    refused.sort_by(|first, second| first.id.cmp(&second.id));
    let errors: Vec<_> = refused.into_iter().map(|one| one.error).collect();
    let no_base = |id: &str| ThemeError::NoBase(id.to_owned());
    let expected = [
        no_base("b"),
        no_base("a"),
        no_base("missing"),
        ThemeError::Taken("dark".to_owned()),
        ThemeError::ReferenceDepth {
            token: "text.primary",
        },
        no_base("e"),
    ];
    assert_eq!(errors, expected);
}

#[test]
fn a_chain_of_themes_has_a_largest_length() {
    let chain = (0..=MAX_BASES).map(|index| {
        let base = index
            .checked_sub(1)
            .map_or("dark".to_owned(), |one| format!("t{one}"));
        pack(&format!("t{index}"), &base, "")
    });
    let (themes, refused) = install_all(chain.collect());
    assert_eq!(themes.len(), MAX_BASES);
    assert_eq!(refused.first().unwrap().error, ThemeError::TooManyBases);
}

#[test]
fn the_default_theme_has_a_name_in_each_language() {
    let theme = default_theme().unwrap();
    assert!(theme.is_safe());
    assert_eq!(theme.id(), "dark");
    assert_eq!(theme.name("en-GB"), "Dark");
    assert_eq!(theme.name("de-DE"), "Dunkel");
    assert_ne!(theme.name("fr-FR"), "");
}

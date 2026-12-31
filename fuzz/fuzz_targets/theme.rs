// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a complete portable profile and checks each mode against the railway safety requirements.

#![no_main]

use std::hint;
use std::str;

use libfuzzer_sys::fuzz_target;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::Pack;
use spwk_theme::api::ProfileMode;

fuzz_target!(|input: &[u8]| {
    if let Ok(text) = str::from_utf8(input) {
        read(text);
    }
});

fn read(text: &str) {
    let default = spwk_theme::api::default_theme().expect("the default theme is valid");
    let bundled = spwk_theme::api::bundled_themes(&default).expect("the bundled themes are valid");
    let check = spwk_theme::api::check(text, &default, &bundled, &[]);
    let is_usable = match Pack::parse(text) {
        Ok(pack) => install(&default, &bundled, pack),
        Err(error) => {
            hint::black_box(error.to_string());
            false
        }
    };
    assert_eq!(check.theme.is_some(), is_usable, "the check disagrees");
}

/// Installs the theme and tells whether it can be chosen.
fn install(default: &InstalledTheme, bundled: &[InstalledTheme], pack: Pack) -> bool {
    let (themes, refused) = spwk_theme::api::install(default, bundled, vec![pack]);
    assert_eq!(themes.len() + refused.len(), 1, "a theme was lost");
    for theme in &themes {
        // Taking the values of the base themes once has to be enough.
        assert!(theme.is_safe(), "a safety control or state is hidden");
        for mode in std::iter::once(None).chain(ProfileMode::ALL.map(Some)) {
            hint::black_box(theme.contrast_problems_for(mode));
            hint::black_box(theme.replaced_for(mode));
        }
        hint::black_box(theme.name("de-DE"));
    }
    for one in &refused {
        hint::black_box(one.error.to_string());
    }
    !themes.is_empty()
}

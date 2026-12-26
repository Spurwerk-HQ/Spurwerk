// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a theme pack that anyone could have written, up to the check of its contrasts.
//!
//! The input holds the files of the pack, separated by [`SEPARATOR`], the manifest first. An empty
//! manifest stands for [`MANIFEST`]. The theme gets what it does not set from the default theme.

#![no_main]

use std::hint;
use std::str;

use libfuzzer_sys::fuzz_target;
use spwk_theme::api::InstalledTheme;
use spwk_theme::api::Pack;
use spwk_theme::api::PackSource;
use spwk_theme::api::TokenFile;

const SEPARATOR: &str = "---\n";
const MANIFEST: &str = include_str!("../corpus/theme/manifest.txt");

fuzz_target!(|input: &[u8]| {
    if let Ok(text) = str::from_utf8(input) {
        read(text);
    }
});

fn read(text: &str) {
    let mut files = text.split(SEPARATOR);
    let manifest = files.next().filter(|file| !file.is_empty());
    let token_files: Vec<TokenFile<'_>> = files
        .map(|text| TokenFile {
            name: "tokens.toml",
            text,
        })
        .collect();
    let source = PackSource {
        manifest: manifest.unwrap_or(MANIFEST),
        token_files: &token_files,
    };
    let default = spwk_theme::api::default_theme().expect("the default theme is valid");
    let check = spwk_theme::api::check(&source, &default, &[], &[]);
    let is_usable = match Pack::parse(&source) {
        Ok(pack) => install(&default, pack),
        Err(error) => {
            hint::black_box(error.to_string());
            false
        }
    };
    assert_eq!(check.theme.is_some(), is_usable, "the check disagrees");
}

/// Installs the theme and tells whether it can be chosen.
fn install(default: &InstalledTheme, pack: Pack) -> bool {
    let (themes, refused) = spwk_theme::api::install(default, &[], vec![pack]);
    assert_eq!(themes.len() + refused.len(), 1, "a theme was lost");
    for theme in &themes {
        // Taking the values of the base themes once has to be enough.
        assert!(theme.is_safe(), "a safety control or state is hidden");
        hint::black_box(theme.contrast_problems());
        hint::black_box(theme.name("de-DE"));
    }
    for one in &refused {
        hint::black_box(one.error.to_string());
    }
    !themes.is_empty()
}

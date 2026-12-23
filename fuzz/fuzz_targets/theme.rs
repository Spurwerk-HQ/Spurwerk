// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a theme pack that anyone could have written, up to the check of its contrasts.
//!
//! The input holds the files of the pack, separated by [`SEPARATOR`]. An empty file stands for that
//! of the Dark theme, so that a change of one file still gives a theme with every token.

#![no_main]

use std::hint;
use std::str;

use libfuzzer_sys::fuzz_target;
use spwk_theme::api::Pack;
use spwk_theme::api::PackSource;
use spwk_theme::api::Theme;
use spwk_theme::api::TokenFile;

const SEPARATOR: &str = "---\n";
const MANIFEST: &str = include_str!("../../crates/theme/themes/dark/theme.toml");
const TOKEN_FILES: [&str; 4] = [
    include_str!("../../crates/theme/themes/dark/colours.toml"),
    include_str!("../../crates/theme/themes/dark/layout.toml"),
    include_str!("../../crates/theme/themes/dark/motion.toml"),
    include_str!("../../crates/theme/themes/dark/typography.toml"),
];

fuzz_target!(|input: &[u8]| {
    if let Ok(text) = str::from_utf8(input) {
        read(text);
    }
});

fn read(text: &str) {
    let mut files = text.split(SEPARATOR);
    let mut next_or = |bundled| {
        files
            .next()
            .filter(|file| !file.is_empty())
            .unwrap_or(bundled)
    };
    let manifest = next_or(MANIFEST);
    let mut texts = TOKEN_FILES.map(next_or).to_vec();
    texts.extend(files);
    let token_files: Vec<TokenFile<'_>> = texts
        .into_iter()
        .map(|text| TokenFile {
            name: "tokens.toml",
            text,
        })
        .collect();
    let source = PackSource {
        manifest,
        token_files: &token_files,
    };
    match Pack::parse(&source).and_then(|pack| Theme::resolve(&pack)) {
        Ok(theme) => {
            hint::black_box(spwk_theme::api::check_contrast(&theme));
        }
        Err(error) => {
            hint::black_box(error.to_string());
        }
    }
}

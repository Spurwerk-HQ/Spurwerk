// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reads a language pack that anyone could have written, up to the texts of its messages.
//!
//! The input holds the files of the pack, separated by [`SEPARATOR`], the manifest first. An empty
//! manifest stands for that of German, so that the pack overrides a bundled language.

#![no_main]

use std::hint;
use std::str;

use libfuzzer_sys::fuzz_target;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::CatalogueFile;
use spwk_l10n::api::Languages;
use spwk_l10n::api::Number;
use spwk_l10n::api::Pack;
use spwk_l10n::api::PackSource;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::is_blank;

const SEPARATOR: &str = "---\n";
const MANIFEST: &str = include_str!("../../crates/l10n/languages/de-DE/language.toml");

/// The messages that the samples define; `dialog-close` is one of the program.
const IDS: [MessageId; 4] = [
    MessageId::new("a"),
    MessageId::new("b"),
    MessageId::new("c"),
    MessageId::new("dialog-close"),
];

fuzz_target!(|input: &[u8]| {
    if let Ok(text) = str::from_utf8(input) {
        read(text);
    }
});

fn read(text: &str) {
    let mut files = text.split(SEPARATOR);
    let manifest = files.next().filter(|file| !file.is_empty());
    let catalogue: Vec<CatalogueFile<'_>> = files
        .map(|text| CatalogueFile {
            name: "messages.ftl",
            text,
        })
        .collect();
    let source = PackSource {
        manifest: manifest.unwrap_or(MANIFEST),
        catalogue: &catalogue,
    };
    let languages = Languages::bundled().expect("the bundled languages are valid");
    let check = spwk_l10n::api::check(&source, &languages);
    let check = check.expect("the bundled languages are valid");
    match Pack::parse(&source) {
        Ok(pack) => {
            assert!(check.pack.is_some(), "the check disagrees");
            show(pack);
        }
        Err(error) => {
            assert!(check.pack.is_none(), "the check disagrees");
            hint::black_box(error.to_string());
        }
    }
}

/// Asks for every text, as the program does once the user chose the language.
fn show(pack: Pack) {
    let tag = pack.manifest().tag.clone();
    let languages = Languages::with_user_packs(vec![pack]);
    let languages = languages.expect("the bundled languages are valid");
    let translator = Translator::new(&languages, &tag).expect("the pack has this tag");
    let count = Number {
        value: 1234.5,
        decimals: 1,
    };
    let arguments = Arguments::new().text("name", "x").number("count", count);
    for id in IDS {
        hint::black_box(translator.text(id));
        hint::black_box(translator.text_with(id, &arguments));
    }
    let close = translator.text(MessageId::new("dialog-close"));
    assert!(!is_blank(&close), "a control lost its text");
    let conventions = translator.conventions();
    let shown = conventions.format_number(count);
    let digits: String = shown.chars().filter(char::is_ascii_digit).collect();
    assert_eq!(digits, "12345", "a number changed its digits");
    let read = conventions.read_number(&shown);
    assert_eq!(read, Some(count.value), "a number is read as another one");
}

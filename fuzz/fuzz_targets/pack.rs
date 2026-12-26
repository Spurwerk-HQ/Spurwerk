// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Unpacks a theme or a language from a ZIP file that anyone could have made, and reads it.

#![no_main]

use std::hint;

use libfuzzer_sys::fuzz_target;
use spwk_l10n::api::CatalogueFile;
use spwk_ports_platform::api::ByteLimit;
use spwk_theme::api::TokenFile;
use spwk_user_packs::api::PackContent;
use spwk_user_packs::api::PackFile;
use spwk_user_packs::api::PackShape;
use spwk_user_packs::api::unpack;

const LARGEST: u64 = 1 << 16;
const ALL: u64 = 1 << 17;
const THEME: PackShape = PackShape {
    manifest: spwk_theme::api::MANIFEST_NAME,
    endings: &[
        ("toml", ByteLimit::new(LARGEST)),
        ("txt", ByteLimit::new(LARGEST)),
    ],
    files: 4,
    size: ByteLimit::new(ALL),
};
const LANGUAGE: PackShape = PackShape {
    manifest: spwk_l10n::api::MANIFEST_NAME,
    endings: &[
        ("toml", ByteLimit::new(LARGEST)),
        ("ftl", ByteLimit::new(LARGEST)),
        ("ttf", ByteLimit::new(LARGEST)),
    ],
    files: 4,
    size: ByteLimit::new(ALL),
};

/// The pack in `archive`, which has to keep to its `shape`.
fn checked(archive: &[u8], shape: &PackShape) -> Option<PackContent> {
    let pack = unpack(archive, shape).ok()?;
    assert!(pack.files.len() <= shape.files);
    assert!(pack.files.iter().any(|file| file.name == shape.manifest));
    let sizes = pack.files.iter().map(|file| file.content.len() as u64);
    assert!(sizes.clone().all(|size| size <= LARGEST));
    assert!(sizes.sum::<u64>() <= ALL);
    for file in &pack.files {
        assert!(!file.name.contains(['/', '\\']), "the name leads elsewhere");
    }
    Some(pack)
}

/// The names and texts of the files other than `manifest` with `ending`.
fn texts<'a>(
    pack: &'a PackContent,
    manifest: &str,
    ending: &str,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    let is_wanted = move |file: &&PackFile| file.name != manifest && file.name.ends_with(ending);
    let files = pack.files.iter().filter(is_wanted);
    files.filter_map(|file| Some((file.name.as_str(), file.text().ok()?)))
}

fn manifest<'a>(pack: &'a PackContent, name: &str) -> Option<&'a str> {
    let file = pack.files.iter().find(|file| file.name == name)?;
    file.text().ok()
}

fn read_theme(archive: &[u8]) -> Option<()> {
    let pack = checked(archive, &THEME)?;
    let files = texts(&pack, THEME.manifest, ".toml");
    let token_files: Vec<_> = files.map(|(name, text)| TokenFile { name, text }).collect();
    let source = spwk_theme::api::PackSource {
        manifest: manifest(&pack, THEME.manifest)?,
        token_files: &token_files,
    };
    hint::black_box(spwk_theme::api::Pack::parse(&source).ok()?);
    Some(())
}

fn read_language(archive: &[u8]) -> Option<()> {
    let pack = checked(archive, &LANGUAGE)?;
    let files = texts(&pack, LANGUAGE.manifest, ".ftl");
    let catalogue: Vec<_> = files
        .map(|(name, text)| CatalogueFile { name, text })
        .collect();
    let source = spwk_l10n::api::PackSource {
        manifest: manifest(&pack, LANGUAGE.manifest)?,
        catalogue: &catalogue,
    };
    hint::black_box(spwk_l10n::api::Pack::parse(&source).ok()?);
    Some(())
}

fuzz_target!(|archive: &[u8]| {
    hint::black_box((read_theme(archive), read_language(archive)));
});

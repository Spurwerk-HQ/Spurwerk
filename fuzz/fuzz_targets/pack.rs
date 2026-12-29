// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Unpacks a theme or a language from a ZIP file that anyone could have made.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_ports_platform::api::ByteLimit;
use spwk_user_packs::api::PackShape;
use spwk_user_packs::api::unpack;

const LARGEST: u64 = spwk_theme::api::MAX_FILE_BYTES as u64;
const SHAPE: PackShape = PackShape {
    manifest: spwk_theme::api::MANIFEST_NAME,
    endings: &[("toml", ByteLimit::new(LARGEST))],
    files: 1,
};

fuzz_target!(|archive: &[u8]| {
    let Ok(pack) = unpack(archive, &SHAPE) else {
        return;
    };
    assert!(pack.files.len() <= SHAPE.files);
    assert!(pack.files.iter().any(|file| file.name == SHAPE.manifest));
    for file in pack.files {
        assert!(file.content.len() as u64 <= LARGEST);
        if let Ok(text) = std::str::from_utf8(&file.content) {
            let _result = spwk_theme::api::Pack::parse(text);
        }
        assert!(!file.name.contains(['/', '\\']), "the name leads elsewhere");
    }
});

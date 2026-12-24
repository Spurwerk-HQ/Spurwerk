// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Unpacks a theme or a language from a ZIP file that anyone could have made.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_ports_platform::api::ByteLimit;
use spwk_user_packs::api::PackShape;
use spwk_user_packs::api::unpack;

const LARGEST: u64 = 1 << 16;
const SHAPE: PackShape = PackShape {
    manifest: "theme.toml",
    endings: &[("toml", ByteLimit::new(LARGEST))],
    files: 4,
};

fuzz_target!(|archive: &[u8]| {
    let Ok(pack) = unpack(archive, &SHAPE) else {
        return;
    };
    assert!(pack.files.len() <= SHAPE.files);
    assert!(pack.files.iter().any(|file| file.name == SHAPE.manifest));
    for file in pack.files {
        assert!(file.content.len() as u64 <= LARGEST);
        assert!(!file.name.contains(['/', '\\']), "the name leads elsewhere");
    }
});

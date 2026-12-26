// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Samples that the fuzz targets start from.

use std::env;
use std::fs;
use std::io;
use std::path::Path;

use crate::contract::Violation;
use crate::specification::UPDATE;

/// Checks that the sample `name` of the fuzz target `target` holds `content`, or writes it if the
/// environment asks for it.
///
/// # Errors
///
/// Returns a violation if it holds something else or cannot be written.
pub fn check_fuzz_seed(target: &str, name: &str, content: &[u8]) -> Result<(), Violation> {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fuzz/corpus");
    let folder = corpus.join(target);
    let file = folder.join(name);
    let write = || -> io::Result<()> {
        fs::create_dir_all(&folder)?;
        fs::write(&file, content)
    };
    if env::var_os(UPDATE).is_some() {
        return write().map_err(|error| Violation {
            rule: "a sample of a fuzz target can be written",
            observed: format!("{}: {error}", file.display()),
        });
    }
    if fs::read(&file).is_ok_and(|known| known == content) {
        return Ok(());
    }
    Err(Violation {
        rule: "a sample of a fuzz target is what the code makes",
        observed: format!("{} differs; run the test with {UPDATE}=1", file.display()),
    })
}

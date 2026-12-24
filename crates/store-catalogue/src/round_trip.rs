// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the fuzz target checks.

use crate::import;
use crate::published;

/// Whether the data set in `json` is still the same after writing and reading it again. Content
/// that is refused passes too.
#[must_use]
pub fn survives_writing(json: &[u8]) -> bool {
    if let Ok((import, order)) = import::read(json) {
        let written = import::write(&import, order);
        return written.is_ok_and(|written| import::read(&written) == Ok((import, order)));
    }
    let Ok(set) = published::read_published(json) else {
        return true;
    };
    let written = published::write_published(&set);
    written.is_ok_and(|written| published::read_published(&written) == Ok(set))
}

#[cfg(test)]
mod tests {
    use super::*;

    const IMPORTED: &[u8] = include_bytes!("../../../fuzz/corpus/catalogue/imported.json");
    const PUBLISHED: &[u8] = include_bytes!("../../../fuzz/corpus/catalogue/published.json");

    #[test]
    fn the_samples_of_the_fuzz_target_are_data_sets() {
        assert!(import::read(IMPORTED).is_ok());
        assert!(published::read_published(PUBLISHED).is_ok());
        assert!(survives_writing(IMPORTED) && survives_writing(PUBLISHED));
    }
}

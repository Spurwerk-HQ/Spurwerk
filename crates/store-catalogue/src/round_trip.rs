// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the fuzz target checks.

use crate::data_set;

/// Whether the data set in `json` is still the same after writing and reading it again. Content
/// that is refused passes too.
#[must_use]
pub fn survives_writing(json: &[u8]) -> bool {
    let Ok((import, order)) = data_set::read(json) else {
        return true;
    };
    let Ok(written) = data_set::write(&import, order) else {
        return false;
    };
    data_set::read(&written) == Ok((import, order))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &[u8] = include_bytes!("../../../fuzz/corpus/catalogue/imported.json");

    #[test]
    fn the_sample_of_the_fuzz_target_is_a_data_set() {
        assert!(data_set::read(SAMPLE).is_ok());
        assert!(survives_writing(SAMPLE));
    }
}

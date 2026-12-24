// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every file that is read has to survive.

use spwk_ports_storage::api::Storage;

use crate::price_file::PriceFile;

/// Whether `json` is refused, or gives a list that is written and read again without a change.
#[must_use]
pub fn survives_writing(json: &[u8]) -> bool {
    let Ok(opened) = PriceFile.read(json) else {
        return true;
    };
    let written = PriceFile.write(&opened.scope);
    written.is_ok_and(|json| {
        PriceFile
            .read(&json)
            .is_ok_and(|again| again.scope == opened.scope)
    })
}

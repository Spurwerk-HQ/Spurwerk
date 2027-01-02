// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Takes the metadata out of an image that anyone could have made, and reads what is left.

#![no_main]

use libfuzzer_sys::fuzz_target;
use spwk_attachment::api::Attachment;

fuzz_target!(|image: &[u8]| {
    if let Ok(attachment) = Attachment::new(image, "") {
        let again = Attachment::new(attachment.content(), "");
        assert_eq!(again, Ok(attachment));
    }
});

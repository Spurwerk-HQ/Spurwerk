// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The text of a file whose lines come from different times.

use std::borrow::Cow;

use spwk_shared_kernel::api::windows_1252;

/// The text of `file`, whose lines are UTF-8 or, where they are not, Windows-1252.
pub(crate) fn text(file: &[u8]) -> Cow<'_, str> {
    if let Ok(text) = std::str::from_utf8(file) {
        return text.into();
    }
    let lines = file.split_inclusive(|byte| *byte == b'\n');
    let lines = lines.map(|line| {
        std::str::from_utf8(line).map_or_else(|_| windows_1252(line).into(), Cow::from)
    });
    lines.collect::<String>().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_is_read_in_its_own_encoding() {
        let file = b"A \xe4 \x96 \x81\r\nB \xc3\xa4\nC \x80";
        let expected = "A \u{e4} \u{2013} \u{81}\r\nB \u{e4}\nC \u{20ac}";
        assert_eq!(text(file), expected);
        assert_eq!(text("ä\n€".as_bytes()), "ä\n€");
    }
}

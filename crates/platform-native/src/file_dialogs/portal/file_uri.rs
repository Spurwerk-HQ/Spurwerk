// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The addresses of files that the portal returns.

use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

/// The number of hexadecimal digits after a percent sign.
const DIGITS: usize = 2;

/// The path of an absolute file on this computer that `uri` names (RFC 8089).
pub(super) fn path_of(uri: &str) -> Option<PathBuf> {
    let rest = uri.strip_prefix("file://")?;
    let rest = rest.strip_prefix("localhost").unwrap_or(rest);
    let path = decoded(rest.as_bytes())?;
    path.starts_with(b"/")
        .then(|| PathBuf::from(OsString::from_vec(path)))
}

/// The bytes behind the percent signs (RFC 3986, section 2.1).
fn decoded(mut text: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = Vec::with_capacity(text.len());
    while let Some((&first, rest)) = text.split_first() {
        if first != b'%' {
            bytes.push(first);
            text = rest;
            continue;
        }
        let (digits, rest) = rest.split_at_checked(DIGITS)?;
        let is_number = digits.iter().all(u8::is_ascii_hexdigit);
        let digits = str::from_utf8(digits).ok().filter(|_| is_number)?;
        bytes.push(u8::from_str_radix(digits, 16).ok()?);
        text = rest;
    }
    Some(bytes)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn an_address_of_a_file_becomes_its_path() {
        let path = path_of("file:///home/me/H%C3%A4fen%20100%25.spwk");
        assert_eq!(path.as_deref(), Some(Path::new("/home/me/Häfen 100%.spwk")));
        let path = path_of("file://localhost/a");
        assert_eq!(path.as_deref(), Some(Path::new("/a")));
    }

    #[test]
    fn other_addresses_have_no_path() {
        for uri in [
            "https://spurwerk.example/a",
            "file://server/a",
            "file:///a%2",
            "file:///a%+1",
        ] {
            assert_eq!(path_of(uri), None, "{uri}");
        }
    }
}

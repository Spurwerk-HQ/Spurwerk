// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The address of a web page.

use std::fmt::Display;
use std::fmt::Formatter;

use crate::plain_line::is_disguising;

/// The most bytes of an address.
const LONGEST: usize = 2048;
const SCHEMES: [&str; 2] = ["https://", "http://"];

/// The address of a page of the web that the user can open. It holds nothing that another program than a
/// browser could take for itself, and is shown as it is written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebAddress(String);

impl WebAddress {
    /// The address that `text` gives, or `None` if it gives no page of the web.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        let rest = SCHEMES
            .iter()
            .find_map(|scheme| text.strip_prefix(scheme))?;
        let host = rest.split(['/', '?', '#']).next()?;
        let is_plain = |letter: char| {
            !letter.is_whitespace() && !is_disguising(letter) && !"\"'<>\\^`{|}".contains(letter)
        };
        let is_address = !host.is_empty() && !host.contains('@') && text.chars().all(is_plain);
        (is_address && text.len() <= LONGEST).then(|| Self(text.to_owned()))
    }

    /// The address as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for WebAddress {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pages_of_the_web_have_an_address() {
        let page = "https://example.org/track?id=1#part";
        let address = WebAddress::parse(&format!(" {page} ")).unwrap();
        assert_eq!(address.as_str(), page);
        assert!(WebAddress::parse("http://example.org").is_some());
        for text in [
            "",
            "example.org",
            "https://",
            "https:///page",
            "file:///C:/plan.pdf",
            "javascript:alert(1)",
            "https://example.org/a b",
            "https://example.org/\" --option",
            "https://someone@example.org",
            "https://example.org/\u{202e}gro.elpmaxe",
        ] {
            assert_eq!(WebAddress::parse(text), None, "{text}");
        }
        let long = format!("https://example.org/{}", "a".repeat(LONGEST));
        assert_eq!(WebAddress::parse(&long), None);
    }
}

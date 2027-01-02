// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Texts that spreadsheet programs take for formulas.

/// Whether a spreadsheet program may compute with `text` instead of showing it.
///
/// Behind a plus or minus sign, a number, an article number and plain words are no danger: without
/// brackets, quotation marks and other operators they call no function and name no other file.
#[must_use]
pub fn is_formula(text: &str) -> bool {
    let text = text.trim_start();
    if let Some(rest) = text.strip_prefix(['+', '-']) {
        return !rest.chars().all(is_plain);
    }
    text.starts_with(['=', '@'])
}

fn is_plain(sign: char) -> bool {
    sign.is_alphanumeric() || sign.is_whitespace() || matches!(sign, '.' | ',' | '-' | '/')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_differ_from_numbers_and_article_numbers() {
        for text in [
            "=1+1",
            "=HYPERLINK(\"http://example.org\";\"x\")",
            "@SUM(1)",
            " =1",
            "+1+1",
            "-SUM(1)",
            "+tool|'x'!A0",
            "--(1)",
        ] {
            assert!(is_formula(text), "{text}");
        }
        for text in [
            "",
            "G230",
            "24-105",
            "1+1",
            "a=b",
            "me@example",
            "-5",
            "+4,5",
            "-24/105",
            "+G 230",
            "- Gerade, lang",
        ] {
            assert!(!is_formula(text), "{text}");
        }
    }
}

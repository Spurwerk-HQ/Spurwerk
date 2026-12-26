// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Texts for the user that view code writes itself (R-L10N-1).

use crate::code;
use crate::finding::Finding;

/// Names that are the same in every language.
const PROPER_NAMES: [&str; 1] = ["Spurwerk"];

/// Attributes and errors whose text is for developers.
const DEVELOPER_TEXT: [&str; 3] = ["#[error(", "#[must_use = ", "reason = "];

/// Finds the string literals of a Rust file that look like words for the user: those with a capital
/// letter or a space. IDs and other technical names have neither, except environment variables.
pub(crate) fn check(file: &str, text: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (line, code) in code::lines(text) {
        if DEVELOPER_TEXT.iter().any(|marker| code.contains(marker)) {
            continue;
        }
        for literal in literals(code) {
            if is_text(literal) {
                findings.push(Finding {
                    file: file.to_owned(),
                    line,
                    message: format!("the text \"{literal}\" belongs in the language catalogues"),
                });
            }
        }
    }
    findings
}

/// The string literals that start and end on the line.
fn literals(code: &str) -> impl Iterator<Item = &str> {
    code.split('"').skip(1).step_by(2)
}

fn is_text(literal: &str) -> bool {
    let has_words = literal.contains(|c: char| c.is_uppercase() || c == ' ');
    has_words
        && literal.contains(char::is_alphabetic)
        && !PROPER_NAMES.contains(&literal)
        && !is_variable_name(literal)
}

/// Whether `literal` has the form of an environment variable such as `XDG_DATA_HOME`.
fn is_variable_name(literal: &str) -> bool {
    literal.contains('_') && literal.chars().all(|c| c.is_ascii_uppercase() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_text_in_view_code() {
        for code in [
            "ui.button(\"Save\");",
            "ui.label(format!(\"{count} tracks\"));",
            "let title = \"open project\";",
            "ui.button(\"SAVE\");",
            "ui.button(\"SAVE_AS now\");",
        ] {
            assert_eq!(check("a.rs", code).len(), 1, "{code}");
        }
    }

    #[test]
    fn accepts_ids_names_and_texts_for_developers() {
        for code in [
            "MessageId::new(\"workspace-plan\")",
            "const TITLE: &str = \"Spurwerk\";",
            "#[error(\"The window could not run\")]",
            "#[must_use = \"It does nothing until it is shown.\"]",
            "#[expect(clippy::x, reason = \"The lint is wrong here.\")]",
            "// Shows \"Save\".",
            "env::var(\"WAYLAND_DISPLAY\")",
            "\", \"",
        ] {
            assert_eq!(check("a.rs", code), [], "{code}");
        }
    }
}

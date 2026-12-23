// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Platform interfaces that layers 0 to 2 must not name (04 §3.1).

use crate::finding::Finding;

/// Paths of the standard library that reach the platform; time is read through `Clock`.
const PLATFORM_PATHS: [&str; 11] = [
    "std::env",
    "std::fs",
    "std::net",
    "std::os",
    "std::process",
    "std::thread",
    "std::time::Instant",
    "std::time::SystemTime",
    "std::io::stdin",
    "std::io::stdout",
    "std::io::stderr",
];

/// Finds every line of a Rust file that names a platform interface.
pub(crate) fn check(file: &str, text: &str) -> Vec<Finding> {
    let code_lines = text
        .lines()
        .zip(1..)
        .filter(|(line, _)| !line.trim_start().starts_with("//"));
    let mut findings = Vec::new();
    for (code, line) in code_lines {
        if let Some(path) = PLATFORM_PATHS.iter().find(|path| names(code, path)) {
            findings.push(Finding {
                file: file.to_owned(),
                line,
                message: format!("`{path}` reaches the platform, which layers 0 to 2 must not"),
            });
        }
    }
    findings
}

/// Whether `code` holds `path` as a whole path and not as the start of a longer name.
fn names(code: &str, path: &str) -> bool {
    code.split(path)
        .skip(1)
        .any(|rest| !rest.starts_with(|next: char| next.is_alphanumeric() || next == '_'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str) -> Vec<usize> {
        check("a.rs", text)
            .iter()
            .map(|finding| finding.line)
            .collect()
    }

    #[test]
    fn finds_each_line_that_reaches_the_platform() {
        let text = "use std::fmt;\nuse std::fs;\nlet now = std::time::Instant::now();\n";
        assert_eq!(lines(text), [2, 3]);
    }

    #[test]
    fn accepts_what_needs_no_platform() {
        let text = "use std::time::Duration;\nuse std::io::Read;\nuse std::fsm;\n";
        assert_eq!(lines(text), Vec::<usize>::new());
    }

    #[test]
    fn ignores_comments() {
        assert_eq!(lines("/// Never calls `std::fs`.\n"), Vec::<usize>::new());
    }
}

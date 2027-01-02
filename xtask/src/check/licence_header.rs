// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The licence header of Rust files (ADR-0004 rule 8).

use crate::finding::Finding;

const LICENCE_TAG: &str = "// SPDX-License-Identifier: ";
const COPYRIGHT_TAG: &str = "// SPDX-FileCopyrightText: ";
const OUR_LICENCE: &str = "GPL-3.0-or-later";
const OUR_COPYRIGHT: &str = "// SPDX-FileCopyrightText: The Spurwerk contributors";

/// Licences that adopted code may bring into the program.
const ADOPTABLE_LICENCES: [&str; 8] = [
    OUR_LICENCE,
    "Apache-2.0",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "MIT",
    "MPL-2.0",
    "Zlib",
];

/// Checks the header of one Rust file and returns the first violation.
pub(crate) fn check(file: &str, text: &str) -> Option<Finding> {
    let finding = |line, message: String| {
        Some(Finding {
            file: file.to_owned(),
            line,
            message,
        })
    };

    let mut lines = text.lines();
    let Some(licence) = lines.next().and_then(|line| line.strip_prefix(LICENCE_TAG)) else {
        return finding(
            1,
            format!("the first line is not `{LICENCE_TAG}{OUR_LICENCE}`"),
        );
    };
    if lines.next() != Some(OUR_COPYRIGHT) {
        return finding(2, format!("the second line is not `{OUR_COPYRIGHT}`"));
    }
    let other_holders = lines
        .clone()
        .take_while(|line| line.starts_with(COPYRIGHT_TAG))
        .count();

    if let Some(other) = licence
        .split(" AND ")
        .find(|id| !ADOPTABLE_LICENCES.contains(id))
    {
        return finding(1, format!("the program cannot carry the licence `{other}`"));
    }
    if licence != OUR_LICENCE && other_holders == 0 {
        return finding(
            1,
            format!("a file without other copyright holders is `{OUR_LICENCE}`"),
        );
    }
    match lines.nth(other_holders) {
        None | Some("") => None,
        Some(_) => finding(
            3 + other_holders,
            "a blank line follows the header".to_owned(),
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = "// SPDX-License-Identifier: GPL-3.0-or-later\n\
                          // SPDX-FileCopyrightText: The Spurwerk contributors\n";

    fn finding_line(text: &str) -> Option<usize> {
        check("src/a.rs", text).map(|finding| finding.line)
    }

    #[test]
    fn accepts_our_header_followed_by_a_blank_line() {
        assert_eq!(finding_line(&format!("{HEADER}\n//! Docs.\n")), None);
    }

    #[test]
    fn accepts_a_file_that_ends_after_the_header() {
        assert_eq!(finding_line(HEADER), None);
    }

    #[test]
    fn accepts_adopted_code_with_its_holders_and_licence() {
        let text = "// SPDX-License-Identifier: GPL-3.0-or-later AND MPL-2.0\n\
                    // SPDX-FileCopyrightText: The Spurwerk contributors\n\
                    // SPDX-FileCopyrightText: 2020 Someone Else\n\nfn a() {}\n";
        assert_eq!(finding_line(text), None);
    }

    #[test]
    fn refuses_a_missing_licence_line() {
        assert_eq!(finding_line("//! Docs.\n"), Some(1));
        assert_eq!(finding_line(""), Some(1));
    }

    #[test]
    fn refuses_a_licence_the_program_cannot_carry() {
        for licence in [
            "GPL-2.0-only",
            "GPL-3.0-only",
            "MIT",
            "GPL-3.0-or-later AND GPL-2.0-only",
        ] {
            let text = HEADER.replace("GPL-3.0-or-later", licence);
            assert_eq!(finding_line(&format!("{text}\n")), Some(1), "{licence}");
        }
    }

    #[test]
    fn refuses_a_missing_copyright_line() {
        let text = "// SPDX-License-Identifier: GPL-3.0-or-later\n\nfn a() {}\n";
        assert_eq!(finding_line(text), Some(2));
    }

    #[test]
    fn refuses_documentation_directly_below_the_header() {
        assert_eq!(finding_line(&format!("{HEADER}//! Docs.\n")), Some(3));
    }
}

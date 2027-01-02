// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! `cargo xtask release-tag`: the tag that starts a release (O-70).

use std::io;
use std::io::Write;

use crate::verdict::Verdict;

/// The version that every crate of the workspace shares.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Checks that `tag` is the one of the workspace's version.
pub(crate) fn check(tag: &str, out: &mut impl Write) -> io::Result<Verdict> {
    if is_tag_of(tag, VERSION) {
        return Ok(Verdict::Passed);
    }
    writeln!(out, "the tag {tag} does not match the version {VERSION}")?;
    Ok(Verdict::Failed)
}

fn is_tag_of(tag: &str, version: &str) -> bool {
    tag.strip_prefix('v') == Some(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_exact_version_matches() {
        assert!(is_tag_of("v1.0.0-alpha.1", "1.0.0-alpha.1"));
        for tag in [
            "1.0.0-alpha.1",
            "v1.0.0",
            "v1.0.0-alpha.10",
            "vv1.0.0-alpha.1",
            "",
        ] {
            assert!(!is_tag_of(tag, "1.0.0-alpha.1"), "{tag}");
        }
    }
}

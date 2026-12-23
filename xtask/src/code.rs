// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines of a Rust file that belong to the program.

const TEST_MODULE: &str = "#[cfg(test)]";

/// The lines of `text` with their numbers, without comments and the test module at its end.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let lines = text.lines().map(str::trim_start);
    let program = lines.take_while(|line| *line != TEST_MODULE);
    (1..)
        .zip(program)
        .filter(|(_, line)| !line.starts_with("//"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_comments_and_tests() {
        let text = "/// Doc.\nfn a() {}\n    // Note.\n#[cfg(test)]\nmod tests {}\n";
        let lines: Vec<_> = lines(text).collect();
        assert_eq!(lines, [(2, "fn a() {}")]);
    }
}

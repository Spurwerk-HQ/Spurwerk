// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines of a text.

/// Where the lines of a text begin, which finds the line of any place in it without reading the
/// text again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineStarts {
    /// The places behind the breaks of lines, in bytes, ascending.
    behind_breaks: Vec<usize>,
}

impl LineStarts {
    /// The lines of `text`, which end with a line feed.
    #[must_use]
    pub fn of(text: &str) -> Self {
        let breaks = text.bytes().enumerate().filter(|(_, byte)| *byte == b'\n');
        Self {
            behind_breaks: breaks.map(|(place, _)| place + 1).collect(),
        }
    }

    /// The number of the line at `offset`, in bytes, starting at 1.
    #[must_use]
    pub fn line_at(&self, offset: usize) -> usize {
        1 + self.behind_breaks.partition_point(|start| *start <= offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_in_the_line_that_its_break_ends() {
        let lines = LineStarts::of("ab\n\nc");
        let found = [0, 2, 3, 4, 5, 99].map(|offset| lines.line_at(offset));
        assert_eq!(found, [1, 1, 2, 3, 3, 3]);
        assert_eq!(LineStarts::of("").line_at(0), 1);
    }
}

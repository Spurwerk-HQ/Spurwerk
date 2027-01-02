// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One piece of track in a parameter file.

use crate::title::Title;
use crate::track_body::TrackBody;
use crate::words::Words;

/// The most lines of an entry that are read; no track needs as many.
const MOST_LINES: usize = 5000;

/// A piece of track as the file describes it.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    /// The number of its first line.
    pub(crate) line: usize,
    pub(crate) scale: String,
    pub(crate) title: Title,
    pub(crate) track: TrackBody,
    /// Whether every line could be read.
    pub(crate) is_readable: bool,
    lines: usize,
}

impl Entry {
    /// The entry that begins with `head`, the line after its keyword.
    pub(crate) fn new(mut head: Words<'_>, line: usize) -> Self {
        let scale = head.word().unwrap_or_default().to_owned();
        let title = head.quoted();
        Self {
            line,
            scale,
            is_readable: title.is_some(),
            title: Title::new(&title.unwrap_or_default()),
            track: TrackBody::default(),
            lines: 0,
        }
    }

    /// Adds what a line of the entry says.
    pub(crate) fn add(&mut self, line: &str) {
        self.lines += 1;
        if self.lines > MOST_LINES {
            self.is_readable = false;
        }
        if self.is_readable {
            self.is_readable = self.track.add(line).is_some();
        }
    }
}
#[cfg(test)]
mod tests {
    use glam::DVec2;

    use crate::track_body::Part;
    use crate::track_body::Path;

    use super::*;

    fn entry(head: &str, lines: &[&str]) -> Entry {
        let mut entry = Entry::new(Words::new(head), 1);
        for line in lines {
            entry.add(line);
        }
        entry
    }

    #[test]
    fn a_title_names_the_maker_the_article_and_its_number() {
        for (title, expected) in [
            ("Example\tStraight\tS1", ["Example", "Straight", "S1"]),
            ("Example\tStraight", ["Example", "Straight", ""]),
            ("Straight", ["", "Straight", ""]),
            (
                " Example \t9\"\" straight\tS1\t2",
                ["Example", "9\" straight", "S1"],
            ),
        ] {
            let entry = entry(&format!("N \"{title}\" 512"), &[]);
            assert_eq!(
                [
                    &*entry.title.brand,
                    &*entry.title.description,
                    &*entry.title.number
                ],
                expected
            );
            assert!(entry.is_readable);
        }
        assert!(!entry("N", &[]).is_readable);
    }

    #[test]
    fn an_arc_turns_clockwise_from_its_bearing() {
        // A quarter from north to east, once as it is and once with the signs turned.
        for line in ["C 16777215 0 1 0 0 0 90", "C3 0 0 -1 0 0 0 90 -90"] {
            let entry = entry("N \"Curve\"", &[line]);
            let [Part::Track(curve)] = entry.track.parts.as_slice() else {
                panic!("{entry:?}");
            };
            let ends = [curve.start().position, curve.end().position];
            let expected = [DVec2::new(0.0, 25.4), DVec2::new(25.4, 0.0)];
            for (end, expected) in ends.into_iter().zip(expected) {
                assert!(end.distance(expected) < 1e-9, "{line}: {end}");
            }
        }
    }

    #[test]
    fn endpoints_look_away_by_their_bearing() {
        let entry = entry("N \"Straight\"", &["E 1.0 0.0 90.0"]);
        let end = entry.track.endpoints[0];
        assert!((end.position.x - 25.4).abs() < 1e-9);
        assert!(end.direction.radians().abs() < 1e-9);
    }

    #[test]
    fn zeros_part_the_ways_of_a_position() {
        let entry = entry("N \"Crossover\"", &["P \"Normal\" 1 -2 0 3 0 0 0"]);
        let ways = vec![vec![1, -2], vec![3]];
        let name = "Normal".to_owned();
        assert_eq!(entry.track.paths, [Path { name, ways }]);
    }

    #[test]
    fn track_without_a_length_counts_as_a_part() {
        let entry = entry("N \"Buffer stop\"", &["S 0 0 1 1 1 1", "S 0 0 0 0 1 0"]);
        assert!(entry.is_readable);
        assert!(
            matches!(entry.track.parts.as_slice(), [Part::Point, Part::Track(_)]),
            "{entry:?}"
        );
    }

    #[test]
    fn the_numbers_of_a_path_end_where_something_else_begins() {
        let entry = entry("N \"Curve\"", &["P \"Normal\" 1 2` 3"]);
        assert_eq!(entry.track.paths[0].ways, [[1, 2]]);
    }

    #[test]
    fn drawings_count_as_parts_and_unknown_lines_are_told() {
        let drawing = [
            "F3 0 0 1",
            "0.5 0.5 0",
            "-1 2 0",
            "L3 0 0 0 0 0 1 1 0",
            "X pier 0 \"\"",
        ];
        let drawn = entry("N \"x\"", &drawing);
        assert!(drawn.is_readable);
        assert_eq!(drawn.track.parts, [Part::Drawing; 2]);
        for line in [
            "K 0 0 1",
            "J 0 0 1",
            "S 0 0 1 1",
            "S6 0 0 1 1 2 2",
            "E 1 1 x",
            "P 1 2",
        ] {
            assert!(!entry("N \"x\"", &[line]).is_readable, "{line}");
        }
    }
}

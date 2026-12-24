// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! One piece of track in a parameter file.

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use crate::words::Words;

/// The most lines of an entry that are read; no track needs as many.
const MOST_LINES: usize = 5000;
/// The kinds of lines that draw something beside the track.
const DRAWING: &str = "ABFGLMQYZ";
/// The kinds of lines that only tell something.
const REMARKS: &str = "DTUX";

/// A position of the moving parts with the ways that are open in it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Path {
    pub(crate) name: String,
    /// The numbers of the parts along each way, from 1; a negative one is passed backwards.
    pub(crate) ways: Vec<Vec<isize>>,
}

/// A piece of track as the file describes it, in millimetres about its origin.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    /// The number of its first line.
    pub(crate) line: usize,
    pub(crate) scale: String,
    pub(crate) brand: String,
    pub(crate) description: String,
    pub(crate) number: String,
    /// The endpoints, looking away from the track.
    pub(crate) endpoints: Vec<Pose>,
    /// Everything that is drawn, as the paths count it; only track has a curve.
    pub(crate) parts: Vec<Option<Curve>>,
    pub(crate) paths: Vec<Path>,
    /// Whether every line could be read.
    pub(crate) is_readable: bool,
    lines: usize,
}

impl Entry {
    /// The entry that begins with `head`, the line after its keyword.
    pub(crate) fn new(mut head: Words<'_>, line: usize) -> Self {
        let scale = head.word().unwrap_or_default().to_owned();
        let title = head.quoted();
        let is_readable = title.is_some();
        let title = title.unwrap_or_default();
        let mut fields = title.split('\t').map(|field| field.trim().to_owned());
        let mut next = || fields.next().unwrap_or_default();
        let (first, second, number) = (next(), next(), next());
        // A title of one field is a description without its maker.
        let (brand, description) = if second.is_empty() && number.is_empty() {
            (String::new(), first)
        } else {
            (first, second)
        };
        Self {
            line,
            scale,
            brand,
            description,
            number,
            endpoints: Vec::new(),
            parts: Vec::new(),
            paths: Vec::new(),
            is_readable,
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
            self.is_readable = self.read(line).is_some();
        }
    }

    fn read(&mut self, line: &str) -> Option<()> {
        let mut words = Words::new(line);
        let kind = words.word()?;
        let letter = kind.chars().next()?;
        // From version 3 on a height follows every point.
        let has_heights = kind
            .get(letter.len_utf8()..)
            .and_then(|version| version.parse::<u32>().ok())
            .is_some_and(|version| version >= 3);
        match letter {
            'E' => self.endpoints.push(endpoint(&mut words)?),
            'S' => self.parts.push(Some(straight(&mut words, has_heights)?)),
            'C' => self.parts.push(Some(arc(&mut words, has_heights)?)),
            'P' => self.paths.push(path(&mut words)?),
            // The points of the polygon in the lines before.
            letter if letter.is_ascii_digit() || "-.".contains(letter) => {}
            letter if DRAWING.contains(letter) => self.parts.push(None),
            letter if REMARKS.contains(letter) => {}
            _ => return None,
        }
        Some(())
    }
}

fn endpoint(words: &mut Words<'_>) -> Option<Pose> {
    let [x, y, bearing] = words.numbers()?;
    Some(Pose::new(point(x, y), direction(bearing)))
}

fn straight(words: &mut Words<'_>, has_heights: bool) -> Option<Curve> {
    let _colour = words.word()?;
    let _width = words.word()?;
    let start = point_of(words, has_heights)?;
    let end = point_of(words, has_heights)?;
    Curve::between(start, end).ok()
}

/// The arc about a centre, which begins at a bearing seen from there and turns clockwise. The sign
/// of the radius only tells XTrackCAD which end comes first.
fn arc(words: &mut Words<'_>, has_heights: bool) -> Option<Curve> {
    let _colour = words.word()?;
    let _width = words.word()?;
    let radius = words.number()?;
    let centre = point_of(words, has_heights)?;
    let [bearing, turn] = words.numbers()?;
    let bearing = if turn < 0.0 { bearing + turn } else { bearing };
    let radius = Length::from_inches(radius.abs());
    let outwards = Pose::new(centre, direction(bearing)).tangent();
    let start = Pose::new(
        centre + outwards * radius.millimetres(),
        direction(bearing + 90.0),
    );
    Curve::arc(start, radius, Side::Right, Angle::from_degrees(turn.abs())).ok()
}

/// A name and the numbers of the curves, with zeros between the ways.
fn path(words: &mut Words<'_>) -> Option<Path> {
    let name = words.quoted()?.into_owned();
    let mut ways = vec![Vec::new()];
    while let Some(word) = words.word() {
        match (word.parse().ok()?, ways.last_mut()) {
            (0, _) => ways.push(Vec::new()),
            (number, Some(way)) => way.push(number),
            (_, None) => return None,
        }
    }
    ways.retain(|way| !way.is_empty());
    Some(Path { name, ways })
}

fn point_of(words: &mut Words<'_>, has_heights: bool) -> Option<DVec2> {
    let [x, y] = words.numbers()?;
    if has_heights {
        words.number()?;
    }
    Some(point(x, y))
}

/// The point at these inches.
fn point(x: f64, y: f64) -> DVec2 {
    let millimetres = |inches| Length::from_inches(inches).millimetres();
    DVec2::from_array([millimetres(x), millimetres(y)])
}

/// The direction of a bearing, which is counted in degrees clockwise from north.
fn direction(bearing: f64) -> Angle {
    Angle::from_degrees(90.0 - bearing)
}

#[cfg(test)]
mod tests {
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
                [&*entry.brand, &*entry.description, &*entry.number],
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
            let [Some(curve)] = entry.parts.as_slice() else {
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
        let end = entry.endpoints[0];
        assert!((end.position.x - 25.4).abs() < 1e-9);
        assert!(end.direction.radians().abs() < 1e-9);
    }

    #[test]
    fn zeros_part_the_ways_of_a_position() {
        let entry = entry("N \"Crossover\"", &["P \"Normal\" 1 -2 0 3 0 0 0"]);
        let ways = vec![vec![1, -2], vec![3]];
        let name = "Normal".to_owned();
        assert_eq!(entry.paths, [Path { name, ways }]);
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
        assert_eq!(drawn.parts, [None, None]);
        for line in ["J 0 0 1", "S 0 0 1 1", "E 1 1 x", "P 1 2", "S 0 0 1 1 1 1"] {
            assert!(!entry("N \"x\"", &[line]).is_readable, "{line}");
        }
    }
}

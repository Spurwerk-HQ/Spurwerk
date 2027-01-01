// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The lines that describe the track of an article, in parameter files and in layouts.

use std::mem;

use glam::DVec2;
use spwk_geometry::api::Bezier;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::plain_line;

use crate::easement::Easement;
use crate::segment_kind::SegmentKind;
use crate::words::Words;

/// The kinds of lines that draw something beside the track.
const DRAWING: &str = "ABFGHLMQYZ";
/// The kinds of lines that only tell something.
const REMARKS: &str = "DTUX";
/// The lines around arcs that only approximate the curve before them.
pub(crate) const APPROXIMATION: [&str; 2] = ["SUBSEGS", "SUBSEND"];
/// The most curves that the paths of a piece name, since a path may repeat them.
const MOST_STEPS: usize = 10_000;

/// A position of the moving parts with the ways that are open in it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Path {
    pub(crate) name: String,
    /// The numbers of the parts along each way, from 1; a negative one is passed backwards.
    pub(crate) ways: Vec<Vec<isize>>,
}

/// A line that the paths count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Part {
    Track(Curve),
    /// Track without a length.
    Point,
    /// Something that is no track.
    Drawing,
}

impl Part {
    fn track(curve: Option<Curve>) -> Self {
        curve.map_or(Self::Point, Self::Track)
    }

    /// Its curve, if it has one.
    pub(crate) const fn curve(&self) -> Option<&Curve> {
        match self {
            Self::Track(curve) => Some(curve),
            Self::Point | Self::Drawing => None,
        }
    }
}

/// Track in millimetres about its origin.
#[derive(Clone, Debug, Default)]
pub(crate) struct TrackBody {
    /// The endpoints, looking away from the track.
    pub(crate) endpoints: Vec<Pose>,
    /// Everything that is drawn, as the paths count it.
    pub(crate) parts: Vec<Part>,
    pub(crate) paths: Vec<Path>,
    /// The number of curves that the paths name.
    pub(crate) steps: usize,
    is_approximation: bool,
}

impl TrackBody {
    /// Adds what a line says; `None` if it cannot be read.
    pub(crate) fn add(&mut self, line: &str) -> Option<()> {
        let line = line.trim_start();
        if APPROXIMATION.contains(&line.trim_end()) {
            self.is_approximation = !self.is_approximation;
            return Some(());
        }
        if self.is_approximation {
            return Some(());
        }
        if is_corner(line) {
            return Some(());
        }
        let words = &mut Words::new(line);
        let kind = SegmentKind::read(words)?;
        let has_heights = kind.has_heights();
        match kind.letter {
            'E' => self.add_end(words)?,
            'S' => {
                skip_stroke(words)?;
                let start = point_of(words, has_heights)?;
                let end = point_of(words, has_heights)?;
                self.parts
                    .push(Part::track(Curve::between(start, end).ok()));
            }
            'C' => {
                skip_stroke(words)?;
                let arc = Arc::read(words, has_heights)?;
                self.parts.push(Part::track(arc.curve()));
            }
            'J' => {
                skip_stroke(words)?;
                let easement = Easement::read(words, has_heights)?;
                self.parts.push(Part::track(easement.curve()));
            }
            'W' => {
                skip_stroke(words)?;
                self.parts.push(Part::Track(bezier(words)?));
            }
            'P' => self.add_path(words)?,
            letter if DRAWING.contains(letter) => self.parts.push(Part::Drawing),
            letter if REMARKS.contains(letter) => {}
            _ => return None,
        }
        Some(())
    }

    /// Adds the end that the words place; `None` if they do not or the piece has too many.
    pub(crate) fn add_end(&mut self, words: &mut Words<'_>) -> Option<()> {
        let end = endpoint(words)?;
        let has_room = self.endpoints.len() < ImportedPiece::MOST_ENDS;
        has_room.then(|| self.endpoints.push(end))
    }

    /// Adds a name and the numbers of the curves, with zeros between the ways; `None` if the piece
    /// has too many. The numbers end where something else begins.
    fn add_path(&mut self, words: &mut Words<'_>) -> Option<()> {
        let name = plain_line(&words.quoted()?).into_owned();
        let mut ways = Vec::new();
        let mut way = Vec::new();
        while let Some(number) = words.flags() {
            if number != 0 {
                self.steps += 1;
                if self.steps > MOST_STEPS {
                    return None;
                }
                way.push(isize::try_from(number).ok()?);
            } else if !way.is_empty() {
                ways.push(mem::take(&mut way));
            }
        }
        ways.extend((!way.is_empty()).then_some(way));
        self.paths.push(Path { name, ways });
        Some(())
    }
}

/// Whether the line is a corner of the polygon in a line before.
pub(crate) fn is_corner(line: &str) -> bool {
    let line = line.trim_start();
    line.starts_with(|letter: char| letter.is_ascii_digit() || "-.".contains(letter))
}

/// The curve with the next four points, which never have heights.
pub(crate) fn bezier(words: &mut Words<'_>) -> Option<Curve> {
    let mut points = [DVec2::ZERO; 4];
    for place in &mut points {
        *place = point_of(words, false)?;
    }
    Curve::bezier(Bezier(points)).ok()
}

fn skip_stroke(words: &mut Words<'_>) -> Option<()> {
    let _colour = words.word()?;
    let _width = words.word()?;
    Some(())
}

/// An endpoint, looking away from the track.
fn endpoint(words: &mut Words<'_>) -> Option<Pose> {
    let [x, y, bearing] = words.numbers()?;
    Some(Pose::new(point(x, y), direction(bearing)))
}

/// An arc about a centre, which begins at a bearing seen from there and turns clockwise.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Arc {
    pub(crate) radius: Length,
    pub(crate) centre: DVec2,
    bearing: f64,
    pub(crate) turn: Angle,
}

impl Arc {
    /// Reads `radius x y [height] bearing turn`. The sign of the radius only tells XTrackCAD which
    /// end comes first.
    pub(crate) fn read(words: &mut Words<'_>, has_heights: bool) -> Option<Self> {
        let radius = words.number()?;
        let centre = point_of(words, has_heights)?;
        let [bearing, turn] = words.numbers()?;
        Some(Self {
            radius: Length::from_inches(radius.abs()),
            centre,
            bearing: if turn < 0.0 { bearing + turn } else { bearing },
            turn: Angle::from_degrees(turn.abs()),
        })
    }

    /// The curve, unless it is only a point.
    pub(crate) fn curve(&self) -> Option<Curve> {
        let outwards = Pose::new(self.centre, direction(self.bearing)).tangent();
        let start = Pose::new(
            self.centre + outwards * self.radius.millimetres(),
            direction(self.bearing + 90.0),
        );
        Curve::arc(start, self.radius, Side::Right, self.turn).ok()
    }
}

/// The next point.
pub(crate) fn point_of(words: &mut Words<'_>, has_heights: bool) -> Option<DVec2> {
    let [x, y] = words.numbers()?;
    if has_heights {
        words.number()?;
    }
    Some(point(x, y))
}

/// The point at these inches.
pub(crate) fn point(x: f64, y: f64) -> DVec2 {
    let millimetres = |inches| Length::from_inches(inches).millimetres();
    DVec2::from_array([millimetres(x), millimetres(y)])
}

/// The direction of a bearing, which is counted in degrees clockwise from north.
pub(crate) fn direction(bearing: f64) -> Angle {
    Angle::from_degrees(90.0 - bearing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_of_four_points_hides_its_approximation() {
        let mut body = TrackBody::default();
        for line in [
            "W3 0 0.0 0 0 1 0 2 1 3 1",
            "SUBSEGS",
            "C 0 0.0 -72.0 1.0 2.0 229.0 13.0",
            "SUBSEND",
            "S 0 0 3 1 4 1",
        ] {
            assert_eq!(body.add(line), Some(()), "{line}");
        }
        let [Part::Track(curve), Part::Track(_)] = body.parts.as_slice() else {
            panic!("{body:?}");
        };
        let end = curve.end();
        assert!(end.position.distance(DVec2::new(76.2, 25.4)) < 1e-9);
        assert!(end.direction.radians().abs() < 1e-9);
    }
}

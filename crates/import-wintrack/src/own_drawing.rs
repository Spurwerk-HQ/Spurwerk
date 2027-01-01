// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How a plan draws the articles that exist only in it.

use std::iter;

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_track::api::Dimension;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::Label;

/// Ends every drawing.
const END: &str = "#";
/// Ends a drawing behind a flag that is not understood.
const END_BEHIND_FLAG: &str = "A#";

/// What such an article is, seen from its place, which looks along the x axis.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum OwnDrawing {
    /// Bent flex track.
    FlexTrack {
        /// The other end, looking away from the track.
        far_end: Pose,
    },
    /// A straight line, such as the edge of a baseboard.
    Line {
        ends: [DVec2; 2],
        /// The text in its middle, often its length; or an empty text.
        text: String,
    },
    /// A line of straight parts through these points.
    Freehand(Vec<DVec2>),
    /// A text that begins at the place.
    Text(String),
}

impl OwnDrawing {
    /// Reads a drawing; `None` if it is not one of the known kinds in every detail.
    pub(crate) fn read(drawing: &str) -> Option<Self> {
        let drawing = drawing.trim_end_matches('\n');
        if drawing.starts_with('B') {
            flex_track(drawing)
        } else if let Some(rest) = drawing.strip_prefix("AS") {
            text(rest)
        } else if drawing.starts_with("IT") {
            freehand(drawing)
        } else {
            line(drawing.strip_prefix('T')?)
        }
    }

    /// The points and bytes of text of [`Self::shapes`].
    pub(crate) const fn size(&self) -> usize {
        match self {
            Self::FlexTrack { .. } => 0,
            Self::Line { ends, text } => ends.len() + text.len(),
            Self::Freehand(points) => points.len(),
            Self::Text(text) => text.len(),
        }
    }

    /// What is drawn for it on the plan; nothing for track.
    pub(crate) fn shapes(&self) -> Vec<DrawingShape> {
        let written = |start: Pose, text: &str| {
            DrawingShape::Text(Label {
                start,
                text_size: Dimension::USUAL_TEXT_SIZE,
                text: text.to_owned(),
            })
        };
        match self {
            Self::FlexTrack { .. } => Vec::new(),
            Self::Line { ends, text } => {
                let [from, to] = *ends;
                let along = Angle::from_radians((to - from).to_angle());
                let text = (!text.trim().is_empty())
                    .then(|| written(Pose::new(from.midpoint(to), along), text));
                iter::once(DrawingShape::Line(*ends)).chain(text).collect()
            }
            Self::Freehand(points) => freehand_shape(points).into_iter().collect(),
            Self::Text(text) => vec![written(Pose::default(), text)],
        }
    }
}

fn freehand_shape(points: &[DVec2]) -> Option<DrawingShape> {
    if let [from, to] = points {
        return Some(DrawingShape::Line([*from, *to]));
    }
    let parts = points.windows(2).filter_map(|part| match part {
        [from, to] if from != to => Some(Curve::between(*from, *to)),
        _ => None,
    });
    let parts: Result<Vec<_>, _> = parts.collect();
    DrawingPath::new(parts.ok()?).map(DrawingShape::Path)
}

fn flex_track(drawing: &str) -> Option<OwnDrawing> {
    let parts: Vec<&str> = drawing.split(',').collect();
    let [
        "B30",
        "Dp+",
        "b",
        "F2",
        turn,
        direction,
        chord,
        _,
        _,
        "AZDp-",
        "b",
        "E#",
    ] = *parts
    else {
        return None;
    };
    let far = DVec2::from_angle(number(direction)?) * number(chord)?;
    let turn = Angle::from_radians(number(turn)?).normalised();
    Some(OwnDrawing::FlexTrack {
        far_end: Pose::new(far, turn),
    })
}

fn line(drawing: &str) -> Option<OwnDrawing> {
    let (measures, text) = drawing.split_once(",NS")?;
    let parts: Vec<&str> = measures.split(',').collect();
    let [degrees, "0", "Dp", half_length, "APNTp+", "9", "Tp-", "0"] = *parts else {
        return None;
    };
    let (text, _) = text.rsplit_once(",ZL")?;
    let half = DVec2::from_angle(number(degrees)?.to_radians()) * number(half_length)?;
    Some(OwnDrawing::Line {
        ends: [-half, half],
        text: text.to_owned(),
    })
}

/// Reads a drawing like `IT0,0,PL10,AIT90,20,#`: turns in degrees and lengths in turn.
fn freehand(drawing: &str) -> Option<OwnDrawing> {
    let mut parts = drawing.split(',');
    let mut way = Pose::default();
    let mut points = vec![way.position];
    let mut go = |degrees: &str, length: &str| {
        way.direction = (way.direction + Angle::from_degrees(number(degrees)?)).normalised();
        way.position += way.tangent() * number(length)?;
        points.push(way.position);
        Some(())
    };
    let degrees = parts.next()?.strip_prefix("IT")?;
    parts.next().filter(|zero| *zero == "0")?;
    go(degrees, parts.next()?.strip_prefix("PL")?)?;
    loop {
        let part = parts.next()?;
        if part == END || part == END_BEHIND_FLAG {
            return parts
                .next()
                .is_none()
                .then_some(OwnDrawing::Freehand(points));
        }
        // A code such as `I-7`, which is not understood, can stand before the end.
        let code = part.strip_prefix('I').map(str::parse::<i32>);
        if matches!(code, Some(Ok(_))) {
            continue;
        }
        let turn = part.strip_prefix('A').unwrap_or(part).strip_prefix("IT")?;
        go(turn, parts.next()?)?;
    }
}

fn text(drawing: &str) -> Option<OwnDrawing> {
    let content = drawing.strip_suffix(",#")?;
    let text = match content.rsplit_once(',') {
        Some((text, font)) if is_font(font) => text,
        _ => content,
    };
    Some(OwnDrawing::Text(text.to_owned()))
}

/// Whether a text describes a font, which begins with its height and its weight.
fn is_font(text: &str) -> bool {
    let mut parts = text.split(' ').map(str::parse::<i32>);
    matches!((parts.next(), parts.next()), (Some(Ok(_)), Some(Ok(_))))
}

/// A number whose size a file of the format can hold.
fn number(text: &str) -> Option<f64> {
    let number: f32 = text.parse().ok()?;
    number.is_finite().then_some(number)?;
    text.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_near(one: DVec2, x: f64, y: f64) -> bool {
        one.distance(DVec2::new(x, y)) < 1e-3
    }

    #[test]
    fn flex_track_ends_where_its_chord_does() {
        let read = OwnDrawing::read("B30,Dp+,b,F2,0.5,0.25,100.0,3.00,3.00,AZDp-,b,E#\n");
        let Some(OwnDrawing::FlexTrack { far_end }) = read else {
            panic!("{read:?}");
        };
        assert!(is_near(far_end.position, 96.891, 24.740), "{far_end:?}");
        assert!((far_end.direction.radians() - 0.5).abs() < 1e-9);
    }

    #[test]
    fn a_line_lies_about_its_middle_and_has_a_text() {
        let read = OwnDrawing::read("T-90.0000,0,Dp,600.00,APNTp+,9,Tp-,0,NS1,2 m,ZL600.00,#\n");
        let shapes = read.unwrap().shapes();
        let [DrawingShape::Line([from, to]), DrawingShape::Text(label)] = shapes.as_slice() else {
            panic!("{shapes:?}");
        };
        assert!(is_near(*from, 0.0, 600.0) && is_near(*to, 0.0, -600.0));
        assert_eq!(label.text, "1,2 m");
        assert!(is_near(label.start.position, 0.0, 0.0));
        assert!((label.start.direction.degrees() + 90.0).abs() < 1e-9);
    }

    #[test]
    fn a_freehand_line_turns_before_each_part() {
        let read = OwnDrawing::read("IT0,0,PL10,AIT90,20.5,IT-90,5,I-7,#\n");
        let Some(OwnDrawing::Freehand(points)) = &read else {
            panic!("{read:?}");
        };
        assert_eq!(points.len(), 4);
        assert!(is_near(points[3], 15.0, 20.5), "{points:?}");
        let shapes = read.unwrap().shapes();
        assert!(matches!(shapes.as_slice(), [DrawingShape::Path(_)]));
        let single = OwnDrawing::read("IT0,0,PL1350.5,A#\n").unwrap();
        assert!(matches!(
            single.shapes().as_slice(),
            [DrawingShape::Line(_)]
        ));
    }

    #[test]
    fn a_text_keeps_its_commas_and_loses_its_font() {
        for (drawing, text) in [
            (
                "ASYard, lower level,-13 400 0 #0Arial,#\n",
                "Yard, lower level",
            ),
            ("ASYard, 1 1/2 turns,#\n", "Yard, 1 1/2 turns"),
        ] {
            let read = OwnDrawing::read(drawing);
            assert_eq!(read, Some(OwnDrawing::Text(text.to_owned())));
        }
    }

    #[test]
    fn another_drawing_is_not_guessed() {
        for drawing in [
            "",
            "Q1,#",
            "ITinf,0,PL1,#",
            "IT0,0,PL1e300,#",
            "IT0,0,PL1",
            "T0,0,Dp,NaN,NS,ZL1,#",
        ] {
            assert_eq!(OwnDrawing::read(drawing), None, "{drawing}");
        }
    }
}

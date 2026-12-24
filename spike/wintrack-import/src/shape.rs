// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::num::ParseFloatError;

use thiserror::Error;

use crate::pose::Pose;

/// Terminates every drawing.
const END: &str = "#";
/// Terminates a drawing in place of its next instruction.
const END_AFTER_FLAG: &str = "A#";

/// What the drawing instructions of a plan's own article describe, relative to its position.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum Shape {
    /// Curved flex track.
    FlexTrack {
        /// The far end, seen from the first endpoint and pointing out of the piece.
        far_end: Pose,
    },
    /// A straight line, such as a baseboard edge, whose centre lies at the position.
    CentredLine {
        /// Direction in radians.
        direction: f64,
        /// Half of the length in millimetres.
        half_length: f64,
        /// Text at the line, often its length; may be empty.
        label: String,
    },
    /// A freehand line.
    Polyline {
        /// The straight parts in order.
        steps: Vec<PolylineStep>,
    },
    /// A text.
    Label {
        /// The text.
        text: String,
        /// The undecoded font description, if the drawing has one.
        font: Option<String>,
    },
}

/// One straight part of a [`Shape::Polyline`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PolylineStep {
    /// Change of direction before the part in radians, counter-clockwise.
    pub turn: f64,
    /// Length in millimetres.
    pub length: f64,
}

/// The drawing uses instructions this importer does not know.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
#[error("unsupported drawing instructions")]
pub struct UnsupportedDrawing;

impl From<ParseFloatError> for UnsupportedDrawing {
    fn from(_: ParseFloatError) -> Self {
        Self
    }
}

impl Shape {
    /// Interprets drawing instructions.
    ///
    /// # Errors
    ///
    /// Fails when the instructions do not follow one of the known patterns exactly.
    pub fn from_drawing(drawing: &str) -> Result<Self, UnsupportedDrawing> {
        let drawing = drawing.trim_end_matches('\n');
        if drawing.starts_with('B') {
            parse_flex_track(drawing)
        } else if let Some(rest) = drawing.strip_prefix("AS") {
            parse_label(rest)
        } else if drawing.starts_with("IT") {
            parse_polyline(drawing)
        } else if let Some(rest) = drawing.strip_prefix('T') {
            parse_centred_line(rest)
        } else {
            Err(UnsupportedDrawing)
        }
    }
}

fn parse_flex_track(drawing: &str) -> Result<Shape, UnsupportedDrawing> {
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
        return Err(UnsupportedDrawing);
    };
    let (direction, chord) = (number(direction)?, number(chord)?);
    let (sin, cos) = direction.sin_cos();
    Ok(Shape::FlexTrack {
        far_end: Pose {
            x: chord * cos,
            y: chord * sin,
            heading: number(turn)?,
        },
    })
}

fn parse_centred_line(drawing: &str) -> Result<Shape, UnsupportedDrawing> {
    let (geometry, label) = drawing.split_once(",NS").ok_or(UnsupportedDrawing)?;
    let parts: Vec<&str> = geometry.split(',').collect();
    let [direction, "0", "Dp", half_length, "APNTp+", "9", "Tp-", "0"] = *parts else {
        return Err(UnsupportedDrawing);
    };
    let (label, _) = label.rsplit_once(",ZL").ok_or(UnsupportedDrawing)?;
    Ok(Shape::CentredLine {
        direction: number(direction)?.to_radians(),
        half_length: number(half_length)?,
        label: label.to_owned(),
    })
}

fn parse_polyline(drawing: &str) -> Result<Shape, UnsupportedDrawing> {
    let mut parts = drawing.split(',');
    let first_turn = parts.next().and_then(|part| part.strip_prefix("IT"));
    let first_turn = number(first_turn.ok_or(UnsupportedDrawing)?)?;
    if parts.next() != Some("0") {
        return Err(UnsupportedDrawing);
    }
    let first_length = parts.next().and_then(|part| part.strip_prefix("PL"));
    let first_length = number(first_length.ok_or(UnsupportedDrawing)?)?;

    let mut steps = vec![PolylineStep {
        turn: first_turn.to_radians(),
        length: first_length,
    }];
    while let Some(part) = parts.next() {
        if part == END || part == END_AFTER_FLAG {
            return if parts.next().is_none() {
                Ok(Shape::Polyline { steps })
            } else {
                Err(UnsupportedDrawing)
            };
        }
        // An undecoded code such as `I-7` may stand before the end.
        if part
            .strip_prefix('I')
            .is_some_and(|code| code.parse::<i32>().is_ok())
        {
            continue;
        }
        let part = part.strip_prefix('A').unwrap_or(part);
        let turn = number(part.strip_prefix("IT").ok_or(UnsupportedDrawing)?)?.to_radians();
        let length = number(parts.next().ok_or(UnsupportedDrawing)?)?;
        steps.push(PolylineStep { turn, length });
    }
    Err(UnsupportedDrawing)
}

fn parse_label(drawing: &str) -> Result<Shape, UnsupportedDrawing> {
    let content = drawing.strip_suffix(",#").ok_or(UnsupportedDrawing)?;
    let (text, font) = match content.rsplit_once(',') {
        Some((text, font)) if is_font(font) => (text, Some(font.to_owned())),
        _ => (content, None),
    };
    Ok(Shape::Label {
        text: text.to_owned(),
        font,
    })
}

/// Whether a text looks like a font description, which starts with height and weight.
fn is_font(text: &str) -> bool {
    let mut parts = text.split(' ').map(str::parse::<i32>);
    matches!((parts.next(), parts.next()), (Some(Ok(_)), Some(Ok(_))))
}

fn number(text: &str) -> Result<f64, UnsupportedDrawing> {
    let number: f64 = text.parse()?;
    if number.is_finite() {
        Ok(number)
    } else {
        Err(UnsupportedDrawing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_flex_track() {
        let shape =
            Shape::from_drawing("B30,Dp+,b,F2,0.5,0.25,100.0,3.00,3.00,AZDp-,b,E#\n").unwrap();
        let Shape::FlexTrack { far_end } = shape else {
            panic!("not flex track: {shape:?}")
        };
        assert!((far_end.x - 96.891).abs() < 0.001, "{far_end:?}");
        assert!((far_end.y - 24.740).abs() < 0.001, "{far_end:?}");
    }

    #[test]
    fn reads_a_baseboard_edge_with_its_label() {
        let shape =
            Shape::from_drawing("T-90.0000,0,Dp,600.00,APNTp+,9,Tp-,0,NS1,2 m,ZL600.00,#\n");
        assert_eq!(
            shape,
            Ok(Shape::CentredLine {
                direction: (-90.0_f64).to_radians(),
                half_length: 600.0,
                label: "1,2 m".to_owned(),
            })
        );
    }

    #[test]
    fn reads_a_freehand_line_with_a_trailing_code() {
        let shape = Shape::from_drawing("IT0,0,PL10,AIT90,20.5,IT-90,5,I-7,#\n");
        let quarter = 90.0_f64.to_radians();
        let steps = vec![
            PolylineStep {
                turn: 0.0,
                length: 10.0,
            },
            PolylineStep {
                turn: quarter,
                length: 20.5,
            },
            PolylineStep {
                turn: -quarter,
                length: 5.0,
            },
        ];
        assert_eq!(shape, Ok(Shape::Polyline { steps }));
    }

    #[test]
    fn keeps_commas_in_a_label() {
        let shape = Shape::from_drawing("ASYard, lower level,-13 400 0 #0Arial,#\n");
        let text = "Yard, lower level".to_owned();
        let font = Some("-13 400 0 #0Arial".to_owned());
        assert_eq!(shape, Ok(Shape::Label { text, font }));
    }

    #[test]
    fn reads_a_label_without_font() {
        let shape = Shape::from_drawing("ASYard, 1 1/2 turns,#\n");
        let text = "Yard, 1 1/2 turns".to_owned();
        assert_eq!(shape, Ok(Shape::Label { text, font: None }));
    }

    #[test]
    fn reads_a_freehand_line_that_ends_after_a_flag() {
        let steps = vec![PolylineStep {
            turn: 0.0,
            length: 1350.5,
        }];
        let shape = Shape::from_drawing("IT0,0,PL1350.5,A#\n");
        assert_eq!(shape, Ok(Shape::Polyline { steps }));
    }

    #[test]
    fn rejects_unknown_and_non_finite_instructions() {
        for drawing in [
            "",
            "Q1,#",
            "ITinf,0,PL1,#",
            "IT0,0,PL1",
            "T0,0,Dp,NaN,NS,ZL1,#",
        ] {
            assert_eq!(
                Shape::from_drawing(drawing),
                Err(UnsupportedDrawing),
                "{drawing}"
            );
        }
    }
}

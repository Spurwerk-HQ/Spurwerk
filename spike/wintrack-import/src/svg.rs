// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::f64::consts::FRAC_PI_2;
use std::fmt;

use crate::layout::{Content, Endpoint, Item, Layout};
use crate::pose::Pose;
use crate::shape::Shape;

/// Blank border in millimetres.
const MARGIN: f64 = 50.0;
/// Radius of a dot in millimetres.
const OBJECT_RADIUS: f64 = 8.0;
/// Height of labels in millimetres.
const LABEL_SIZE: f64 = 40.0;
/// Distance of a curve's control points from its ends, as a part of the chord.
const CONTROL_DISTANCE: f64 = 0.35;
/// Most endpoints of a turnout, crossing or slip; a piece with more moves a bridge between them.
const MAX_FIXED_ENDPOINTS: usize = 4;
/// Smallest sine of the angle between two axes that still gives a usable intersection.
const MIN_CROSSING_SINE: f64 = 0.01;

const STYLE: &str = "<style>path{fill:none;stroke-width:6}.track{stroke:#000}\
.hidden{stroke:#777;stroke-dasharray:20 12}.line{stroke:#1663b0;stroke-width:3}\
circle{fill:#2f8f4e;fill-opacity:.5}text{font-family:sans-serif;fill:#444}</style>";

/// Draws the visible and hidden parts of a layout as an SVG image, one user unit per millimetre.
///
/// The image is a check of the import: library objects and track with fewer than two known
/// endpoints appear as dots.
#[must_use]
pub fn render(layout: &Layout) -> String {
    let mut drawing = Drawing::default();
    for item in &layout.items {
        drawing.add_item(item);
    }
    drawing.finish()
}

/// SVG elements and the box around them; y points down here.
#[derive(Debug, Default)]
struct Drawing {
    elements: String,
    bounds: Option<Bounds>,
}

#[derive(Clone, Copy, Debug)]
struct Bounds {
    left: f64,
    top: f64,
    right: f64,
    bottom: f64,
}

impl Drawing {
    fn add_item(&mut self, item: &Item) {
        match &item.content {
            Content::Track(endpoints) => self.add_track(item, endpoints),
            Content::Drawing(shape) => self.add_shape(item.pose, shape),
            Content::LibraryObject | Content::UnknownDrawing(_) => self.add_dot(item.pose),
        }
    }

    fn add_track(&mut self, item: &Item, endpoints: &[Endpoint]) {
        let class = if item.hidden { "hidden" } else { "track" };
        let ends: Vec<Pose> = endpoints.iter().filter_map(|e| e.pose).collect();
        if ends.len() < 2 {
            self.add_dot(item.pose);
        } else if endpoints.len() > MAX_FIXED_ENDPOINTS {
            self.add_bridge_ways(class, &ends);
        } else {
            self.add_fixed_ways(class, &ends);
        }
    }

    /// Draws a curve between any two ends that lie on opposite sides of the piece.
    fn add_fixed_ways(&mut self, class: &str, ends: &[Pose]) {
        for (index, end) in ends.iter().enumerate() {
            for start in ends.iter().take(index) {
                if start.relative(*end).heading.abs() > FRAC_PI_2 {
                    self.add_curve(class, *start, *end);
                }
            }
        }
    }

    /// Draws the straight ways of a turntable or traverser, from each end to the middle.
    fn add_bridge_ways(&mut self, class: &str, ends: &[Pose]) {
        let Some(centre) = bridge_centre(ends) else {
            return;
        };
        for end in ends {
            let middle = end.place(Pose {
                x: end.relative(centre).x,
                ..Pose::default()
            });
            self.add_line(class, &[*end, middle]);
        }
    }

    /// Draws a curve between two poses that point out of the piece.
    fn add_curve(&mut self, class: &str, start: Pose, end: Pose) {
        let inwards = Pose {
            x: -start.distance(end) * CONTROL_DISTANCE,
            ..Pose::default()
        };
        let (x0, y0) = self.point(start);
        let (x1, y1) = self.point(start.place(inwards));
        let (x2, y2) = self.point(end.place(inwards));
        let (x3, y3) = self.point(end);
        self.add(format_args!(
            r#"<path class="{class}" d="M{x0:.1} {y0:.1}C{x1:.1} {y1:.1} {x2:.1} {y2:.1} {x3:.1} {y3:.1}"/>"#
        ));
    }

    fn add_dot(&mut self, pose: Pose) {
        let (x, y) = self.point(pose);
        self.add(format_args!(
            r#"<circle cx="{x:.1}" cy="{y:.1}" r="{OBJECT_RADIUS}"/>"#
        ));
    }
    fn add_shape(&mut self, pose: Pose, shape: &Shape) {
        match shape {
            Shape::FlexTrack { far_end } => self.add_line("line", &[pose, pose.place(*far_end)]),
            Shape::CentredLine {
                direction,
                half_length,
                label,
            } => {
                let along = pose.place(Pose {
                    heading: *direction,
                    ..Pose::default()
                });
                let end = |x| {
                    along.place(Pose {
                        x,
                        ..Pose::default()
                    })
                };
                self.add_line("line", &[end(-half_length), end(*half_length)]);
                self.add_text(pose, label);
            }
            Shape::Polyline { steps } => {
                let mut points = vec![pose];
                let mut end = pose;
                for step in steps {
                    let turned = end.place(Pose {
                        heading: step.turn,
                        ..Pose::default()
                    });
                    end = turned.place(Pose {
                        x: step.length,
                        ..Pose::default()
                    });
                    points.push(end);
                }
                self.add_line("line", &points);
            }
            Shape::Label { text, .. } => self.add_text(pose, text),
        }
    }

    fn add_line(&mut self, class: &str, poses: &[Pose]) {
        let mut path = String::new();
        for pose in poses {
            let (x, y) = self.point(*pose);
            let command = if path.is_empty() { 'M' } else { 'L' };
            append(&mut path, format_args!("{command}{x:.1} {y:.1}"));
        }
        self.add(format_args!(r#"<path class="{class}" d="{path}"/>"#));
    }

    fn add_text(&mut self, pose: Pose, text: &str) {
        let (x, y) = self.point(pose);
        let text = escape(text);
        self.add(format_args!(
            r#"<text x="{x:.1}" y="{y:.1}" font-size="{LABEL_SIZE}">{text}</text>"#
        ));
    }

    /// Converts a position to SVG coordinates and extends the image to it.
    fn point(&mut self, pose: Pose) -> (f64, f64) {
        let (x, y) = (pose.x, -pose.y);
        let bounds = self.bounds.unwrap_or(Bounds {
            left: x,
            top: y,
            right: x,
            bottom: y,
        });
        self.bounds = Some(Bounds {
            left: bounds.left.min(x),
            top: bounds.top.min(y),
            right: bounds.right.max(x),
            bottom: bounds.bottom.max(y),
        });
        (x, y)
    }

    fn add(&mut self, element: fmt::Arguments<'_>) {
        append(&mut self.elements, element);
        self.elements.push('\n');
    }

    fn finish(self) -> String {
        let Bounds {
            left,
            top,
            right,
            bottom,
        } = self.bounds.unwrap_or(Bounds {
            left: 0.0,
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
        });
        let (x, y) = (left - MARGIN, top - MARGIN);
        let (width, height) = (right - left + 2.0 * MARGIN, bottom - top + 2.0 * MARGIN);
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" \
             viewBox=\"{x:.1} {y:.1} {width:.1} {height:.1}\">\n{STYLE}\n{}</svg>\n",
            self.elements
        )
    }
}

/// The point where the axes of a turntable meet, or the mean of the ends if all are parallel.
fn bridge_centre(ends: &[Pose]) -> Option<Pose> {
    let first = ends.first()?;
    let crossing = ends
        .iter()
        .map(|end| first.relative(*end))
        .max_by(|a, b| a.heading.sin().abs().total_cmp(&b.heading.sin().abs()))?;
    let (sin, cos) = crossing.heading.sin_cos();
    if sin.abs() > MIN_CROSSING_SINE {
        return Some(first.place(Pose {
            x: crossing.x - crossing.y * cos / sin,
            ..Pose::default()
        }));
    }
    let (count, x, y) = ends.iter().fold((0.0, 0.0, 0.0), |(count, x, y), end| {
        (count + 1.0, x + end.x, y + end.y)
    });
    Some(Pose {
        x: x / count,
        y: y / count,
        ..Pose::default()
    })
}

fn append(target: &mut String, text: fmt::Arguments<'_>) {
    target.push_str(&text.to_string());
}

/// Escapes markup and replaces control characters, which XML does not allow.
fn escape(text: &str) -> String {
    let text = text.replace(char::is_control, "\u{fffd}");
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_markup_and_control_characters() {
        assert_eq!(escape("<a & \u{1}b>"), "&lt;a &amp; \u{fffd}b&gt;");
    }
}

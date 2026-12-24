// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fmt::{self, Display, Formatter};

use spwk_spike_import_xtrackcad::{
    Colour, ImportPlan, LineType, LineWidth, Point, Segment, ShapeStyle, Track, TrackKind,
    Turntable,
};

const MARGIN_MM: f64 = 50.0;
const HALF_TURN_DEG: f64 = 180.0;
const HAIRLINE_MM: f64 = 0.5;
const HEAVY_LINE_MM: f64 = 6.0;

/// Draws the plan; the y axis is turned over, because it points down in SVG.
pub(crate) fn draw(plan: &ImportPlan) -> String {
    let drawings = plan
        .drawings
        .iter()
        .flat_map(|drawing| &drawing.shapes)
        .map(|shape| path(&shape.segments, &shape_style(&shape.style)));
    let pits = plan.tracks.iter().filter_map(|track| track.turntable.as_ref()).map(pit);
    let tracks = plan
        .tracks
        .iter()
        .flat_map(|track| track.paths.iter().map(|way| path(&way.segments, track_style(track))));
    let joints = plan.joints.iter().filter_map(|joint| {
        let end = plan.tracks.get(joint.first.track)?.ends.get(joint.first.end)?;
        let Point { x_mm, y_mm } = end.position;
        Some(format!("<circle cx=\"{x_mm:.2}\" cy=\"{:.2}\" r=\"6\"/>\n", -y_mm))
    });
    let body: String = drawings.chain(pits).chain(tracks).chain(joints).collect();
    let (low, high) = bounds(plan);
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{:.1} {:.1} {:.1} {:.1}\">\n\
         <rect x=\"-100000\" y=\"-100000\" width=\"200000\" height=\"200000\" fill=\"#fff\"/>\n\
         {body}</svg>\n",
        low.x_mm - MARGIN_MM,
        -high.y_mm - MARGIN_MM,
        high.x_mm - low.x_mm + 2.0 * MARGIN_MM,
        high.y_mm - low.y_mm + 2.0 * MARGIN_MM,
    )
}

fn shape_style(style: &ShapeStyle) -> String {
    let Colour { red, green, blue } = style.colour;
    let colour = format!("#{red:02x}{green:02x}{blue:02x}");
    if style.is_filled {
        return format!("fill=\"{colour}\"");
    }
    let width_mm = match style.width {
        LineWidth::Hairline => HAIRLINE_MM,
        LineWidth::Millimetres(width_mm) => width_mm,
        LineWidth::Heavy => HEAVY_LINE_MM,
    };
    let dashes = dashes(style.line_type);
    format!("fill=\"none\" stroke=\"{colour}\" stroke-width=\"{width_mm:.2}\"{dashes}")
}

/// The dashes and gaps of a line type in millimetres; the files do not state their lengths.
fn dashes(line_type: LineType) -> &'static str {
    match line_type {
        LineType::Solid => "",
        LineType::Dashed => " stroke-dasharray=\"20 10\"",
        LineType::Dotted => " stroke-dasharray=\"3 8\"",
        LineType::DashDot => " stroke-dasharray=\"20 8 3 8\"",
        LineType::DashDotDot => " stroke-dasharray=\"20 8 3 8 3 8\"",
        LineType::Centre => " stroke-dasharray=\"40 8 3 8\"",
        LineType::Phantom => " stroke-dasharray=\"40 8 3 8 3 8\"",
    }
}

fn pit(Turntable { centre, radius_mm, .. }: &Turntable) -> String {
    let Point { x_mm, y_mm } = centre;
    format!(
        "<circle cx=\"{x_mm:.2}\" cy=\"{:.2}\" r=\"{radius_mm:.2}\" fill=\"none\" stroke=\"#8e44ad\"/>\n",
        -y_mm
    )
}

fn track_style(track: &Track) -> &'static str {
    if track.is_hidden {
        return "fill=\"none\" stroke=\"#1f5fa8\" stroke-width=\"8\" stroke-dasharray=\"20 12\"";
    }
    match track.kind {
        TrackKind::Turnout => "fill=\"none\" stroke=\"#c0392b\" stroke-width=\"8\"",
        TrackKind::Crossing | TrackKind::Turntable | TrackKind::Other => {
            "fill=\"none\" stroke=\"#8e44ad\" stroke-width=\"8\""
        }
        TrackKind::Plain | TrackKind::DeadEnd => {
            "fill=\"none\" stroke=\"#1f5fa8\" stroke-width=\"8\""
        }
    }
}

/// The corners of the area that holds all ends of track.
fn bounds(plan: &ImportPlan) -> (Point, Point) {
    let mut ends = plan.tracks.iter().flat_map(|track| &track.ends).map(|end| end.position);
    let first = ends.next().unwrap_or(Point { x_mm: 0.0, y_mm: 0.0 });
    ends.fold((first, first), |(low, high), point| {
        (
            Point { x_mm: low.x_mm.min(point.x_mm), y_mm: low.y_mm.min(point.y_mm) },
            Point { x_mm: high.x_mm.max(point.x_mm), y_mm: high.y_mm.max(point.y_mm) },
        )
    })
}

fn path(segments: &[Segment], style: &str) -> String {
    let mut curves = String::new();
    let mut position = None;
    for segment in segments {
        if position != Some(segment.start()) {
            curves.push_str(&start(segment));
        }
        curves.push_str(&Curve(segment).to_string());
        position = Some(segment.end());
    }
    format!("<path d=\"{curves}\" {style}/>\n")
}

fn start(segment: &Segment) -> String {
    let Point { x_mm, y_mm } = segment.start();
    format!("M{x_mm:.2} {:.2}", -y_mm)
}

/// The curve of a segment from its start, which the path has already reached.
struct Curve<'a>(&'a Segment);

impl Display for Curve<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match *self.0 {
            Segment::Line { end, .. } => write!(formatter, "L{:.2} {:.2}", end.x_mm, -end.y_mm),
            Segment::Bezier { start_control: a, end_control: b, end, .. } => write!(
                formatter,
                "C{:.2} {:.2} {:.2} {:.2} {:.2} {:.2}",
                a.x_mm, -a.y_mm, b.x_mm, -b.y_mm, end.x_mm, -end.y_mm
            ),
            Segment::Arc { centre, radius_mm, start_deg, sweep_deg } => {
                arc(formatter, centre, radius_mm, start_deg, sweep_deg)
            }
        }
    }
}

/// Writes an arc in steps of at most half a turn, because one SVG arc cannot be a full circle.
fn arc(
    formatter: &mut Formatter<'_>,
    centre: Point,
    radius_mm: f64,
    start_deg: f64,
    sweep_deg: f64,
) -> fmt::Result {
    let mut done = 0.0_f64;
    let direction = u8::from(sweep_deg < 0.0);
    while done < sweep_deg.abs() {
        done = (done + HALF_TURN_DEG).min(sweep_deg.abs());
        let sweep_deg = done.copysign(sweep_deg);
        let end = Segment::Arc { centre, radius_mm, start_deg, sweep_deg }.end();
        write!(
            formatter,
            "A{radius_mm:.2} {radius_mm:.2} 0 0 {direction} {:.2} {:.2}",
            end.x_mm, -end.y_mm
        )?;
    }
    Ok(())
}

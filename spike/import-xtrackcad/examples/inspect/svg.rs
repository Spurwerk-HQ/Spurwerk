// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fmt::{self, Display, Formatter};

use spwk_spike_import_xtrackcad::{DrawingUse, ImportPlan, Point, Segment, Track, TrackKind};

const MARGIN_MM: f64 = 50.0;
const HALF_TURN_DEG: f64 = 180.0;

/// Draws the plan; the y axis is turned over, because it points down in SVG.
pub(crate) fn draw(plan: &ImportPlan) -> String {
    let drawings =
        plan.drawings.iter().map(|drawing| path(&drawing.segments, style(drawing.purpose)));
    let tracks = plan
        .tracks
        .iter()
        .flat_map(|track| track.paths.iter().map(|way| path(&way.segments, track_style(track))));
    let joints = plan.joints.iter().filter_map(|joint| {
        let end = plan.tracks.get(joint.first.track)?.ends.get(joint.first.end)?;
        let Point { x_mm, y_mm } = end.position;
        Some(format!("<circle cx=\"{x_mm:.2}\" cy=\"{:.2}\" r=\"6\"/>\n", -y_mm))
    });
    let body: String = drawings.chain(tracks).chain(joints).collect();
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

fn style(purpose: DrawingUse) -> &'static str {
    match purpose {
        DrawingUse::TableEdge => "stroke=\"#333\" stroke-width=\"6\"",
        DrawingUse::Benchwork => "stroke=\"#c8a878\" stroke-width=\"4\"",
        DrawingUse::Sketch | DrawingUse::Dimension | DrawingUse::Structure => {
            "stroke=\"#bbb\" stroke-width=\"2\""
        }
    }
}

fn track_style(track: &Track) -> &'static str {
    if track.is_hidden {
        return "stroke=\"#1f5fa8\" stroke-width=\"8\" stroke-dasharray=\"20 12\"";
    }
    match track.kind {
        TrackKind::Turnout => "stroke=\"#c0392b\" stroke-width=\"8\"",
        TrackKind::Crossing | TrackKind::Turntable | TrackKind::Other => {
            "stroke=\"#8e44ad\" stroke-width=\"8\""
        }
        TrackKind::Plain | TrackKind::DeadEnd => "stroke=\"#1f5fa8\" stroke-width=\"8\"",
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
    let curves: String = segments.iter().map(|segment| Curve(segment).to_string()).collect();
    format!("<path d=\"{curves}\" fill=\"none\" {style}/>\n")
}

struct Curve<'a>(&'a Segment);

impl Display for Curve<'_> {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let start = self.0.start();
        write!(formatter, "M{:.2} {:.2}", start.x_mm, -start.y_mm)?;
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

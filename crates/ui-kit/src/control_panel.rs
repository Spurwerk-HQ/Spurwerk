// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the control panel draws the state of track and the aspects of signals (design system 03 §8,
//! 15 §4).

use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Shape;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::Vec2;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::PatternToken;

use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;

/// The widths of track in points: at rest, with a state that needs attention, and occupied.
const REST_WIDTH: f32 = 3.0;
const ALERT_WIDTH: f32 = 5.0;
const OCCUPIED_WIDTH: f32 = 7.0;
/// Where the chevrons of a train route stand along the track.
const CHEVRONS: [f32; 2] = [1.0 / 3.0, 2.0 / 3.0];
/// The side of a lamp in the sides of a signal's head.
const LAMP_SHARE: f32 = 0.6;

/// The state of track on the control panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrackState {
    /// Nothing is on it and no route is set.
    Free,
    /// A route for a train is set.
    TrainRoute,
    /// A route for shunting is set.
    ShuntingRoute,
    /// Something is on it.
    Occupied,
    /// Nothing says what is on it.
    Unknown,
    /// Its rails are connected.
    ShortCircuit,
}

/// What a signal tells the driver.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SignalAspect {
    /// To stop.
    Stop,
    /// To go on.
    Proceed,
    /// To expect a stop or a lower speed.
    Caution,
    /// To shunt.
    Shunting,
    /// Nothing, or nobody knows what.
    Unknown,
}

/// Draws a theme pattern between two points, using round dots for the unknown state.
pub fn paint_pattern(
    painter: &Painter,
    kit: &Kit,
    ends: [Pos2; 2],
    stroke: Stroke,
    token: PatternToken,
) {
    let pattern = kit.theme().pattern(token);
    let (dash, gap) = (pattern.dash.get(), pattern.gap.get());
    let shapes = if token == PatternToken::Dot {
        let radius = stroke.width / 2.0;
        Shape::dotted_line(&ends, stroke.color, dash + gap + radius, radius)
    } else {
        Shape::dashed_line(&ends, stroke, dash, gap)
    };
    painter.extend(shapes);
}

/// Draws track from one end to the other, which is the direction of travel, in this state.
pub fn paint_track(painter: &Painter, kit: &Kit, [start, end]: [Pos2; 2], state: TrackState) {
    let (width, colour) = match state {
        TrackState::Free => (REST_WIDTH, ColourToken::ControlPanelTrackFree),
        TrackState::TrainRoute | TrackState::ShuntingRoute => {
            (REST_WIDTH, ColourToken::ControlPanelRoute)
        }
        TrackState::Occupied => (OCCUPIED_WIDTH, ColourToken::ControlPanelOccupied),
        TrackState::Unknown => (ALERT_WIDTH, ColourToken::ControlPanelUnknown),
        TrackState::ShortCircuit => (ALERT_WIDTH, ColourToken::ControlPanelShortCircuit),
    };
    if let Some(ground) = kit.safety_surface(colour) {
        let border = kit.length(LengthToken::StrokeContrastBorder);
        painter.line_segment([start, end], Stroke::new(width + 2.0 * border, ground));
    }
    let stroke = Stroke::new(width, kit.colour(colour));
    match state {
        TrackState::ShuntingRoute => {
            paint_pattern(painter, kit, [start, end], stroke, PatternToken::Dash);
        }
        TrackState::Unknown => paint_pattern(painter, kit, [start, end], stroke, PatternToken::Dot),
        TrackState::Free
        | TrackState::TrainRoute
        | TrackState::Occupied
        | TrackState::ShortCircuit => {
            painter.line_segment([start, end], stroke);
        }
    }
    match state {
        TrackState::TrainRoute => paint_chevrons(painter, kit, [start, end], stroke),
        TrackState::Unknown => paint_cue(painter, kit, start.lerp(end, 0.5), Mark::Unknown, stroke),
        TrackState::ShortCircuit => {
            paint_cue(painter, kit, start.lerp(end, 0.5), Mark::Error, stroke);
        }
        TrackState::Free | TrackState::ShuntingRoute | TrackState::Occupied => {}
    }
}

/// Draws the arrow heads that point in the direction of travel.
fn paint_chevrons(painter: &Painter, kit: &Kit, [start, end]: [Pos2; 2], stroke: Stroke) {
    let along = (end - start).normalized() * kit.length(LengthToken::Space2);
    let line = Stroke::new(spwk_theme::api::RAILWAY_STROKE, stroke.color);
    for share in CHEVRONS {
        let tip = start.lerp(end, share) + along / 2.0;
        let back = tip - along;
        let wings = [back + along.rot90(), tip, back - along.rot90()];
        painter.add(Shape::line(wings.to_vec(), line));
    }
}

/// Draws the mark of a state on a ground of its own above the middle of the track.
fn paint_cue(painter: &Painter, kit: &Kit, centre: Pos2, mark: Mark, stroke: Stroke) {
    let side = kit.length(LengthToken::SizeIconSmall);
    let place = Rect::from_center_size(centre, Vec2::splat(side));
    let surface = (mark == Mark::Error)
        .then(|| kit.safety_surface(ColourToken::ControlPanelShortCircuit))
        .flatten();
    let ground = surface.unwrap_or_else(|| kit.colour(ColourToken::CanvasBackground));
    painter.circle_filled(centre, side / 2.0 + stroke.width / 2.0, ground);
    mark::paint(painter, kit, place, mark, stroke.color);
}

/// Draws the head of a signal around `centre` with the lamp of `aspect`, for travel to the right.
pub fn paint_signal(painter: &Painter, kit: &Kit, centre: Pos2, aspect: SignalAspect) {
    let side = kit.length(LengthToken::SizeIcon);
    let head = Rect::from_center_size(centre, Vec2::splat(side));
    let frame = kit.stroke(LengthToken::StrokeControl, ColourToken::ControlPanelRoute);
    painter.rect_stroke(head, 0.0, frame, StrokeKind::Inside);

    let reach = side * LAMP_SHARE / 2.0;
    let lamp = |colour| kit.colour(colour);
    let triangle = vec![
        centre + vec2(-reach, -reach),
        centre + vec2(reach, 0.0),
        centre + vec2(-reach, reach),
    ];
    match aspect {
        SignalAspect::Stop => {
            kit.protect(
                painter,
                head.shrink(frame.width),
                ColourToken::ControlPanelSignalStop,
            );
            let lamp = lamp(ColourToken::ControlPanelSignalStop);
            painter.rect_filled(head.shrink(side / 2.0 - reach), 0.0, lamp);
        }
        SignalAspect::Proceed => {
            let lamp = lamp(ColourToken::ControlPanelSignalProceed);
            painter.add(Shape::convex_polygon(triangle, lamp, Stroke::NONE));
        }
        SignalAspect::Shunting => {
            let colour = ColourToken::ControlPanelSignalProceed;
            let outline = Stroke::new(spwk_theme::api::RAILWAY_STROKE, kit.colour(colour));
            painter.add(Shape::closed_line(triangle, outline));
        }
        SignalAspect::Caution => {
            let lamp = lamp(ColourToken::ControlPanelSignalCaution);
            let corners = [
                vec2(0.0, -reach),
                vec2(reach, 0.0),
                vec2(0.0, reach),
                vec2(-reach, 0.0),
            ];
            let corners = corners.map(|corner| centre + corner).to_vec();
            painter.add(Shape::convex_polygon(corners, lamp, Stroke::NONE));
        }
        SignalAspect::Unknown => {
            let colour = lamp(ColourToken::ControlPanelUnknown);
            mark::paint(painter, kit, head, Mark::Unknown, colour);
        }
    }
}

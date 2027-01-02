// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Drawing and bending track with the pointer, with the length typed on the way (R-TRK-2).

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::Ui;
use spwk_geometry::api::Shape;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_project::api::Command;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::DrawnTrack;
use spwk_track::api::Undrawn;

use super::PlanCanvas;
use super::PlanRequest;
use super::PlanView;
use super::feedback;
use crate::camera::Camera;
use crate::gesture::Gesture;
use crate::marks::Marks;

/// The most characters of a length that is typed while drawing.
const MOST_TYPED: usize = 16;

impl PlanCanvas {
    /// Takes what the user types while drawing as the length of the track.
    pub(super) fn type_length(&mut self, ui: &Ui) {
        if !matches!(
            self.gesture,
            Some(Gesture::Draw { .. } | Gesture::Bend { .. })
        ) {
            self.typed.clear();
            return;
        }
        ui.input(|input| {
            for event in &input.events {
                if let Event::Text(text) = event {
                    let is_part = |sign: &char| {
                        sign.is_ascii_digit() || matches!(sign, '.' | ',' | '/' | ' ')
                    };
                    let room = MOST_TYPED.saturating_sub(self.typed.len());
                    self.typed.extend(text.chars().filter(is_part).take(room));
                }
            }
            if input.key_pressed(Key::Backspace) {
                self.typed.pop();
            }
        });
    }

    /// The track that the drag draws or bends, as long as the user typed. `None` while no drag does.
    pub(super) fn drawn(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        gesture: Gesture,
        camera: Camera,
    ) -> Option<Result<DrawnTrack, Undrawn>> {
        let snapping = feedback::snapping(ui, view, camera);
        let track = view.project.track();
        let minimum = view.project.settings().minimum_radius();
        let drawn = match gesture {
            Gesture::Draw { from, to } => {
                let [from, to] = [from, to].map(|point| snapping.drawn_to(track, point));
                track.draw(from, to, snapping.reach(), minimum)
            }
            Gesture::Bend { end, to } => {
                let to = snapping.drawn_to(track, to);
                track.bend_to(end, to, snapping.reach(), minimum)
            }
            Gesture::Band { .. } | Gesture::Move { .. } | Gesture::Annotate { .. } => return None,
        };
        let typed = view.translator.read_length(&self.typed, view.lengths);
        Some(drawn.map(|drawn| {
            let longer = typed.and_then(|length| drawn.with_length(length));
            longer.unwrap_or(drawn)
        }))
    }

    /// The edit that carries out what `drawn` shows.
    pub(super) fn draw(
        view: PlanView<'_>,
        gesture: Gesture,
        drawn: &DrawnTrack,
    ) -> Option<PlanRequest> {
        let curves = vec![drawn.curve];
        Some(PlanRequest::Edit(
            if let Gesture::Bend { end, .. } = gesture {
                Command::Reshape {
                    piece: end.piece,
                    curves,
                }
            } else {
                Command::PlaceFree {
                    curves,
                    layer: view.layer?,
                }
            },
        ))
    }

    /// The track that the drag draws, or the open endpoint where a drag would begin.
    pub(super) fn paint_drawn(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        marks: &mut Marks<'_>,
    ) {
        if self.gesture.is_some() {
            self.paint_bent(ui, view, marks);
            return;
        }
        let reach = feedback::snapping(ui, view, marks.camera).reach();
        let pointer = response.hover_pos();
        let place = pointer.map(|at| marks.camera.to_plan(at, response.rect));
        let end = place.and_then(|at| view.project.track().open_end_near(at, reach));
        if let Some((_, end)) = end {
            marks.snap_ring(end.position);
        }
    }

    /// The track that a drag draws or bends.
    pub(super) fn paint_bent(&self, ui: &Ui, view: PlanView<'_>, marks: &mut Marks<'_>) {
        let drawn = self
            .gesture
            .and_then(|gesture| self.drawn(ui, view, gesture, marks.camera));
        if let Some((drawn, pointer)) = drawn.zip(ui.pointer_latest_pos()) {
            let half_width = self.plan.new_half_width();
            if let Ok(drawn) = &drawn {
                paint_track(drawn, half_width, view, marks);
            }
            marks.label(pointer, track_text(&drawn, view));
        }
    }
}

/// Outlines drawn track and marks what its ends join.
pub(super) fn paint_track(
    drawn: &DrawnTrack,
    half_width: f64,
    view: PlanView<'_>,
    marks: &mut Marks<'_>,
) {
    marks.outline_of_curve(&drawn.curve, half_width);
    for end in [drawn.start, drawn.end].into_iter().flatten() {
        if let Some(end) = view.project.track().endpoint(end) {
            marks.snap_ring(end.position);
        }
    }
}
/// The measures of drawn track, or why there is none.
pub(super) fn track_text(drawn: &Result<DrawnTrack, Undrawn>, view: PlanView<'_>) -> String {
    drawn.as_ref().map_or_else(
        |reason| undrawn_text(*reason, view),
        |drawn| drawn_text(drawn, view),
    )
}
/// Why no track is drawn.
fn undrawn_text(reason: Undrawn, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let minimum = view.project.settings().minimum_radius();
    match (reason, minimum) {
        (Undrawn::TooTight, Some(minimum)) => {
            let radius = translator.length_with_unit(minimum, view.lengths);
            let values = Arguments::new().text("radius", &radius);
            translator.text_with(MessageId::new("plan-drawn-too-tight"), &values)
        }
        (Undrawn::NoWay, _) | (Undrawn::TooTight, None) => {
            let id = MessageId::new("plan-drawn-no-way");
            translator.text(id).into_owned()
        }
    }
}

/// The measures of the track that is drawn.
fn drawn_text(drawn: &DrawnTrack, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let measure = |length| translator.length_with_unit(length, view.lengths);
    let length = measure(drawn.curve.length());
    let degrees = |angle: Angle| Number {
        value: angle.normalised().degrees(),
        decimals: 1,
    };
    let (start, end) = (drawn.curve.start(), drawn.curve.end());
    if drawn.curve.shape() == Shape::Straight {
        let values = Arguments::new()
            .text("length", &length)
            .number("angle", degrees(start.direction));
        return translator.text_with(MessageId::new("plan-drawn-line"), &values);
    }
    let radius = measure(drawn.curve.tightest().radius().unwrap_or(Length::ZERO));
    let values = Arguments::new()
        .text("length", &length)
        .text("radius", &radius)
        .number("angle", degrees(end.direction - start.direction));
    translator.text_with(MessageId::new("plan-drawn-bend"), &values)
}

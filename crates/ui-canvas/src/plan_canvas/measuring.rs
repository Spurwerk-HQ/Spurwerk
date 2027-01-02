// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Measuring with the ruler, with the protractor and along the track (design system 14 §3).

use eframe::egui::PointerButton;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use glam::DVec2;
use spwk_geometry::api::Bounds;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_track::api::EndpointRef;
use spwk_track::api::MeasuredWay;
use spwk_ui_kit::api::is_focus_visible;

use super::PlanCanvas;
use super::PlanView;
use super::feedback;
use crate::camera::Camera;
use crate::keyboard::KeyAction;
use crate::marks::Marks;
use crate::measurement;
use crate::measurement::Instrument;
use crate::measurement::Measurement;
use crate::measurement::Reading;
use crate::navigation;
use crate::selection::Selection;
use crate::tool::Tool;

/// How far a point of a measurement may lie beside the track on which it was set, in millimetres.
const BESIDE: f64 = 0.01;

impl PlanCanvas {
    /// Begins to measure at the focused object, or in the middle of the view, once the tool is in
    /// use.
    pub(super) fn begin_measuring(
        &mut self,
        ui: &Ui,
        view: PlanView<'_>,
        selection: &Selection,
        camera: Camera,
    ) {
        let Tool::Measure(instrument) = self.tool else {
            self.measurement = None;
            return;
        };
        if self
            .measurement
            .as_ref()
            .is_none_or(|one| one.instrument() != instrument)
        {
            let start = Self::start_of_measurement(view, selection);
            let start = start.unwrap_or(camera.centre);
            let pointer = ui.pointer_latest_pos();
            self.measurement = Some(Measurement::new(instrument, start, pointer));
        }
    }

    /// The last free end of the focused piece, or the place of another focused object.
    fn start_of_measurement(view: PlanView<'_>, selection: &Selection) -> Option<DVec2> {
        let plan = view.project.track();
        let focused = selection.focused()?;
        let end = plan.open_ends_of(focused).last();
        let end = end.map(|(_, end)| end.position);
        end.or_else(|| Some(plan.object(focused)?.start().position))
    }

    /// Lets the next point follow the pointer; the primary button sets it. A drag sets a point at
    /// each of its ends.
    pub(super) fn point_measurement(
        &mut self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
    ) {
        if navigation::is_panning(ui, response) {
            self.has_panned = true;
            return;
        }
        let Some(measurement) = &mut self.measurement else {
            return;
        };
        if response.is_pointer_button_down_on() || response.clicked_by(PointerButton::Primary) {
            response.request_focus();
        }
        if response.hovered() {
            ui.set_cursor_icon(self.tool.pointer());
        }
        let snapping = feedback::snapping(ui, view, camera);
        let reach = camera.reach(view.kit.length(LengthToken::SizeTargetMin));
        let track = view.project.track();
        let (instrument, plan) = (measurement.instrument(), &self.plan);
        let on_plan = |at| {
            let point = camera.to_plan(at, response.rect);
            match instrument {
                Instrument::Ruler | Instrument::Protractor => snapping.annotated_to(track, point),
                Instrument::TrackWay => {
                    let place = plan.on_track(track, point, reach);
                    place.map_or(point, |place| place.position)
                }
            }
        };
        if response.drag_started_by(PointerButton::Primary)
            && let Some(pressed) = ui.input(|input| input.pointer.press_origin())
        {
            measurement.set(on_plan(pressed));
        }
        let Some(pointer) = response.interact_pointer_pos().or(response.hover_pos()) else {
            return;
        };
        if measurement.has_moved(Some(pointer)) {
            measurement.follow(on_plan(pointer));
        }
        if response.clicked_by(PointerButton::Primary)
            || response.drag_stopped_by(PointerButton::Primary)
        {
            measurement.set(on_plan(pointer));
        }
    }

    /// Does with the measurement what a key asks for; returns the camera that shows its next point.
    pub(super) fn key_measurement(
        &mut self,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
        action: KeyAction,
    ) -> Camera {
        let Some(measurement) = &mut self.measurement else {
            return camera;
        };
        match action {
            KeyAction::Go(direction, _) => measurement.go(direction, view.project.track()),
            KeyAction::Nudge(distance) => {
                measurement.nudge(distance);
                if measurement.instrument() == Instrument::TrackWay {
                    let reach = distance.length() + BESIDE;
                    let track = view.project.track();
                    if let Some(place) = self.plan.on_track(track, measurement.next(), reach) {
                        measurement.follow(place.position);
                    }
                }
            }
            KeyAction::Inspect => measurement.set(measurement.next()),
            KeyAction::Cancel => {
                if !measurement.clear() {
                    self.set_tool(Tool::Select);
                }
                return camera;
            }
            KeyAction::Remove => return camera,
        }
        let place = Bounds::at(measurement.next());
        camera.revealing(place, response.rect.size())
    }

    /// Brings the next point to a free end.
    pub(super) fn measure_at(&mut self, view: PlanView<'_>, end: EndpointRef) {
        let end = view.project.track().endpoint(end);
        if let Some((measurement, end)) = self.measurement.as_mut().zip(end) {
            measurement.nudge(end.position - measurement.next());
        }
    }

    /// The shortest way along the track between two points on it.
    fn way_between(&self, view: PlanView<'_>, ends: [DVec2; 2]) -> Option<MeasuredWay> {
        let track = view.project.track();
        // A joint lies on both of its pieces.
        let [from, to] = ends.map(|end| self.plan.places_on_track(track, end, BESIDE));
        let to: Vec<_> = to.collect();
        let pairs = from.flat_map(|from| to.iter().map(move |to| (from, *to)));
        let ways = pairs.filter_map(|(from, to)| track.measured_way(from, to));
        ways.min_by(|one, other| one.length.total_cmp(&other.length))
    }

    /// Draws the measurement and says its result.
    pub(super) fn paint_measurement(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        marks: &mut Marks<'_>,
    ) {
        let Some(measurement) = &self.measurement else {
            return;
        };
        let text = match (measurement.instrument(), measurement.reading()) {
            (_, reading @ Reading::Point(at)) => {
                marks.measured_points(&[at]);
                reading_text(reading, view)
            }
            (Instrument::TrackWay, Reading::Way(ends)) => {
                let way = self.way_between(view, ends);
                let curves = way.as_ref().map(|way| way.curves.as_slice());
                marks.followed(curves.unwrap_or_default());
                marks.measured_points(&ends);
                way_text(way.map(|way| way.length), view)
            }
            (_, reading @ Reading::Way(ends)) => {
                marks.ruler(ends, view.lengths);
                marks.measured_points(&ends);
                reading_text(reading, view)
            }
            (_, reading @ Reading::Corner { at, ways }) => {
                marks.protractor(at, ways);
                marks.measured_points(&[at, ways[0], ways[1]]);
                reading_text(reading, view)
            }
        };
        let at = marks.camera.to_screen(measurement.next(), response.rect);
        let place = marks.label(at, text.clone());
        let id = response.id.with("measurement");
        let status = ui.interact(place, id, Sense::hover());
        status.widget_info(|| WidgetInfo::labeled(Role::Status, true, &text));
        if is_focus_visible(ui) {
            // A point that follows the pointer changes too often to be read out.
            ui.accesskit_node_builder(id, |node| node.set_live(Live::Polite));
        }
    }
}

/// How long the way along the track is, if there is one.
fn way_text(length: Option<Length>, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let Some(length) = length else {
        let text = translator.text(MessageId::new("plan-measured-no-track"));
        return text.into_owned();
    };
    let length = translator.length_with_unit(length, view.lengths);
    let values = Arguments::new().text("distance", &length);
    translator.text_with(MessageId::new("plan-measured-track"), &values)
}

fn reading_text(reading: Reading, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let length = |millimetres| {
        let length = Length::from_millimetres(millimetres);
        translator.length_with_unit(length, view.lengths)
    };
    let degrees = |angle: Angle| Number {
        value: angle.degrees(),
        decimals: 1,
    };
    match reading {
        Reading::Point(at) => {
            let [x, y] = at.to_array().map(length);
            let values = Arguments::new().text("x", &x).text("y", &y);
            translator.text_with(MessageId::new("plan-measured-point"), &values)
        }
        Reading::Way([from, to]) => {
            let distance = length(from.distance(to));
            let [right, up] = (to - from).to_array().map(length);
            let values = Arguments::new()
                .text("distance", &distance)
                .number("angle", degrees(measurement::direction([from, to])))
                .text("right", &right)
                .text("up", &up);
            translator.text_with(MessageId::new("plan-measured-way"), &values)
        }
        Reading::Corner { at, ways } => {
            let angle = measurement::corner(at, ways).abs();
            let values = Arguments::new().number("angle", degrees(angle));
            translator.text_with(MessageId::new("plan-measured-angle"), &values)
        }
    }
}

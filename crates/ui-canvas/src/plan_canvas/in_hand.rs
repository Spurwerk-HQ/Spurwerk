// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Placing the piece in hand (R-TRK-1, design system 14 §3).

use std::sync::Arc;

use eframe::egui::CursorIcon;
use eframe::egui::PointerButton;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Side;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_project::api::Command;
use spwk_shared_kernel::api::MessageId;
use spwk_track::api::EndpointRef;
use spwk_track::api::Support;
use spwk_track::api::TrackDistances;
use spwk_ui_kit::api::is_focus_visible;

use super::PlanAccess;
use super::PlanCanvas;
use super::PlanRequest;
use super::PlanView;
use super::feedback;
use super::flex_in_hand;
use crate::camera::Camera;
use crate::drawn_plan::half_width;
use crate::hand::Hand;
use crate::hand::HeldPiece;
use crate::hand::Hold;
use crate::keyboard::KeyAction;
use crate::marks::Marks;
use crate::navigation;
use crate::piece_name::piece_name;
use crate::selection::Selection;
use crate::tool::Tool;

/// What the next frame does with the piece in hand.
#[derive(Clone, Debug)]
pub(super) enum HandOrder {
    /// Takes up a piece of this article, whose system has these distances.
    Take(Arc<Article>, TrackDistances),
    Turn(Side),
    Join(EndpointRef),
}

impl PlanCanvas {
    /// Takes a piece of `article` in hand, to be placed at the pointer or with the keyboard.
    /// `distances` tell how far it lies beside other track. The canvas gets the focus.
    pub fn take(&mut self, article: Arc<Article>, distances: TrackDistances) {
        self.set_tool(Tool::Select);
        self.hand_order = Some(HandOrder::Take(article, distances));
    }

    /// The article of the piece in hand.
    #[must_use]
    pub fn in_hand(&self) -> Option<&Arc<Article>> {
        self.hand.as_ref().map(Hand::article)
    }

    /// Turns the piece in hand, or joins it at its next endpoint.
    pub fn turn_in_hand(&mut self, side: Side) {
        self.hand_order = Some(HandOrder::Turn(side));
    }

    /// Follows orders from outside the canvas and drops a piece that cannot be placed; returns the
    /// camera that shows the piece. The focus goes to track that was placed, so that the next
    /// article begins there.
    pub(super) fn follow_hand_order(
        &mut self,
        ui: &Ui,
        view: PlanView<'_>,
        selection: &mut Selection,
        response: &Response,
        camera: Camera,
    ) -> Camera {
        let order = self.hand_order.take();
        if view.access == PlanAccess::ReadOnly || view.layer.is_none() {
            self.hand = None;
            return camera;
        }
        let plan = view.project.track();
        let snapping = feedback::snapping(ui, view, camera);
        if let Some(placed) = self.hand.as_mut().and_then(|hand| hand.newly_placed(plan)) {
            selection.focus(placed);
        }
        match (order, &mut self.hand) {
            (None, _) | (Some(HandOrder::Turn(_) | HandOrder::Join(_)), None) => return camera,
            (Some(HandOrder::Take(article, distances)), hand) => {
                let beside = selection.focused();
                let mut taken = Hand::new((article, distances), plan, beside, camera.centre);
                taken.pointer = ui.pointer_latest_pos();
                *hand = Some(taken);
                response.request_focus();
            }
            (Some(HandOrder::Turn(side)), Some(hand)) => hand.turn(side, plan, snapping),
            (Some(HandOrder::Join(end)), Some(hand)) => hand.join(plan, end),
        }
        self.showing_hand(ui, view, response, camera)
    }

    /// The camera that shows the piece in hand with the least movement.
    fn showing_hand(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
    ) -> Camera {
        let bounds = self.hand.as_ref().and_then(|hand| {
            let snapping = feedback::snapping(ui, view, camera);
            let bounds = if let Some(laying) = hand.laying() {
                flex_in_hand::extent(laying, view, snapping)?
            } else {
                let held = hand.held(view.project.track(), snapping);
                let curves = placed_curves(hand, held);
                curves.iter().map(Curve::bounds).reduce(Bounds::union)?
            };
            Some(bounds.grown(half_width(
                Some(hand.article().track.gauge),
                Support::Ground,
            )))
        });
        bounds.map_or(camera, |bounds| {
            camera.revealing(bounds, response.rect.size())
        })
    }

    /// Lets the piece in hand follow the pointer; the primary button places it.
    pub(super) fn point_hand(
        &mut self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
    ) -> Option<PlanRequest> {
        if navigation::is_panning(ui, response) {
            self.has_panned = true;
            ui.set_cursor_icon(CursorIcon::Grabbing);
            return None;
        }
        let hand = self.hand.as_mut()?;
        if response.is_pointer_button_down_on() {
            response.request_focus();
        }
        let pointer = response.interact_pointer_pos().or(response.hover_pos());
        if pointer.is_some() && pointer != hand.pointer {
            hand.pointer = pointer;
            hand.follow(camera.to_plan(pointer?, response.rect));
        }
        let is_released = response.clicked_by(PointerButton::Primary)
            || response.drag_stopped_by(PointerButton::Primary);
        is_released
            .then(|| self.place_hand(ui, view, camera))
            .flatten()
    }

    /// Does with the piece in hand what a key asks for.
    pub(super) fn move_hand(
        &mut self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        camera: Camera,
        action: KeyAction,
    ) -> (Camera, Option<PlanRequest>) {
        let plan = view.project.track();
        let snapping = feedback::snapping(ui, view, camera);
        let mut request = None;
        match (action, &mut self.hand) {
            (KeyAction::Go(direction, _), Some(hand)) => hand.go(direction, plan, snapping),
            (KeyAction::Nudge(distance), Some(hand)) => hand.nudge(distance, plan, snapping),
            (KeyAction::Inspect, _) => request = self.place_hand(ui, view, camera),
            (KeyAction::Cancel, hand) => {
                if !hand.as_mut().is_some_and(Hand::stop_laying) {
                    *hand = None;
                }
            }
            (KeyAction::Remove, _) | (_, None) => {}
        }
        (self.showing_hand(ui, view, response, camera), request)
    }

    /// Places the piece in hand and goes on with the next one at its end.
    fn place_hand(&mut self, ui: &Ui, view: PlanView<'_>, camera: Camera) -> Option<PlanRequest> {
        let layer = view.layer?;
        let hand = self.hand.as_mut()?;
        let snapping = feedback::snapping(ui, view, camera);
        ui.request_repaint();
        if hand.is_flex() {
            return flex_in_hand::lay(hand, view, snapping);
        }
        let held = hand.held(view.project.track(), snapping);
        hand.go_on(held);
        let (article, placement) = (Arc::clone(hand.article()), held.placement);
        Some(match held.hold {
            Hold::Line(line) => PlanRequest::FitIn {
                article,
                placement,
                line,
            },
            Hold::Nothing | Hold::Joint(..) | Hold::Beside(..) => {
                PlanRequest::Edit(Command::PlaceArticle {
                    article,
                    placement,
                    layer,
                })
            }
        })
    }

    /// Draws the piece in hand and says what it joins.
    pub(super) fn paint_hand(
        &self,
        ui: &Ui,
        view: PlanView<'_>,
        response: &Response,
        marks: &mut Marks<'_>,
    ) {
        let Some(hand) = &self.hand else {
            return;
        };
        if let Some(laying) = hand.laying() {
            flex_in_hand::paint(ui, (hand, laying), view, response, marks);
            return;
        }
        let snapping = feedback::snapping(ui, view, marks.camera);
        let held = hand.held(view.project.track(), snapping);
        let half_width = half_width(Some(hand.article().track.gauge), Support::Ground);
        for curve in placed_curves(hand, held) {
            marks.outline_of_curve(&curve, half_width);
        }
        if held.hold != Hold::Nothing {
            marks.snap_ring(held.end.position);
        }
        let text = hand_text(hand, held, view);
        tell(ui, response, marks, held.end.position, &text);
    }
}

/// Says `text` about the piece in hand beside `end` and to assistive technology.
pub(super) fn tell(ui: &Ui, response: &Response, marks: &Marks<'_>, end: DVec2, text: &str) {
    let end = marks.camera.to_screen(end, response.rect);
    let place = marks.label(end, text.to_owned());
    let id = response.id.with("hand");
    let status = ui.interact(place, id, Sense::hover());
    status.widget_info(|| WidgetInfo::labeled(Role::Status, true, text));
    if is_focus_visible(ui) {
        // A piece that follows the pointer changes too often to be read out.
        ui.accesskit_node_builder(id, |node| node.set_live(Live::Polite));
    }
}

fn placed_curves(hand: &Hand, held: HeldPiece) -> Vec<Curve> {
    let curves = hand.geometry().curves().into_iter();
    curves.map(|curve| curve.placed(held.placement)).collect()
}

/// Which article is held, and what it joins at which angle or how far it is turned.
fn hand_text(hand: &Hand, held: HeldPiece, view: PlanView<'_>) -> String {
    let translator = view.translator;
    let article = hand.article();
    let number = article.number().map(|number| number.number.as_str());
    let name = number.or_else(|| article.name(translator.tag()));
    let angle = Number {
        value: held.placement.rotation().normalised().degrees(),
        decimals: 1,
    };
    let values = Arguments::new()
        .text("article", name.unwrap_or_default())
        .number("angle", angle);
    let track = view.project.track();
    let name = |piece| {
        let piece = track.piece(piece)?;
        Some(piece_name(view.project, piece, translator))
    };
    match held.hold {
        Hold::Nothing => translator.text_with(MessageId::new("plan-hand-free"), &values),
        Hold::Joint(target, gap) => {
            let piece = name(target.piece).unwrap_or_default();
            let gap = translator.length_with_unit(gap, view.lengths);
            let values = values.text("piece", &piece).text("gap", &gap);
            translator.text_with(MessageId::new("plan-hand-joining"), &values)
        }
        Hold::Line(line) => {
            let piece = name(line).unwrap_or_default();
            let values = values.text("piece", &piece);
            translator.text_with(MessageId::new("plan-hand-in-line"), &values)
        }
        Hold::Beside(piece, distance) => {
            let piece = name(piece).unwrap_or_default();
            let distance = translator.length_with_unit(distance, view.lengths);
            let values = values.text("piece", &piece).text("distance", &distance);
            translator.text_with(MessageId::new("plan-hand-beside"), &values)
        }
    }
}

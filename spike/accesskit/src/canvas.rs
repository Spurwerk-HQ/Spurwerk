// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The plan canvas: custom-drawn objects, each a node of its own in the AccessKit tree.
//!
//! Keyboard model of design system 14 §6: only the current object is in the Tab order, the arrow
//! keys move the focus to the nearest object in their direction, Space toggles the selection,
//! Enter opens the object and Shift+F10 asks for its context menu.

use eframe::egui::{
    self, Color32, EventFilter, Id, Key, Painter, Pos2, Rect, Role, Sense, Stroke, Ui, UiBuilder,
    Vec2, accesskit,
};

use crate::model::{Kind, PlanObject};

/// Roles the canvas gives its nodes.
#[derive(Clone, Copy)]
pub struct Roles {
    pub document: Role,
    pub object: Role,
    pub symbol: Role,
}

impl Roles {
    /// The first choice of design system 14 §6: AccessKit's graphics roles.
    pub fn graphics() -> Self {
        Self {
            document: Role::GraphicsDocument,
            object: Role::GraphicsObject,
            symbol: Role::GraphicsSymbol,
        }
    }

    /// The fallback of design system 14 §6.
    pub fn fallback() -> Self {
        Self {
            document: Role::Group,
            object: Role::Group,
            symbol: Role::Button,
        }
    }
}

/// How a selected object tells assistive technology that it is selected.
#[derive(Clone, Copy)]
pub enum SelectionCue {
    /// The selected state alone.
    State,
    /// The selected state and the description "Selected" (design system 08 §2).
    StateAndDescription,
}

/// What happened on the canvas in this frame, by object index.
pub enum CanvasEvent {
    Focused(usize),
    Clicked(usize),
    SelectionToggled(usize),
    Opened(usize),
    ContextMenu(usize),
}

/// Canvas state that outlives a frame.
pub struct Canvas {
    pub current: usize,
    focus_request: Option<usize>,
    cue: SelectionCue,
}

impl Canvas {
    pub fn new(cue: SelectionCue) -> Self {
        Self {
            current: 0,
            focus_request: None,
            cue,
        }
    }

    /// The egui id, and so the AccessKit node id, of an object.
    pub fn object_id(index: usize) -> Id {
        Id::unique(("plan-object", index))
    }

    /// Moves the keyboard focus to an object in the next frame.
    pub fn focus(&mut self, index: usize) {
        self.current = index;
        self.focus_request = Some(index);
    }

    /// Draws the canvas into the remaining space of `ui` and reports what the user did.
    pub fn show(&mut self, ui: &mut Ui, objects: &[PlanObject], roles: Roles) -> Vec<CanvasEvent> {
        let rect = ui.available_rect_before_wrap();
        let builder = UiBuilder::new()
            .id_salt("plan-canvas")
            .max_rect(rect)
            .accessibility_role(roles.document)
            .accessibility_label("Plan, layer Station");
        ui.scope_builder(builder, |ui| self.contents(ui, rect, objects, roles))
            .inner
    }

    fn contents(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        objects: &[PlanObject],
        roles: Roles,
    ) -> Vec<CanvasEvent> {
        let mut events = Vec::new();
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, Color32::from_gray(28));
        let centre = |i: usize| objects.get(i).map(|o| rect.min + o.centre.to_vec2());
        for (a, b) in [(0, 1), (1, 2), (1, 3)] {
            if let (Some(p), Some(q)) = (centre(a), centre(b)) {
                painter.line_segment([p, q], Stroke::new(4.0, Color32::from_gray(150)));
            }
        }
        for (i, obj) in objects.iter().enumerate() {
            let id = Self::object_id(i);
            let r = Rect::from_center_size(rect.min + obj.centre.to_vec2(), size(obj.kind));
            // Only the current object is focusable, so that Tab enters and leaves the canvas once.
            let sense = if i == self.current {
                Sense::click()
            } else {
                Sense::CLICK
            };
            let resp = ui.interact(r, id, sense);
            let role = match obj.kind {
                Kind::Track | Kind::Turnout => roles.object,
                Kind::FreeEnd | Kind::Finding => roles.symbol,
            };
            let cue = self.cue;
            ui.ctx().accesskit_node_builder(id, |n| {
                n.set_role(role);
                n.set_label(obj.name.clone());
                n.set_selected(obj.selected);
                if obj.selected && matches!(cue, SelectionCue::StateAndDescription) {
                    n.set_description("Selected");
                }
                n.set_bounds(accesskit::Rect {
                    x0: r.min.x.into(),
                    y0: r.min.y.into(),
                    x1: r.max.x.into(),
                    y1: r.max.y.into(),
                });
                n.add_action(accesskit::Action::Focus);
                n.add_action(accesskit::Action::Click);
                n.add_action(accesskit::Action::ShowContextMenu);
            });
            let (focus_asked, menu_asked) = ui.input(|inp| {
                (
                    inp.has_accesskit_action_request(id, accesskit::Action::Focus),
                    inp.has_accesskit_action_request(id, accesskit::Action::ShowContextMenu),
                )
            });
            if focus_asked {
                self.focus(i);
            }
            if menu_asked {
                events.push(CanvasEvent::ContextMenu(i));
            }
            if resp.clicked() {
                self.focus(i);
                events.push(CanvasEvent::Clicked(i));
            }
            if resp.gained_focus() {
                events.push(CanvasEvent::Focused(i));
            }
            draw_object(&painter, r, obj, resp.has_focus());
        }
        self.keyboard(ui, objects, &mut events);
        if let Some(i) = self.focus_request.take() {
            ui.memory_mut(|m| m.request_focus(Self::object_id(i)));
        }
        events
    }

    fn keyboard(&mut self, ui: &Ui, objects: &[PlanObject], events: &mut Vec<CanvasEvent>) {
        let id = Self::object_id(self.current);
        if !ui.memory(|m| m.has_focus(id)) {
            return;
        }
        let filter = EventFilter {
            horizontal_arrows: true,
            vertical_arrows: true,
            ..Default::default()
        };
        ui.memory_mut(|m| m.set_focus_lock_filter(id, filter));
        let (dir, space, enter, menu) = ui.input(|i| {
            let dir = [
                (Key::ArrowLeft, Vec2::new(-1.0, 0.0)),
                (Key::ArrowRight, Vec2::new(1.0, 0.0)),
                (Key::ArrowUp, Vec2::new(0.0, -1.0)),
                (Key::ArrowDown, Vec2::new(0.0, 1.0)),
            ]
            .into_iter()
            .find(|(k, _)| i.key_pressed(*k))
            .map(|(_, d)| d);
            let menu = i.key_pressed(Key::F10) && i.modifiers.shift_only();
            (
                dir,
                i.key_pressed(Key::Space),
                i.key_pressed(Key::Enter),
                menu,
            )
        });
        if let Some(next) = dir.and_then(|d| nearest(objects, self.current, d)) {
            self.focus(next);
        }
        if space {
            events.push(CanvasEvent::SelectionToggled(self.current));
        }
        if enter {
            events.push(CanvasEvent::Opened(self.current));
        }
        if menu {
            events.push(CanvasEvent::ContextMenu(self.current));
        }
    }
}

fn size(kind: Kind) -> Vec2 {
    match kind {
        Kind::Track => Vec2::new(90.0, 18.0),
        Kind::Turnout => Vec2::new(70.0, 40.0),
        Kind::FreeEnd | Kind::Finding => Vec2::splat(26.0),
    }
}

fn draw_object(painter: &Painter, r: Rect, obj: &PlanObject, focused: bool) {
    let fill = match obj.kind {
        Kind::Track => Color32::from_rgb(70, 110, 160),
        Kind::Turnout => Color32::from_rgb(90, 140, 90),
        Kind::FreeEnd => Color32::from_rgb(200, 170, 60),
        Kind::Finding => Color32::from_rgb(200, 60, 50),
    };
    painter.rect_filled(r, 4.0, fill);
    if obj.selected {
        painter.rect_stroke(
            r.expand(3.0),
            4.0,
            Stroke::new(2.0, Color32::WHITE),
            egui::StrokeKind::Outside,
        );
    }
    if focused {
        painter.rect_stroke(
            r.expand(7.0),
            6.0,
            Stroke::new(3.0, Color32::from_rgb(255, 210, 0)),
            egui::StrokeKind::Outside,
        );
    }
    let short = obj.name.split(',').next().unwrap_or_default();
    painter.text(
        r.center_bottom() + Vec2::new(0.0, 6.0),
        egui::Align2::CENTER_TOP,
        short,
        egui::FontId::proportional(12.0),
        Color32::from_gray(220),
    );
}

/// The object nearest to `from` whose centre lies within 45° of `dir`.
fn nearest(objects: &[PlanObject], from: usize, dir: Vec2) -> Option<usize> {
    let origin: Pos2 = objects.get(from)?.centre;
    objects
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != from)
        .filter_map(|(i, o)| {
            let d = o.centre - origin;
            let along = d.dot(dir);
            (along > 0.0 && along >= d.length() * std::f32::consts::FRAC_1_SQRT_2)
                .then_some((i, d.length()))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

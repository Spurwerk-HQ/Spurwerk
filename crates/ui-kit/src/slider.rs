// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The slider (design system 11 §6).

use std::ops::RangeInclusive;

use eframe::egui::AsIdSalt;
use eframe::egui::EventFilter;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::ActionData;
use eframe::egui::accesskit::Orientation;
use eframe::egui::accesskit::Role;
use eframe::egui::lerp;
use eframe::egui::pos2;
use eframe::egui::remap_clamp;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::state;
use crate::text;

/// The part of the range that Page Up, Page Down and a click beside the thumb go.
const LARGE_STEP: f64 = 0.1;
/// The height of a vertical slider in heights of a control.
const VERTICAL_CONTROLS: f32 = 6.0;

/// The keys that change the value.
const ARROWS: EventFilter = EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: false,
};

/// A value in a range, of which the position matters more than the exact number.
#[derive(Clone, Debug)]
#[must_use = "a slider does nothing until it is shown"]
pub struct Slider<'a> {
    key: IdSalt,
    label: &'a str,
    text: &'a str,
    range: RangeInclusive<f64>,
    step: f64,
    line: SliderLine,
    face: SliderFace,
}

/// Whose looks a slider has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SliderFace {
    /// Its own, between its label and its value.
    Labelled,
    /// Those of the speed control of a throttle, which says name and speed itself.
    Throttle,
}

/// Which way the values of a slider grow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderLine {
    /// To the right.
    #[default]
    Horizontal,
    /// Upwards.
    Vertical,
}

impl<'a> Slider<'a> {
    /// A slider from 0 to 1 in steps of a hundredth, with a key that is unique among the elements
    /// beside it and the same in every frame.
    ///
    /// `text` is the value with its unit, as the user reads it.
    pub fn new(key: impl AsIdSalt, label: &'a str, text: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            text,
            range: 0.0..=1.0,
            step: 0.01,
            line: SliderLine::Horizontal,
            face: SliderFace::Labelled,
        }
    }

    /// Sets the values that the slider takes, `step` apart.
    pub const fn range(mut self, range: RangeInclusive<f64>, step: f64) -> Self {
        self.range = range;
        self.step = step;
        self
    }

    /// Sets which way the values grow.
    pub const fn line(mut self, line: SliderLine) -> Self {
        self.line = line;
        self
    }

    /// Makes it the speed control of a throttle: upright, with a thumb for touch, without texts.
    pub(crate) const fn for_throttle(mut self) -> Self {
        self.line = SliderLine::Vertical;
        self.face = SliderFace::Throttle;
        self
    }

    /// The id of the slider when it is shown in `ui`.
    pub(crate) fn id(&self, ui: &Ui) -> Id {
        ui.make_persistent_id(self.key)
    }

    /// Adds the slider to `ui` between its label and its value, and returns another value once the
    /// user chooses it.
    pub fn show(self, ui: &mut Ui, kit: &Kit, value: f64) -> Option<f64> {
        let id = self.id(ui);
        if self.face == SliderFace::Throttle {
            let chosen = self.show_line(ui, kit, id, value);
            ui.accesskit_node_builder(id, |node| node.set_label(self.label));
            return chosen;
        }
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
            let style = (TextToken::Body, ColourToken::TextPrimary);
            let label = id.with("label");
            text::paragraph(ui, kit, label, self.label, style);

            let chosen = self.show_line(ui, kit, id, value);
            ui.accesskit_node_builder(id, |node| node.push_labelled_by(label.accesskit_id()));

            let style = (TextToken::Number, ColourToken::TextPrimary);
            text::paragraph(ui, kit, id.with("value"), self.text, style);
            chosen
        })
        .inner
    }

    /// Adds the track with its thumb and returns another value once the user chooses it.
    fn show_line(&self, ui: &mut Ui, kit: &Kit, id: Id, value: f64) -> Option<f64> {
        let (_, rect) = ui.allocate_space(self.size(ui, kit));
        let response = ui.interact(rect, id, Sense::click_and_drag());
        let side = kit.length(self.thumb());
        let place = Place::of(kit, rect, self.line, side);
        let chosen = self
            .follow_keys(ui, id, value)
            .or_else(|| self.follow_pointer(ui, &response, &place, value));
        let shown = chosen.unwrap_or(value);
        self.paint(ui, kit, &response, &place, shown);
        self.expose(ui, id, shown);
        chosen.filter(|chosen| (chosen - value).abs() > f64::EPSILON)
    }

    /// The side of the thumb.
    const fn thumb(&self) -> LengthToken {
        match self.face {
            SliderFace::Labelled => LengthToken::SizeTargetMin,
            SliderFace::Throttle => LengthToken::SizeTouchTarget,
        }
    }

    /// The colours of the track, the filled part and the thumb.
    const fn parts(&self) -> [ColourToken; 3] {
        match self.face {
            SliderFace::Labelled => [
                ColourToken::SliderTrack,
                ColourToken::SliderFill,
                ColourToken::SliderThumb,
            ],
            SliderFace::Throttle => [
                ColourToken::ThrottleTrackRest,
                ColourToken::ThrottleValueRest,
                ColourToken::ThrottleThumbRest,
            ],
        }
    }

    fn size(&self, ui: &Ui, kit: &Kit) -> Vec2 {
        let across = kit.length(LengthToken::SizeControl);
        let across = across.max(kit.length(self.thumb()));
        match self.line {
            SliderLine::Horizontal => vec2(ui.available_width(), across),
            SliderLine::Vertical => vec2(across, across * VERTICAL_CONTROLS),
        }
    }

    /// The value after the keys and the requests of assistive technology.
    fn follow_keys(&self, ui: &Ui, id: Id, value: f64) -> Option<f64> {
        if !ui.is_enabled() {
            return None;
        }
        let large = (self.range.end() - self.range.start()) * LARGE_STEP;
        let asked = |action| ui.input(|input| input.has_accesskit_action_request(id, action));
        let mut wanted = None;
        let mut go_to = |to: f64| wanted = Some(to);
        if asked(Action::Increment) {
            go_to(value + self.step);
        }
        if asked(Action::Decrement) {
            go_to(value - self.step);
        }
        if let Some(to) = asked_value(ui, id) {
            go_to(to);
        }
        if focus::focused(ui) == Some(id) {
            focus::hold(ui, id, ARROWS);
            for (key, to) in [
                (Key::ArrowUp, value + self.step),
                (Key::ArrowRight, value + self.step),
                (Key::ArrowDown, value - self.step),
                (Key::ArrowLeft, value - self.step),
                (Key::PageUp, value + large),
                (Key::PageDown, value - large),
                (Key::Home, *self.range.start()),
                (Key::End, *self.range.end()),
            ] {
                if keys::take(ui, key) {
                    go_to(to);
                }
            }
        }
        wanted.map(|to| self.at_step(to))
    }

    /// The value after a drag of the thumb or a click beside it.
    fn follow_pointer(
        &self,
        ui: &Ui,
        response: &Response,
        place: &Place,
        value: f64,
    ) -> Option<f64> {
        let held: Option<Held> = state::take(ui, response.id);
        let pointer = response.interact_pointer_pos()?;
        let thumb = place.thumb(self.share(value));
        if response.drag_started() || response.clicked() {
            response.request_focus();
        }
        if response.clicked() {
            let target = self.value_at(place, pointer);
            let large = (self.range.end() - self.range.start()) * LARGE_STEP;
            let step = (target - value).clamp(-large, large);
            return (!thumb.contains(pointer)).then(|| self.at_step(value + step));
        }
        let origin = ui.input(|input| input.pointer.press_origin());
        let grabbed = || {
            let origin = origin.filter(|origin| thumb.contains(*origin))?;
            response
                .drag_started()
                .then_some(Held(origin - thumb.center()))
        };
        let held = held.or_else(grabbed)?;
        if response.dragged() {
            state::keep(ui, response.id, held);
        }
        let target = self.value_at(place, pointer - held.0);
        Some(self.at_step(target))
    }

    /// The value at which the middle of the thumb is at `pointer`.
    fn value_at(&self, place: &Place, pointer: Pos2) -> f64 {
        lerp(self.range.clone(), f64::from(place.share_at(pointer)))
    }
    /// The value of the range that is nearest to `value` and a whole number of steps from its
    /// start.
    fn at_step(&self, value: f64) -> f64 {
        let (start, end) = (*self.range.start(), *self.range.end());
        let steps = ((value - start) / self.step).round();
        (start + steps * self.step).clamp(start, end)
    }

    /// How far `value` is along the range, from 0 to 1.
    fn share(&self, value: f64) -> f32 {
        #[expect(clippy::cast_possible_truncation, reason = "egui draws in f32")]
        let share = remap_clamp(value, self.range.clone(), 0.0..=1.0) as f32;
        share
    }

    fn paint(&self, ui: &Ui, kit: &Kit, response: &Response, place: &Place, value: f64) {
        let share = self.share(value);
        let [track, fill, thumb] = self.parts();
        let [fill, thumb, outline] = if response.enabled() {
            let outline = if kit.shows_hover(response) || response.dragged() {
                ColourToken::FieldBorderHover
            } else {
                ColourToken::SliderBorder
            };
            [fill, thumb, outline]
        } else {
            [
                ColourToken::TextDisabled,
                ColourToken::TextDisabled,
                ColourToken::BorderHairline,
            ]
        };
        let radius = kit.radius(LengthToken::RadiusControl);
        let outline = kit.stroke(LengthToken::StrokeControl, outline);
        let painter = ui.painter();
        painter.rect_filled(place.track, radius, kit.colour(track));
        painter.rect_filled(place.filled(share), radius, kit.colour(fill));
        painter.rect_stroke(place.track, radius, outline, StrokeKind::Inside);
        let knob = place.thumb(share);
        painter.rect(knob, radius, kit.colour(thumb), outline, StrokeKind::Inside);
        if kit.shows_hover(response) || response.dragged() {
            crate::hover::paint_outline(ui, kit, knob);
        }
        if kit.shows_focus(ui, response) {
            focus::paint_ring(ui, kit, knob);
        }
    }

    fn expose(&self, ui: &Ui, id: Id, value: f64) {
        let orientation = match self.line {
            SliderLine::Horizontal => Orientation::Horizontal,
            SliderLine::Vertical => Orientation::Vertical,
        };
        ui.accesskit_node_builder(id, |node| {
            node.set_role(Role::Slider);
            node.set_orientation(orientation);
            node.set_numeric_value(value);
            node.set_min_numeric_value(*self.range.start());
            node.set_max_numeric_value(*self.range.end());
            node.set_numeric_value_step(self.step);
            node.set_value(self.text);
            if ui.is_enabled() {
                node.add_action(Action::Increment);
                node.add_action(Action::Decrement);
                node.add_action(Action::SetValue);
            } else {
                node.set_disabled();
            }
        });
    }
}

/// The value that assistive technology asks the slider `id` to take.
fn asked_value(ui: &Ui, id: Id) -> Option<f64> {
    ui.input(|input| {
        let mut requests = input.accesskit_action_requests(id, Action::SetValue);
        requests.find_map(|request| match request.data {
            Some(ActionData::NumericValue(value)) => Some(value),
            _ => None,
        })
    })
}

/// How far from its middle the user holds the thumb.
#[derive(Clone, Copy)]
struct Held(Vec2);

/// Where the parts of a slider are.
struct Place {
    line: SliderLine,
    track: Rect,
    /// The middle of the thumb at the start and at the end of the range.
    ends: [f32; 2],
    /// The side of the thumb.
    side: f32,
}

impl Place {
    /// The parts in `rect` with a thumb of this `side`.
    fn of(kit: &Kit, rect: Rect, line: SliderLine, side: f32) -> Self {
        let width = kit.length(LengthToken::Space2);
        match line {
            SliderLine::Horizontal => Self {
                line,
                track: Rect::from_center_size(rect.center(), vec2(rect.width(), width)),
                ends: [rect.left() + side / 2.0, rect.right() - side / 2.0],
                side,
            },
            SliderLine::Vertical => Self {
                line,
                track: Rect::from_center_size(rect.center(), vec2(width, rect.height())),
                ends: [rect.bottom() - side / 2.0, rect.top() + side / 2.0],
                side,
            },
        }
    }

    fn along(&self, share: f32) -> f32 {
        let [start, end] = self.ends;
        lerp(start..=end, share)
    }

    /// How far along the range the thumb is with its middle at `pointer`.
    fn share_at(&self, pointer: Pos2) -> f32 {
        let along = match self.line {
            SliderLine::Horizontal => pointer.x,
            SliderLine::Vertical => pointer.y,
        };
        let [start, end] = self.ends;
        ((along - start) / (end - start)).clamp(0.0, 1.0)
    }

    fn thumb(&self, share: f32) -> Rect {
        let along = self.along(share);
        let centre = self.track.center();
        let centre = match self.line {
            SliderLine::Horizontal => pos2(along, centre.y),
            SliderLine::Vertical => pos2(centre.x, along),
        };
        Rect::from_center_size(centre, Vec2::splat(self.side))
    }

    /// The part of the track from the start of the range to the thumb.
    fn filled(&self, share: f32) -> Rect {
        let along = self.along(share);
        match self.line {
            SliderLine::Horizontal => self.track.with_max_x(along),
            SliderLine::Vertical => self.track.with_min_y(along),
        }
    }
}

#[cfg(test)]
mod tests;

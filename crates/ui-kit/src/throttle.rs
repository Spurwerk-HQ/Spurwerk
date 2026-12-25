// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The throttle (design system 15 §6).

use std::ops::Range;

use eframe::egui::AsIdSalt;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Margin;
use eframe::egui::Rect;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use spwk_ports_platform::api::Marked;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::container::Container;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::radio_group::RadioGroup;
use crate::radio_group::RadioLine;
use crate::safety_symbol::SafetySymbol;
use crate::slider::Slider;
use crate::state;
use crate::text;
use crate::throttle::driving::ThrottleControl;
use crate::throttle::driving::ThrottleDirection;
use crate::throttle::driving::ThrottleFunction;
use crate::throttle::driving::ThrottleInput;
use crate::throttle::driving::ThrottleState;
use crate::throttle::steering::Areas;
use crate::toggle_button::ToggleButton;
use crate::track_power_control;

pub(crate) mod driving;
mod steering;

/// The width of a throttle in heights of a control.
const WIDTH_IN_CONTROLS: f32 = 10.0;

/// Drives one locomotive by hand.
#[derive(Clone, Copy, Debug)]
#[must_use = "a throttle does nothing until it is shown"]
pub struct Throttle<'a> {
    key: IdSalt,
    texts: ThrottleTexts<'a>,
    state: ThrottleState,
    functions: &'a [ThrottleFunction],
    notice: Option<ThrottleNotice<'a>>,
}

/// What a throttle says.
#[derive(Clone, Copy, Debug)]
pub struct ThrottleTexts<'a> {
    /// The locomotive.
    pub name: &'a str,
    /// The name of the speed control.
    pub speed: &'a str,
    /// The speed as it is, large.
    pub readout: &'a str,
    /// The speed step below it.
    pub step: &'a str,
    /// Both together, as assistive technology reads them.
    pub speed_value: &'a str,
    /// The name of the choice of the direction.
    pub direction: &'a str,
    /// Its options, in the order of [`ThrottleDirection::ALL`].
    pub directions: [&'a str; 2],
    /// Stops this locomotive.
    pub stop: &'a str,
    /// The name of the functions together.
    pub functions: &'a str,
    /// Ends driving it.
    pub let_go: &'a str,
    /// Why the user cannot end that now.
    pub let_go_hint: Option<&'a str>,
    /// What the user did last, which is read when it changes; empty at first.
    pub announcement: &'a str,
}

/// Why a locomotive does not do what the user wants.
#[derive(Clone, Copy, Debug)]
pub struct ThrottleNotice<'a> {
    /// The reason and what helps.
    pub text: &'a str,
    /// What it means for the user.
    pub kind: ThrottleNoticeKind,
}

/// What a notice of a throttle means for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThrottleNoticeKind {
    /// Something that shows elsewhere too keeps the locomotive from driving.
    Warning,
    /// The user has lost the control of it, which is read at once.
    Error,
}

/// What came of drawing a throttle.
struct Shown {
    input: Option<ThrottleInput>,
    speed: Rect,
    buttons: Rect,
}

/// Shows `count` throttles beside and below each other, as many in a row as `ui` has room for.
pub fn show_throttles(ui: &mut Ui, kit: &Kit, count: usize, mut show: impl FnMut(&mut Ui, usize)) {
    let gap = kit.length(LengthToken::Space3);
    let room = ui.available_width();
    let width = (kit.length(LengthToken::SizeControl) * WIDTH_IN_CONTROLS).min(room);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a window has room for a few throttles"
    )]
    let columns = (((room + gap) / (width + gap)) as usize).max(1);
    let indices: Vec<_> = (0..count).collect();
    ui.spacing_mut().item_spacing = Vec2::splat(gap);
    for row in indices.chunks(columns) {
        ui.horizontal_top(|ui| {
            for index in row {
                ui.vertical(|ui| {
                    ui.set_width(width);
                    show(ui, *index);
                });
            }
        });
    }
}

impl<'a> Throttle<'a> {
    /// A throttle with a key that is unique among the elements beside it and the same in every
    /// frame.
    pub fn new(
        key: impl AsIdSalt,
        texts: ThrottleTexts<'a>,
        state: ThrottleState,
        functions: &'a [ThrottleFunction],
    ) -> Self {
        Self {
            key: IdSalt::new(key),
            texts,
            state,
            functions,
            notice: None,
        }
    }

    /// Sets why the locomotive does not do what the user wants.
    pub const fn notice(mut self, notice: Option<ThrottleNotice<'a>>) -> Self {
        self.notice = notice;
        self
    }

    /// Adds the throttle to `ui` over its whole width and returns what the user wants.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Option<ThrottleInput> {
        let id = ui.make_persistent_id(self.key);
        let areas: Option<Areas> = state::take(ui, id);
        let mut turned = 0.0;
        let steered = areas.and_then(|areas| {
            let steered = areas.take_input(ui, self.state, self.functions.len());
            turned = steered.turned;
            steered.input
        });
        let padding = kit.length(LengthToken::Space3);
        let frame = Frame::NONE
            .stroke(kit.stroke(LengthToken::StrokeHairline, ColourToken::BorderHairline))
            .inner_margin(Margin::from(padding));
        let group = Container {
            id,
            role: Role::Group,
            name: self.texts.name,
        };
        let framed = frame.show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            group.show(ui, |ui| self.show_content(ui, kit, id, steered))
        });
        let shown = framed.inner;
        let areas = Areas {
            throttle: framed.response.rect,
            speed: shown.speed,
            buttons: shown.buttons,
            turned,
        };
        state::keep(ui, id, areas);
        let live = Live::Polite;
        let place = framed.response.rect;
        let announcement = id.with("announcement");
        track_power_control::expose_state(ui, announcement, place, self.texts.announcement, live);
        steered.or(shown.input)
    }

    fn show_content(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        id: Id,
        steered: Option<ThrottleInput>,
    ) -> Shown {
        ui.spacing_mut().item_spacing = Vec2::splat(kit.length(LengthToken::Space2));
        let style = (TextToken::BodyStrong, ColourToken::TextPrimary);
        text::paragraph(ui, kit, id.with("name"), self.texts.name, style);
        if let Some(notice) = self.notice {
            notice.show(ui, kit, id.with("notice"));
            ui.accesskit_node_builder(ui.unique_id(), |node| {
                node.set_description(notice.text);
            });
        }
        let has_control = self.state.control == ThrottleControl::Full;
        let ((speed, place), main) = ui
            .horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space4);
                let shown = match steered {
                    Some(ThrottleInput::Speed(speed)) => speed,
                    _ => self.state.speed,
                };
                let speed = ui.add_enabled_ui(has_control, |ui| self.show_speed(ui, kit, shown));
                let main = ui.vertical(|ui| self.show_main(ui, kit, id));
                ((speed.inner, speed.response.rect), main.inner)
            })
            .inner;
        let buttons = ui.vertical(|ui| {
            let functions = ui
                .add_enabled_ui(has_control, |ui| self.show_functions(ui, kit, id))
                .inner;
            functions.or(self.show_let_go(ui, kit, id))
        });
        Shown {
            input: speed.or(main).or(buttons.inner),
            speed: place,
            buttons: buttons.response.rect,
        }
    }

    fn show_speed(&self, ui: &mut Ui, kit: &Kit, speed: u8) -> Option<ThrottleInput> {
        let slider = Slider::new("speed", self.texts.speed, self.texts.speed_value)
            .range(0.0..=f64::from(self.state.last_speed), 1.0)
            .for_throttle();
        let chosen = slider.show(ui, kit, f64::from(speed))?;
        Some(ThrottleInput::Speed(to_step(chosen)))
    }

    /// Adds the readout, the direction and the stop.
    fn show_main(&self, ui: &mut Ui, kit: &Kit, id: Id) -> Option<ThrottleInput> {
        let style = (TextToken::Speed, ColourToken::ThrottleReadout);
        text::paragraph(ui, kit, id.with("readout"), self.texts.readout, style);
        let style = (TextToken::NumberCaption, ColourToken::TextSecondary);
        text::paragraph(ui, kit, id.with("step"), self.texts.step, style);

        let has_control = self.state.control == ThrottleControl::Full;
        let turned = ui.add_enabled_ui(has_control, |ui| {
            let present = self.state.direction;
            let present = ThrottleDirection::ALL
                .iter()
                .position(|one| Some(*one) == present);
            // Without a known direction no option is the chosen one.
            let present = present.unwrap_or(ThrottleDirection::ALL.len());
            let group = RadioGroup::new("direction", self.texts.direction, &self.texts.directions);
            let chosen = group.line(RadioLine::Horizontal).show(ui, kit, present)?;
            let direction = ThrottleDirection::ALL.get(chosen)?;
            Some(ThrottleInput::Turn(*direction))
        });
        let can_stop = self.state.control != ThrottleControl::None;
        let stop = ui.add_enabled_ui(can_stop, |ui| {
            Button::new("stop", self.texts.stop).show(ui, kit).clicked()
        });
        let stop = stop.inner.then_some(ThrottleInput::Stop);
        stop.or(turned.inner)
    }

    fn show_functions(&self, ui: &mut Ui, kit: &Kit, id: Id) -> Option<ThrottleInput> {
        if self.functions.is_empty() {
            return None;
        }
        let group = Container {
            id: id.with("functions"),
            role: Role::Group,
            name: self.texts.functions,
        };
        let gap = kit.length(LengthToken::Space1);
        group.show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(gap);
            let mut switched = None;
            for row in self.function_rows(ui, kit, gap) {
                ui.horizontal(|ui| {
                    for index in row {
                        let clicked = self.show_function(ui, kit, index);
                        switched = switched.or(clicked);
                    }
                });
            }
            switched
        })
    }

    /// The functions that stand beside each other, for a row at a time.
    fn function_rows(&self, ui: &Ui, kit: &Kit, gap: f32) -> Vec<Range<usize>> {
        let room = ui.available_width();
        let mut rows = Vec::new();
        let mut start = 0;
        let mut taken = 0.0;
        for (index, function) in self.functions.iter().enumerate() {
            let width = Button::new(index, &function.label).width(ui, kit);
            if index > start && taken + width > room {
                rows.push(start..index);
                start = index;
                taken = 0.0;
            }
            taken += width + gap;
        }
        rows.push(start..self.functions.len());
        rows
    }

    fn show_function(&self, ui: &mut Ui, kit: &Kit, index: usize) -> Option<ThrottleInput> {
        let function = self.functions.get(index)?;
        let button = ToggleButton::new(("function", index), &function.label);
        let state = function.state.unwrap_or(Marked::No);
        let chosen = ui.add_enabled_ui(function.state.is_some(), |ui| button.show(ui, kit, state));
        chosen.inner.map(|_| ThrottleInput::Function(index))
    }
    fn show_let_go(&self, ui: &mut Ui, kit: &Kit, id: Id) -> Option<ThrottleInput> {
        let hint = self.texts.let_go_hint;
        let button = ui.add_enabled_ui(hint.is_none(), |ui| {
            let response = Button::new("let-go", self.texts.let_go).show(ui, kit);
            if let Some(hint) = hint {
                ui.accesskit_node_builder(response.id, |node| node.set_description(hint));
            }
            response.clicked()
        });
        if let Some(hint) = hint {
            let style = (TextToken::Caption, ColourToken::TextSecondary);
            text::paragraph(ui, kit, id.with("let-go-hint"), hint, style);
        }
        button.inner.then_some(ThrottleInput::LetGo)
    }
}

impl ThrottleNotice<'_> {
    fn show(self, ui: &mut Ui, kit: &Kit, id: Id) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space1);
            let side = LengthToken::SizeIconSmall;
            let (_, place) = ui.allocate_space(Vec2::splat(kit.length(side)));
            match self.kind {
                ThrottleNoticeKind::Warning => {
                    let colour = kit.colour(ColourToken::StatusWarning);
                    let centre = place.center();
                    SafetySymbol::Warning.paint(ui.painter(), kit, centre, side, colour);
                }
                ThrottleNoticeKind::Error => {
                    let colour = kit.colour(ColourToken::StatusError);
                    mark::paint(ui.painter(), kit, place, Mark::Error, colour);
                }
            }
            let style = (TextToken::Body, ColourToken::TextPrimary);
            text::paragraph(ui, kit, id, self.text, style);
            if self.kind == ThrottleNoticeKind::Error {
                ui.accesskit_node_builder(id, |node| node.set_live(Live::Assertive));
            }
        });
    }
}

/// The speed step at a place of the speed control.
fn to_step(value: f64) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the speed control has at most 255 steps"
    )]
    let step = value.round().clamp(0.0, f64::from(u8::MAX)) as u8;
    step
}

#[cfg(test)]
mod tests;

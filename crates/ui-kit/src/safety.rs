// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The controls that act on the whole layout: the emergency stop and track power (design system
//! 16 §3 and §4).
//!
//! They take their colours from the roles of safety and status themselves, because no theme gives
//! them a look of their own.

use eframe::egui::AsIdSalt;
use eframe::egui::Event;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::PointerButton;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::text;

/// The width of the emergency stop in smallest heights of a safety control.
const STOP_WIDTH: f32 = 3.0;

/// The control that stops the whole layout.
#[derive(Clone, Copy, Debug)]
#[must_use = "the control does nothing until it is shown"]
pub struct StopControl<'a> {
    key: IdSalt,
    label: &'a str,
    state: StopState,
}

/// Whether the emergency stop holds the layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StopState {
    /// No.
    Idle,
    /// Yes, until it is released elsewhere.
    Triggered,
}

/// The user pressed the emergency stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "a pressed emergency stop has to stop the layout"]
pub struct StopPressed;

impl<'a> StopControl<'a> {
    /// The control in this state, whose label says it.
    pub fn new(key: impl AsIdSalt, label: &'a str, state: StopState) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            state,
        }
    }

    /// Adds the control to `ui`, always available, and tells when it is pressed down.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Option<StopPressed> {
        let id = ui.make_persistent_id(self.key);
        let line = text::line(ui, self.label, kit.font(TextToken::Safety), f32::INFINITY);
        let height = kit.length(LengthToken::SizeSafetyMin);
        let icon = kit.length(LengthToken::SizeIconLarge);
        let padding = kit.length(LengthToken::Space4);
        let gap = kit.length(LengthToken::Space2);
        let content = icon + gap + line.size().x;
        let width = (content + 2.0 * padding).max(STOP_WIDTH * height);
        let (_, rect) = ui.allocate_space(vec2(width, height));
        let response = ui.interact(rect, id, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, self.label));

        let square = kit.radius(LengthToken::RadiusControl);
        let on_fill = kit.colour(ColourToken::SafetyStopOnFill);
        let fill = kit.paint_stop_fill(ui.painter(), rect);
        let outline = match self.state {
            StopState::Triggered => Some(LengthToken::StrokeSelectionIndicator),
            StopState::Idle => kit
                .shows_hover(&response)
                .then_some(LengthToken::StrokeControl),
        };
        if let Some(width) = outline {
            let inset = fill.shrink(kit.length(LengthToken::StrokeHairline));
            let outline = kit.stroke(width, ColourToken::SafetyStopOnFill);
            ui.painter()
                .rect_stroke(inset, square, outline, StrokeKind::Inside);
        }
        let start = rect.center().x - content / 2.0;
        let place = rect.with_min_x(start).with_max_x(start + icon);
        let size = LengthToken::SizeIconLarge;
        let stop = Mark::EmergencyStop;
        mark::paint_sized(ui.painter(), kit, place, stop, on_fill, size);
        text::paint_line(ui, rect.with_min_x(start + icon + gap), line, on_fill);
        if kit.shows_focus(ui, &response) {
            focus::paint_ring(ui, kit, rect);
        }
        was_pressed_down(ui, &response).then_some(StopPressed)
    }
}

/// Whether the pointer, a key or assistive technology pressed the element of `response` in this
/// pass. A key that repeats counts once.
fn was_pressed_down(ui: &Ui, response: &Response) -> bool {
    let by_pointer = response.contains_pointer()
        && ui.input(|input| input.pointer.button_pressed(PointerButton::Primary));
    let is_key_down = |event: &Event| {
        matches!(
            event,
            Event::Key {
                key: Key::Space | Key::Enter,
                pressed: true,
                repeat: false,
                ..
            }
        )
    };
    let by_key = response.has_focus() && ui.input(|input| input.events.iter().any(is_key_down));
    if response.has_focus() {
        keys::take_activation(ui);
    }
    let asked = ui.input(|input| input.has_accesskit_action_request(response.id, Action::Click));
    by_pointer || by_key || asked
}

/// The control that shows and switches track power.
#[derive(Clone, Copy, Debug)]
#[must_use = "the control does nothing until it is shown"]
pub struct TrackPowerControl<'a> {
    key: IdSalt,
    name: &'a str,
    labels: TrackPowerLabels<'a>,
    state: TrackPower,
}

/// What the control says in each state; it is always as wide as the longest of them.
#[derive(Clone, Copy, Debug)]
pub struct TrackPowerLabels<'a> {
    /// Off everywhere.
    pub off: &'a str,
    /// On everywhere.
    pub on: &'a str,
    /// Asked for but not reported yet.
    pub switching_on: &'a str,
    /// On in some places and off in others.
    pub partly_on: &'a str,
    /// Nothing reports it.
    pub unknown: &'a str,
}

/// The track power that the command stations and boosters report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrackPower {
    /// Off everywhere.
    Off,
    /// On everywhere.
    On,
    /// Asked for but not reported yet.
    SwitchingOn,
    /// On in some places and off in others.
    PartlyOn,
    /// Nothing reports it.
    Unknown,
}

impl TrackPower {
    const ALL: [Self; 5] = [
        Self::Off,
        Self::On,
        Self::SwitchingOn,
        Self::PartlyOn,
        Self::Unknown,
    ];

    /// The symbols before the label; everything but a steady "on" carries a warning.
    const fn marks(self) -> &'static [(Mark, ColourToken)] {
        const POWER: (Mark, ColourToken) = (Mark::Power, ColourToken::TextPrimary);
        const WARNING: (Mark, ColourToken) = (Mark::Warning, ColourToken::StatusWarning);
        match self {
            Self::On | Self::SwitchingOn => &[POWER],
            Self::Off => &[(Mark::Power, ColourToken::StatusWarning), WARNING],
            Self::PartlyOn | Self::Unknown => &[POWER, WARNING],
        }
    }
}

impl<'a> TrackPowerLabels<'a> {
    const fn of(&self, state: TrackPower) -> &'a str {
        match state {
            TrackPower::Off => self.off,
            TrackPower::On => self.on,
            TrackPower::SwitchingOn => self.switching_on,
            TrackPower::PartlyOn => self.partly_on,
            TrackPower::Unknown => self.unknown,
        }
    }
}

impl<'a> TrackPowerControl<'a> {
    /// The control called `name` in this state.
    pub fn new(
        key: impl AsIdSalt,
        name: &'a str,
        labels: TrackPowerLabels<'a>,
        state: TrackPower,
    ) -> Self {
        Self {
            key: IdSalt::new(key),
            name,
            labels,
            state,
        }
    }

    /// Adds the control to `ui`; the response tells when it was activated.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Response {
        let id = ui.make_persistent_id(self.key);
        let font = kit.font(TextToken::Safety);
        let label =
            |ui: &Ui, state| text::line(ui, self.labels.of(state), font.clone(), f32::INFINITY);
        let icon = kit.length(LengthToken::SizeIcon);
        let gap = kit.length(LengthToken::Space2);
        let padding = kit.length(LengthToken::Space3);
        let width = |state: TrackPower| {
            let marks: f32 = state.marks().iter().map(|_| icon + gap).sum();
            marks + label(ui, state).size().x
        };
        let widest = TrackPower::ALL.map(width).into_iter().fold(0.0, f32::max);
        let height = kit.length(LengthToken::SizeSafetyMin);
        let size = vec2(widest + 2.0 * padding, height);
        let (_, rect) = ui.allocate_space(size);
        let response = ui.interact(rect, id, Sense::click());
        if response.clicked() {
            response.request_focus();
            keys::take_activation(ui);
        }
        self.expose(ui, id, &response);

        let fill = if kit.shows_press(&response) {
            ColourToken::SurfacePressed
        } else if kit.shows_hover(&response) {
            ColourToken::SurfaceHover
        } else {
            ColourToken::SurfaceSunken
        };
        ui.painter().rect(
            rect,
            kit.radius(LengthToken::RadiusControl),
            kit.colour(fill),
            kit.stroke(LengthToken::StrokeControl, ColourToken::BorderControl),
            StrokeKind::Inside,
        );
        let mut place = Rect::from_min_size(rect.min, vec2(icon, rect.height()));
        place = place.translate(vec2(padding, 0.0));
        for (mark, colour) in self.state.marks() {
            let symbol = Rect::from_center_size(place.center(), vec2(icon, icon));
            kit.protect(ui.painter(), symbol, *colour);
            let colour = kit.colour(*colour);
            mark::paint_sized(
                ui.painter(),
                kit,
                place,
                *mark,
                colour,
                LengthToken::SizeIcon,
            );
            place = place.translate(vec2(icon + gap, 0.0));
        }
        let colour = kit.colour(ColourToken::TextPrimary);
        let line = label(ui, self.state);
        text::paint_line(ui, rect.with_min_x(place.left()), line, colour);
        if kit.shows_focus(ui, &response) {
            focus::paint_ring(ui, kit, rect);
        }
        response
    }

    fn expose(&self, ui: &Ui, id: Id, response: &Response) {
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.name));
        let toggled = match self.state {
            TrackPower::On => Some(Toggled::True),
            TrackPower::Off | TrackPower::SwitchingOn => Some(Toggled::False),
            TrackPower::PartlyOn => Some(Toggled::Mixed),
            TrackPower::Unknown => None,
        };
        ui.accesskit_node_builder(id, |node| {
            node.set_description(self.labels.of(self.state));
            if let Some(toggled) = toggled {
                node.set_toggled(toggled);
            }
        });
    }
}

#[cfg(test)]
mod tests;

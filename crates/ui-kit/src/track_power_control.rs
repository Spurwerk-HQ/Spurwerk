// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The control that shows and switches the track power (design system 16 §4).

use std::sync::Arc;

use eframe::egui::Galley;
use eframe::egui::Id;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::safety_row::Insets;
use crate::safety_symbol::SafetySymbol;
use crate::text;

/// What the control says about the track power.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PowerState {
    /// No track has power.
    Off,
    /// Every track has power.
    On,
    /// The command stations have to confirm that it is on.
    SwitchingOn,
    /// The command stations have to confirm that it is off.
    SwitchingOff,
    /// Some track has power.
    PartlyOn,
    /// Nothing reports it.
    Unknown,
}

impl PowerState {
    /// Every state.
    pub const ALL: [Self; 6] = [
        Self::Off,
        Self::On,
        Self::SwitchingOn,
        Self::SwitchingOff,
        Self::PartlyOn,
        Self::Unknown,
    ];

    const fn has_warning(self) -> bool {
        matches!(self, Self::Off | Self::PartlyOn | Self::Unknown)
    }

    /// What is reported, not what was asked for.
    const fn toggled(self) -> Toggled {
        match self {
            Self::Off | Self::SwitchingOn => Toggled::False,
            Self::On | Self::SwitchingOff => Toggled::True,
            Self::PartlyOn | Self::Unknown => Toggled::Mixed,
        }
    }
}

/// How urgently assistive technology reads a new state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Urgency {
    /// After what it is reading.
    #[default]
    Polite,
    /// At once.
    Assertive,
}

/// The labels of one state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerLabel {
    /// The whole label.
    pub full: String,
    /// Its state word, for a window without room for the whole one.
    pub short: String,
    /// The shortest state word for the largest system text in a narrow window.
    pub compact: String,
}

/// Shows the track power and answers when the user wants to switch it.
#[derive(Clone, Copy, Debug)]
#[must_use = "a control does nothing until it is shown"]
pub struct TrackPowerControl<'a> {
    name: &'a str,
    state: PowerState,
    urgency: Urgency,
}

impl<'a> TrackPowerControl<'a> {
    /// The control called `name` in `state`.
    pub const fn new(name: &'a str, state: PowerState) -> Self {
        Self {
            name,
            state,
            urgency: Urgency::Polite,
        }
    }

    /// Sets how urgently the state is read when it changes.
    pub const fn urgency(mut self, urgency: Urgency) -> Self {
        self.urgency = urgency;
        self
    }

    /// The width of the control with its most compact labels, at most that of `ui`.
    #[must_use]
    pub fn least_width(ui: &Ui, kit: &Kit, label: impl Fn(PowerState) -> PowerLabel) -> f32 {
        let labels = PowerState::ALL.map(label);
        compact_width(ui, kit, &labels).min(ui.available_width())
    }

    /// Adds the control to `ui`, at most `max_width` wide, with the longest labels that fit into it;
    /// the response tells when it was activated.
    pub fn show(
        self,
        ui: &mut Ui,
        kit: &Kit,
        max_width: f32,
        label: impl Fn(PowerState) -> PowerLabel,
    ) -> Response {
        let labels = PowerState::ALL.map(&label);
        let present = label(self.state);
        let line = |text, room| text::line(ui, text, kit.font(TextToken::Safety), room);
        let (width, shown, insets) = if let Some(full) =
            fitting_width(ui, kit, &labels, max_width, |label| &label.full)
        {
            let shown = line(&present.full, f32::INFINITY);
            (full, shown, Insets::regular(kit))
        } else if let Some(short) = fitting_width(ui, kit, &labels, max_width, |label| &label.short)
        {
            let shown = line(&present.short, f32::INFINITY);
            (short, shown, Insets::regular(kit))
        } else {
            let width = compact_width(ui, kit, &labels);
            let room = if width > max_width {
                max_width - beside_compact_label(kit, self.state)
            } else {
                f32::INFINITY
            };
            let shown = line(&present.compact, room);
            (width.min(max_width), shown, Insets::compact(kit))
        };

        let height = kit.length(LengthToken::SizeSafetyMin);
        let (_, rect) = ui.allocate_space(vec2(width, height));
        let id = ui.make_persistent_id("track-power");
        let response = ui.interact(rect, id, Sense::click());
        if response.clicked() {
            response.request_focus();
            keys::take_activation(ui);
        }
        self.expose(ui, &response, &present.full);
        self.paint(ui, kit, &response, shown, insets);
        response
    }

    fn expose(&self, ui: &Ui, response: &Response, state: &str) {
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.name));
        ui.accesskit_node_builder(response.id, |node| node.set_toggled(self.state.toggled()));
        let live = match self.urgency {
            Urgency::Polite => Live::Polite,
            Urgency::Assertive => Live::Assertive,
        };
        expose_state(ui, response.id.with("state"), response.rect, state, live);
    }

    fn paint(&self, ui: &Ui, kit: &Kit, response: &Response, label: Arc<Galley>, insets: Insets) {
        let fill = if response.is_pointer_button_down_on() && response.contains_pointer() {
            ColourToken::TrackPowerFillPressed
        } else if response.hovered() {
            ColourToken::TrackPowerFillHover
        } else {
            ColourToken::TrackPowerFillRest
        };
        ui.painter().rect(
            response.rect,
            kit.radius(LengthToken::RadiusControl),
            kit.colour(fill),
            kit.stroke(
                LengthToken::StrokeControl,
                ColourToken::TrackPowerBorderRest,
            ),
            StrokeKind::Inside,
        );

        let inside = response.rect.shrink2(vec2(insets.padding, 0.0));
        let warning = ColourToken::TrackPowerSymbolOff;
        let text = ColourToken::TrackPowerLabelRest;
        let power = if self.state == PowerState::Off {
            warning
        } else {
            ColourToken::TrackPowerSymbolOn
        };
        let half = kit.length(LengthToken::SizeIcon) / 2.0;
        paint_symbol(ui, kit, SafetySymbol::Power, inside, half, power);
        let step = 2.0 * half + insets.gap;
        let at_label = inside.with_min_x(inside.left() + step);
        text::paint_line(ui, at_label, label, kit.colour(text));
        if self.state.has_warning() {
            let at_end = inside.width() - half;
            paint_symbol(ui, kit, SafetySymbol::Warning, inside, at_end, warning);
        }
        if response.has_focus() && focus::is_visible(ui) {
            focus::paint_ring(ui, kit, response.rect);
        }
    }
}

/// Draws `symbol` with its middle `offset` after the leading edge of `inside`.
fn paint_symbol(
    ui: &Ui,
    kit: &Kit,
    symbol: SafetySymbol,
    inside: Rect,
    offset: f32,
    colour: ColourToken,
) {
    let centre = inside.left_center() + vec2(offset, 0.0);
    let side = kit.length(LengthToken::SizeIcon);
    let place = Rect::from_center_size(centre, vec2(side, side));
    kit.paint_symbol(ui.painter(), place, colour, |painter, ink| {
        symbol.paint(painter, kit, centre, LengthToken::SizeIcon, ink);
    });
}

/// The common width with both symbols, if every state fits.
fn fitting_width(
    ui: &Ui,
    kit: &Kit,
    labels: &[PowerLabel],
    limit: f32,
    text_of: impl Fn(&PowerLabel) -> &str,
) -> Option<f32> {
    let insets = Insets::regular(kit);
    let symbol = kit.length(LengthToken::SizeIcon) + insets.gap;
    let font = kit.font(TextToken::Safety);
    let widths = labels.iter().map(|label| {
        text::line(ui, text_of(label), font.clone(), f32::INFINITY)
            .size()
            .x
    });
    let width = widths.fold(0.0, f32::max) + 2.0 * (symbol + insets.padding);
    (width <= limit).then_some(width)
}

/// What a compact control takes beside its label, with room for a warning only where it is present.
fn beside_compact_label(kit: &Kit, state: PowerState) -> f32 {
    let insets = Insets::compact(kit);
    let symbol = kit.length(LengthToken::SizeIcon) + insets.gap;
    let symbols = if state.has_warning() {
        2.0 * symbol
    } else {
        symbol
    };
    symbols + 2.0 * insets.padding
}

/// The width of the widest compact state.
fn compact_width(ui: &Ui, kit: &Kit, labels: &[PowerLabel]) -> f32 {
    let font = kit.font(TextToken::Safety);
    let widths = PowerState::ALL
        .into_iter()
        .zip(labels)
        .map(|(state, label)| {
            let line = text::line(ui, &label.compact, font.clone(), f32::INFINITY);
            line.size().x + beside_compact_label(kit, state)
        });
    widths.fold(kit.length(LengthToken::SizeTouchTarget), f32::max)
}

/// Tells assistive technology `text` as a label of its own that is read when it changes.
pub(crate) fn expose_state(ui: &Ui, id: Id, rect: Rect, text: &str, live: Live) {
    ui.accesskit_node_builder(id, |node| {
        node.set_role(Role::Label);
        node.set_value(text);
        node.set_live(live);
        node.set_bounds(accesskit::Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}

#[cfg(test)]
mod tests;

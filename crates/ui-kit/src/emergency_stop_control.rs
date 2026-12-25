// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The control that triggers the emergency stop (design system 16 §3).

use eframe::egui::Id;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::safety_symbol::SafetySymbol;
use crate::text;

/// How many times wider than high the control is at least.
const LEAST_PROPORTION: f32 = 3.0;

/// How much thicker the line of the triggered control is than the one under the pointer.
const TRIGGERED_PROPORTION: f32 = 3.0;

/// Whether the layout is stopped.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StopState {
    /// Nothing has triggered the emergency stop.
    #[default]
    Ready,
    /// The emergency stop is active until the user releases it.
    Triggered,
}

/// Triggers the emergency stop as soon as it is pressed; it can always be operated.
#[derive(Clone, Copy, Debug)]
#[must_use = "a control does nothing until it is shown"]
pub struct EmergencyStopControl<'a> {
    ready: &'a str,
    triggered: &'a str,
    shortcut: &'a str,
    state: StopState,
}

impl<'a> EmergencyStopControl<'a> {
    /// The control with its label for each state and the keys that trigger the stop from anywhere.
    pub const fn new(ready: &'a str, triggered: &'a str, shortcut: &'a str) -> Self {
        Self {
            ready,
            triggered,
            shortcut,
            state: StopState::Ready,
        }
    }

    /// Sets whether the layout is stopped.
    pub const fn state(mut self, state: StopState) -> Self {
        self.state = state;
        self
    }

    /// The width of the control, which is the same in both states.
    #[must_use]
    pub fn width(&self, ui: &Ui, kit: &Kit) -> f32 {
        let font = kit.font(TextToken::Safety);
        let width = |label| text::line(ui, label, font.clone(), f32::INFINITY).size().x;
        let label = width(self.ready).max(width(self.triggered));
        let symbol = kit.length(LengthToken::SizeIconLarge) + kit.length(LengthToken::Space2);
        let content = symbol + label + 2.0 * kit.length(LengthToken::Space3);
        content.max(LEAST_PROPORTION * kit.length(LengthToken::SizeSafetyMin))
    }

    /// Adds the control to `ui` and returns whether the user triggers the stop.
    ///
    /// The pointer triggers it on press, the keyboard on key down.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> bool {
        let size = vec2(self.width(ui, kit), kit.length(LengthToken::SizeSafetyMin));
        let (_, rect) = ui.allocate_space(size);
        let response = ui.interact(rect, id(ui), Sense::click());
        let is_pressed =
            response.is_pointer_button_down_on() && ui.input(|input| input.pointer.any_pressed());
        let is_released = ui.input(|input| input.pointer.any_released());
        let is_activated = response.clicked() && !is_released;
        if is_pressed || is_activated {
            response.request_focus();
            keys::take_activation(ui);
        }

        let label = match self.state {
            StopState::Ready => self.ready,
            StopState::Triggered => self.triggered,
        };
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, label));
        ui.accesskit_node_builder(response.id, |node| {
            node.set_keyboard_shortcut(self.shortcut);
        });
        self.paint(ui, kit, &response, label);
        is_pressed || is_activated
    }

    fn paint(&self, ui: &Ui, kit: &Kit, response: &Response, label: &str) {
        let rect = response.rect;
        let painter = ui.painter();
        let radius = kit.radius(LengthToken::RadiusControl);
        let content = kit.colour(ColourToken::SafetyStopOnFill);
        painter.rect_filled(rect, radius, kit.colour(ColourToken::SafetyStopFill));
        let line = kit.length(LengthToken::StrokeControl);
        let outline = match self.state {
            StopState::Triggered => TRIGGERED_PROPORTION * line,
            StopState::Ready if response.hovered() => line,
            StopState::Ready => 0.0,
        };
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(outline, content),
            StrokeKind::Inside,
        );

        let inside = rect.shrink2(vec2(kit.length(LengthToken::Space3), 0.0));
        let symbol = LengthToken::SizeIconLarge;
        let centre = inside.left_center() + vec2(kit.length(symbol) / 2.0, 0.0);
        SafetySymbol::Stop.paint(painter, kit, centre, symbol, content);
        let step = kit.length(symbol) + kit.length(LengthToken::Space2);
        let line = text::line(ui, label, kit.font(TextToken::Safety), f32::INFINITY);
        text::paint_line(ui, inside.with_min_x(inside.left() + step), line, content);
        if response.has_focus() && focus::is_visible(ui) {
            focus::paint_ring(ui, kit, rect);
        }
    }
}

/// The control of the window that `ui` belongs to.
pub(crate) fn id(ui: &Ui) -> Id {
    Id::unique(("emergency-stop", ui.viewport_id()))
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::dialog::Dialog;
    use crate::platform::Platform;
    use crate::safety_row::SafetyPlaces;
    use crate::safety_row::show_safety_row;
    use crate::test_kit::harness;

    fn open(state: StopState) -> Harness<'static, usize> {
        harness(Platform::Windows, 0, move |ui, kit, triggers| {
            show_safety_row(ui, kit, SafetyPlaces::Beside, |ui| {
                let control = EmergencyStopControl::new("Stop", "Stop active", "Shift+Esc");
                *triggers += usize::from(control.state(state).show(ui, kit));
            });
            let _outcome = Dialog::<()>::new("dialog", "Question", "Cancel").show(ui, kit, |_| {});
        })
    }

    #[test]
    fn triggers_on_press_and_not_again_on_release_above_a_dialog() {
        let mut harness = open(StopState::Ready);
        harness.run();
        let place = harness.get_by_label("Stop").rect().center();
        harness.hover_at(place);
        harness.run();
        harness.drag_at(place);
        harness.run();
        assert_eq!(*harness.state(), 1);
        harness.drop_at(place);
        harness.run();
        assert_eq!(*harness.state(), 1);
    }

    #[test]
    fn answers_the_keyboard_and_assistive_technology_in_both_states() {
        for (state, label) in [
            (StopState::Ready, "Stop"),
            (StopState::Triggered, "Stop active"),
        ] {
            let mut harness = open(state);
            harness.run();
            let control = harness.get_by_role_and_label(Role::Button, label);
            let node = control.accesskit_node();
            assert_eq!(node.data().keyboard_shortcut(), Some("Shift+Esc"));
            control.focus();
            harness.run();
            for key in [Key::Space, Key::Enter] {
                harness.key_press(key);
                harness.run();
            }
            harness.get_by_label(label).click_accesskit();
            harness.run();
            assert_eq!(*harness.state(), 3, "{state:?}");
        }
    }

    #[test]
    fn keeps_its_size_in_both_states() {
        let size = |state, label| open(state).get_by_label(label).rect().size();
        let ready = size(StopState::Ready, "Stop");
        assert_eq!(ready, size(StopState::Triggered, "Stop active"));
        assert!(ready.y >= 48.0 && ready.x >= 144.0, "{ready}");
    }
}

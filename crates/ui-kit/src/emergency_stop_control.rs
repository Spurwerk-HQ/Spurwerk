// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The control that triggers the emergency stop (design system 16 §3).

use eframe::egui::Event;
use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::PointerButton;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::TouchPhase;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Action;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::safety_row::Insets;
use crate::safety_row::safety_gap;
use crate::safety_symbol::SafetySymbol;
use crate::text;

/// Minimum width in safety heights, or in touch targets for the compact label.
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
    short: Option<&'a str>,
    state: StopState,
    most_width: f32,
}

impl<'a> EmergencyStopControl<'a> {
    /// The control with its label for each state and the keys that trigger the stop from anywhere.
    pub const fn new(ready: &'a str, triggered: &'a str, shortcut: &'a str) -> Self {
        Self {
            ready,
            triggered,
            shortcut,
            short: None,
            state: StopState::Ready,
            most_width: f32::INFINITY,
        }
    }

    /// Sets whether the layout is stopped.
    pub const fn state(mut self, state: StopState) -> Self {
        self.state = state;
        self
    }

    /// Supplies a compact visible label. The accessible name always includes the full state.
    pub const fn short_label(mut self, short: &'a str) -> Self {
        self.short = Some(short);
        self
    }

    /// Keeps the full label where it fits beside the smallest track-power control, and the control
    /// within `ui`, however long its label is.
    pub fn fit(self, ui: &Ui, kit: &Kit, power_width: f32) -> Self {
        let fitting = Self {
            most_width: ui.available_width(),
            ..self
        };
        let full = Self {
            short: None,
            ..fitting
        };
        let reserved = if power_width > 0.0 {
            power_width + safety_gap(kit)
        } else {
            0.0
        };
        if full.natural_width(ui, kit) + reserved <= ui.available_width() {
            full
        } else {
            fitting
        }
    }

    fn insets(&self, kit: &Kit) -> Insets {
        if self.short.is_some() {
            Insets::compact(kit)
        } else {
            Insets::regular(kit)
        }
    }

    /// The width of the control, which is the same in both states.
    #[must_use]
    pub fn width(&self, ui: &Ui, kit: &Kit) -> f32 {
        self.natural_width(ui, kit).min(self.most_width)
    }

    /// The width that shows the label whole.
    fn natural_width(&self, ui: &Ui, kit: &Kit) -> f32 {
        let font = kit.font(TextToken::Safety);
        let width = |label| text::line(ui, label, font.clone(), f32::INFINITY).size().x;
        let (label, minimum) = match self.short {
            Some(short) => (width(short), LengthToken::SizeTouchTarget),
            None => (
                width(self.ready).max(width(self.triggered)),
                LengthToken::SizeSafetyMin,
            ),
        };
        let insets = self.insets(kit);
        let symbol = kit.length(LengthToken::SizeIconLarge) + insets.gap;
        let content = symbol + label + 2.0 * insets.padding;
        content.max(LEAST_PROPORTION * kit.length(minimum))
    }

    /// Adds the control to `ui` and returns whether the user triggers the stop.
    ///
    /// The pointer triggers it on press, the keyboard on key down.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> bool {
        let size = vec2(self.width(ui, kit), kit.length(LengthToken::SizeSafetyMin));
        let (_, rect) = ui.allocate_space(size);
        let response = ui.interact(rect, id(ui), Sense::click());
        let is_pressed = is_pressed_in(ui, rect);
        let is_activated = is_activated(ui, &response);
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
        self.paint(ui, kit, &response, self.short.unwrap_or(label));
        is_pressed || is_activated
    }

    fn paint(&self, ui: &Ui, kit: &Kit, response: &Response, label: &str) {
        let rect = response.rect;
        let painter = ui.painter();
        let radius = kit.radius(LengthToken::RadiusControl);
        let content = kit.colour(ColourToken::SafetyStopOnFill);
        let fill = kit.paint_stop_fill(painter, rect);
        let line = kit.length(LengthToken::StrokeControl);
        let outline = match self.state {
            StopState::Triggered => TRIGGERED_PROPORTION * line,
            StopState::Ready if response.hovered() => line,
            StopState::Ready => 0.0,
        };
        painter.rect_stroke(
            fill,
            radius,
            Stroke::new(outline, content),
            StrokeKind::Inside,
        );

        let insets = self.insets(kit);
        let inside = rect.shrink2(vec2(insets.padding, 0.0));
        let symbol = LengthToken::SizeIconLarge;
        let centre = inside.left_center() + vec2(kit.length(symbol) / 2.0, 0.0);
        SafetySymbol::Stop.paint(painter, kit, centre, symbol, content);
        let step = kit.length(symbol) + insets.gap;
        let is_cut = self.natural_width(ui, kit) > self.most_width;
        let place = inside.with_min_x(inside.left() + step);
        let most_width = if is_cut { place.width() } else { f32::INFINITY };
        let line = text::line(ui, label, kit.font(TextToken::Safety), most_width);
        text::paint_line(ui, place, line, content);
        if response.has_focus() && focus::is_visible(ui) {
            focus::paint_ring(ui, kit, rect);
        }
    }
}

/// Whether a pointer or a finger went down inside `rect` since the last frame, wherever it is now.
/// Nothing is ever drawn above the control.
fn is_pressed_in(ui: &Ui, rect: Rect) -> bool {
    let rect = rect.intersect(ui.clip_rect());
    let is_press = |event: &Event| {
        matches!(event, Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, .. }
            | Event::Touch { pos, phase: TouchPhase::Start, .. } if rect.contains(*pos))
    };
    ui.input(|input| input.events.iter().any(is_press))
}

/// Whether the keyboard or assistive technology activates the control. The click of a pointer is not
/// meant: its press has triggered the stop already.
fn is_activated(ui: &Ui, response: &Response) -> bool {
    let has_focus = response.has_focus();
    ui.input(|input| {
        has_focus && (input.key_pressed(Key::Space) || input.key_pressed(Key::Enter))
            || input.has_accesskit_action_request(response.id, Action::Click)
    })
}

/// The control of the window that `ui` belongs to.
pub(crate) fn id(ui: &Ui) -> Id {
    Id::unique(("emergency-stop", ui.viewport_id()))
}

#[cfg(test)]
mod tests {
    use eframe::egui::Modifiers;
    use eframe::egui::TouchDeviceId;
    use eframe::egui::TouchId;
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
    fn triggers_when_the_press_and_the_release_come_in_one_frame() {
        let mut harness = open(StopState::Ready);
        harness.run();
        let pos = harness.get_by_label("Stop").rect().center();
        for pressed in [true, false] {
            harness.input_mut().events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        harness.input_mut().events.push(Event::PointerGone);
        harness.step();
        assert_eq!(*harness.state(), 1);
    }

    #[test]
    fn triggers_for_every_finger_and_not_beside_the_control() {
        let mut harness = open(StopState::Ready);
        harness.run();
        let rect = harness.get_by_label("Stop").rect();
        let below = rect.center_bottom() + vec2(0.0, rect.height());
        for (pos, expected) in [(below, 0), (rect.center(), 1)] {
            harness.input_mut().events.push(Event::Touch {
                device_id: TouchDeviceId(0),
                id: TouchId(2),
                phase: TouchPhase::Start,
                pos,
                force: None,
            });
            harness.step();
            assert_eq!(*harness.state(), expected);
        }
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
    fn answers_the_keyboard_and_assistive_technology_beside_every_pointer_button() {
        for button in [PointerButton::Secondary, PointerButton::Primary] {
            let mut harness = open(StopState::Ready);
            harness.run();
            harness.get_by_label("Stop").focus();
            harness.run();
            let release = Event::PointerButton {
                pos: harness.get_by_label("Stop").rect().center(),
                button,
                pressed: false,
                modifiers: Modifiers::NONE,
            };
            harness.key_press(Key::Enter);
            harness.input_mut().events.push(release.clone());
            harness.run();
            assert_eq!(*harness.state(), 1, "{button:?}");
            harness.get_by_label("Stop").click_accesskit();
            harness.input_mut().events.push(release);
            harness.run();
            assert_eq!(*harness.state(), 2, "{button:?}");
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

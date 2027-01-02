// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The toggle button (design system 10 §2).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use spwk_ports_platform::api::Marked;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::button;
use crate::button::Button;
use crate::button::Condition;
use crate::button::Face;
use crate::kit::Kit;

/// Switches one thing on or off, with effect at once.
#[derive(Clone, Copy, Debug)]
#[must_use = "a toggle button does nothing until it is shown"]
pub struct ToggleButton<'a> {
    key: IdSalt,
    label: &'a str,
}

impl<'a> ToggleButton<'a> {
    /// A button with a key that is unique among the elements beside it and the same in every
    /// frame; the label stays the same in both states.
    pub fn new(key: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
        }
    }

    /// Measures the natural width for the function row.
    pub(crate) fn width(self, ui: &Ui, kit: &Kit) -> f32 {
        if button::action_view(kit).is_some() {
            let id = ui.make_persistent_id(self.key);
            flieder_egui::Action::toggle(id, self.label, false).width(ui)
        } else {
            Button::new(self.key, self.label).width(ui, kit)
        }
    }

    /// Adds the button to `ui` in this state and returns the other state once the user chooses it.
    pub fn show(self, ui: &mut Ui, kit: &Kit, state: Marked) -> Option<Marked> {
        let id = ui.make_persistent_id(self.key);
        let (toggled, other) = match state {
            Marked::Yes => (Toggled::True, Marked::No),
            Marked::No => (Toggled::False, Marked::Yes),
        };
        if button::action_view(kit).is_some() {
            let response = ui.add(flieder_egui::Action::toggle(
                id,
                self.label,
                state == Marked::Yes,
            ));
            button::activate(ui, &response);
            return response.clicked().then_some(other);
        }
        let (response, label) = button::place(ui, kit, id, self.label);
        response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), self.label));
        ui.accesskit_node_builder(id, |node| node.set_toggled(toggled));

        let condition = Condition::of(kit, &response);
        let face = match (state, condition) {
            (Marked::No, _) | (Marked::Yes, Condition::Disabled) => {
                Button::new(self.key, self.label).face(condition)
            }
            (Marked::Yes, Condition::Rest) => Face {
                fill: ColourToken::ToggleFillOn,
                border: ColourToken::ToggleBorderOn,
                content: ColourToken::ToggleLabelOn,
            },
            (Marked::Yes, Condition::Hover | Condition::Pressed) => Face {
                fill: ColourToken::ToggleFillOn,
                border: ColourToken::ToggleLabelOn,
                content: ColourToken::ToggleLabelOn,
            },
        };
        button::paint(ui, kit, &response, label, face);
        if state == Marked::Yes {
            let mut bar = response.rect;
            bar.min.y = bar.max.y - kit.length(LengthToken::StrokeSelectionIndicator);
            ui.painter().rect_filled(bar, 0.0, kit.colour(face.border));
        }
        response.clicked().then_some(other)
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::test_kit;
    use crate::test_kit::PLATFORMS;

    fn toggled(harness: &Harness<'_, Marked>) -> Option<Toggled> {
        let node = harness.get_by_role_and_label(Role::Button, "Light");
        node.accesskit_node().toggled()
    }

    #[test]
    fn the_keyboard_and_a_click_switch_it_under_the_same_name() {
        for platform in PLATFORMS {
            let mut harness = test_kit::harness(platform, Marked::No, |ui, kit, state| {
                let button = ToggleButton::new("light", "Light");
                *state = button.show(ui, kit, *state).unwrap_or(*state);
            });
            assert_eq!(toggled(&harness), Some(Toggled::False));
            harness.key_press(Key::Tab);
            harness.run();
            for (key, state) in [(Key::Space, Toggled::True), (Key::Enter, Toggled::False)] {
                harness.key_press(key);
                harness.run();
                assert_eq!(toggled(&harness), Some(state));
            }
            harness.get_by_label("Light").click();
            harness.run();
            assert_eq!(toggled(&harness), Some(Toggled::True));
        }
    }
}

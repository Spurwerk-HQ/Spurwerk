// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The check box (design system 11 §3).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use eframe::egui::accesskit::Toggled;
use flieder_egui::inputs::Setting;
use spwk_ports_platform::api::Marked;

use crate::kit::Kit;

/// An option that is on or off.
#[derive(Clone, Copy, Debug)]
#[must_use = "a check box does nothing until it is shown"]
pub struct CheckBox<'a> {
    key: IdSalt,
    label: &'a str,
    hint: Option<&'a str>,
}

/// What a check box shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckState {
    /// On.
    Checked,
    /// Off.
    Unchecked,
    /// On for some of what it stands for and off for the rest.
    Mixed,
}

impl From<Marked> for CheckState {
    fn from(marked: Marked) -> Self {
        match marked {
            Marked::Yes => Self::Checked,
            Marked::No => Self::Unchecked,
        }
    }
}

impl<'a> CheckBox<'a> {
    /// A box with a key that is unique among the elements beside it and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            hint: None,
        }
    }

    /// Sets a text below the box that describes it.
    pub const fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Adds the box to `ui` in this state and returns the other state once the user chooses
    /// it. A mixed box becomes checked.
    pub fn show(self, ui: &mut Ui, kit: &Kit, state: impl Into<CheckState>) -> Option<Marked> {
        let state = state.into();
        let toggled = match state {
            CheckState::Checked => Toggled::True,
            CheckState::Unchecked => Toggled::False,
            CheckState::Mixed => Toggled::Mixed,
        };
        kit.input(ui, |ui| {
            let id = ui.make_persistent_id(self.key);
            let change = Setting::new(id, self.label)
                .with_hint(self.hint)
                .check_response(ui, toggled);
            if change.inner.is_some() {
                crate::focus::leave_other_field(ui, &change.response);
            }
            crate::focus::reveal_input(ui, &change.response);
            change
                .inner
                .map(|enabled| if enabled { Marked::Yes } else { Marked::No })
        })
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use eframe::egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::test_kit;
    use crate::test_kit::PLATFORMS;

    fn harness(platform: crate::platform::Platform) -> Harness<'static, Marked> {
        test_kit::harness(platform, Marked::No, |ui, kit, marked| {
            let field = CheckBox::new("grid", "Show grid").hint("Lines on the plan");
            if let Some(chosen) = field.show(ui, kit, *marked) {
                *marked = chosen;
            }
        })
    }

    fn toggled(harness: &Harness<'_, Marked>) -> Option<Toggled> {
        let node = harness.get_by_role_and_label(Role::CheckBox, "Show grid");
        node.accesskit_node().toggled()
    }

    #[test]
    fn space_and_a_click_on_the_label_toggle() {
        for platform in PLATFORMS {
            let mut harness = harness(platform);
            assert_eq!(toggled(&harness), Some(Toggled::False));
            harness.key_press(Key::Tab);
            harness.run();
            assert_eq!(test_kit::focused(&harness).as_deref(), Some("Show grid"));
            harness.key_press(Key::Space);
            harness.run();
            assert_eq!(toggled(&harness), Some(Toggled::True));
            harness.get_by_label("Show grid").click();
            harness.run();
            assert_eq!(toggled(&harness), Some(Toggled::False));
        }
    }

    #[test]
    fn the_hint_describes_the_box() {
        let mut harness = harness(PLATFORMS[0]);
        harness.run();
        let node = harness.get_by_role_and_label(Role::CheckBox, "Show grid");
        let description = node.accesskit_node().description();
        assert_eq!(description.as_deref(), Some("Lines on the plan"));
    }
}

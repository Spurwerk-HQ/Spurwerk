// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The switch (design system 11 §12).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::inputs::Setting;
use spwk_ports_platform::api::Marked;

use crate::kit::Kit;

/// A setting that is on or off and takes effect at once.
#[derive(Clone, Copy, Debug)]
#[must_use = "a switch does nothing until it is shown"]
pub struct Switch<'a> {
    key: IdSalt,
    label: &'a str,
    hint: Option<&'a str>,
}

impl<'a> Switch<'a> {
    /// A switch with a key that is unique among the elements beside it and the same in every
    /// frame. The label says what is so while it is on.
    pub fn new(key: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            hint: None,
        }
    }

    /// Sets a text below the switch that describes it.
    pub const fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Adds the switch to `ui` and returns the other state once the user chooses it.
    pub fn show(self, ui: &mut Ui, kit: &Kit, marked: Marked) -> Option<Marked> {
        kit.input(ui, |ui| {
            let id = ui.make_persistent_id(self.key);
            let change = Setting::new(id, self.label)
                .with_hint(self.hint)
                .switch_response(ui, marked == Marked::Yes);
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
    use eframe::egui::accesskit::Toggled;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::test_kit;
    use crate::test_kit::PLATFORMS;

    #[test]
    fn space_and_a_click_on_the_label_switch() {
        for platform in PLATFORMS {
            let mut harness = test_kit::harness(platform, Marked::No, |ui, kit, marked| {
                let switch = Switch::new("motion", "Reduce motion").hint("Nothing slides");
                if let Some(chosen) = switch.show(ui, kit, *marked) {
                    *marked = chosen;
                }
            });
            harness.key_press(Key::Tab);
            harness.run();
            harness.key_press(Key::Space);
            harness.run();
            assert_eq!(*harness.state(), Marked::Yes);
            let node = harness.get_by_role_and_label(Role::Switch, "Reduce motion");
            assert_eq!(node.accesskit_node().toggled(), Some(Toggled::True));
            let description = node.accesskit_node().description();
            assert_eq!(description.as_deref(), Some("Nothing slides"));
            node.click();
            harness.run();
            assert_eq!(*harness.state(), Marked::No);
        }
    }
}

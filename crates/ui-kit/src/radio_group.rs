// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The radio group (design system 11 §4).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::inputs::Choice;
use flieder_egui::inputs::Choices;

use crate::kit::Kit;

/// One choice among a few options that are all visible.
#[derive(Clone, Copy, Debug)]
#[must_use = "a radio group does nothing until it is shown"]
pub struct RadioGroup<'a> {
    key: IdSalt,
    label: &'a str,
    options: &'a [&'a str],
    line: RadioLine,
}

/// How the options of a radio group stand to each other.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RadioLine {
    /// Below each other.
    #[default]
    Vertical,
    /// Beside each other, for two or three short options.
    Horizontal,
}

impl<'a> RadioGroup<'a> {
    /// A group with a key that is unique among the elements beside it and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, options: &'a [&'a str]) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            options,
            line: RadioLine::Vertical,
        }
    }

    /// Sets how the options stand to each other.
    pub const fn line(mut self, line: RadioLine) -> Self {
        self.line = line;
        self
    }

    /// Adds the group to `ui` with the option at `selected` as the chosen one and returns another
    /// one once the user chooses it.
    pub fn show(self, ui: &mut Ui, kit: &Kit, selected: usize) -> Option<usize> {
        kit.input(ui, |ui| {
            let items: Vec<_> = self
                .options
                .iter()
                .enumerate()
                .map(|(key, name)| Choice::new(key, name))
                .collect();
            let id = ui.make_persistent_id(self.key);
            let group = Choices::new(id, self.label, &items);
            match self.line {
                RadioLine::Vertical => group.radio(ui, selected),
                RadioLine::Horizontal => group.radio_wrapped(ui, selected),
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use eframe::egui::accesskit::Role;
    use eframe::egui::accesskit::Toggled;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit;

    const OPTIONS: [&str; 3] = ["Backwards", "Neutral", "Forwards"];

    fn harness(line: RadioLine) -> Harness<'static, usize> {
        radio_with(test_kit::kit(Platform::Windows), line)
    }

    fn radio_with(kit: Kit, line: RadioLine) -> Harness<'static, usize> {
        test_kit::harness_with(kit, 1, move |ui, kit, chosen| {
            let group = RadioGroup::new("direction", "Direction", &OPTIONS).line(line);
            *chosen = group.show(ui, kit, *chosen).unwrap_or(*chosen);
        })
    }

    #[test]
    fn tab_enters_at_the_chosen_option_and_arrows_choose_another() {
        for line in [RadioLine::Vertical, RadioLine::Horizontal] {
            let mut harness = harness(line);
            harness.key_press(Key::Tab);
            harness.run();
            assert_eq!(test_kit::focused(&harness).as_deref(), Some("Neutral"));
            for (key, chosen) in [
                (Key::ArrowDown, 2),
                (Key::ArrowRight, 0),
                (Key::ArrowUp, 2),
                (Key::ArrowLeft, 1),
            ] {
                harness.key_press(key);
                harness.run();
                assert_eq!(*harness.state(), chosen);
                assert_eq!(
                    test_kit::focused(&harness).as_deref(),
                    Some(OPTIONS[chosen])
                );
            }
        }
    }

    #[test]
    fn vertical_options_leave_the_touch_gap() {
        let harness = radio_with(test_kit::touch_kit(), RadioLine::Vertical);
        let rows = OPTIONS.map(|name| {
            harness
                .get_by_role_and_label(Role::RadioButton, name)
                .rect()
        });
        for [above, below] in rows.array_windows() {
            assert!(below.top() - above.bottom() >= flieder_egui::Density::Touch.gap());
        }
    }

    #[test]
    fn a_click_chooses_and_assistive_technology_hears_of_it() {
        let mut harness = harness(RadioLine::Vertical);
        harness.get_by_role_and_label(Role::RadioGroup, "Direction");
        harness.get_by_label("Forwards").click();
        harness.run();
        let states = OPTIONS.map(|name| {
            let node = harness.get_by_role_and_label(Role::RadioButton, name);
            node.accesskit_node().toggled()
        });
        let [off, on] = [Toggled::False, Toggled::True].map(Some);
        assert_eq!(states, [off, off, on]);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The pages of a dialog, listed beside them (design system 12 §2).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use flieder_egui::inputs::Choice;
use flieder_egui::inputs::Choices;
use spwk_theme::api::MIN_PAGE_WIDTH;

use crate::kit::Kit;

/// Switches between the pages of a dialog.
#[derive(Clone, Copy, Debug)]
#[must_use = "a list of pages does nothing until it is shown"]
pub struct PageList<'a> {
    key: IdSalt,
    label: &'a str,
    names: &'a [&'a str],
}

impl<'a> PageList<'a> {
    /// Pages called `names`, `label` as a whole, with a key that is unique among the elements
    /// beside them and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, names: &'a [&'a str]) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            names,
        }
    }

    /// Adds the list to `ui`, and beside it the selected page, which `page` draws.
    ///
    /// Where that is too narrow, a drop-down list above the page takes the place of the list.
    /// Returns the index of another page once the user selects it.
    pub fn show(
        self,
        ui: &mut Ui,
        _kit: &Kit,
        selected: usize,
        page: impl FnOnce(&mut Ui),
    ) -> Option<usize> {
        let items: Vec<_> = self
            .names
            .iter()
            .enumerate()
            .map(|(key, name)| Choice::new(key, name))
            .collect();
        let id = ui.make_persistent_id(self.key);
        let chosen =
            Choices::new(id, self.label, &items).pages(ui, selected, MIN_PAGE_WIDTH.get(), page);
        crate::focus::reveal_field(ui, id);
        chosen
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
    use crate::paragraph::Paragraph;
    use crate::platform::Platform;
    use crate::test_kit;

    const NAMES: [&str; 3] = ["General", "Appearance", "Shortcuts"];

    fn pages(width: f32) -> Harness<'static, usize> {
        test_kit::harness(Platform::Windows, 0, move |ui, kit, selected| {
            ui.set_max_width(width);
            let page = *selected;
            let list = PageList::new("pages", "Pages", &NAMES);
            let chosen = list.show(ui, kit, page, |ui| {
                Paragraph::new("text", &format!("Page {page}")).show(ui, kit);
            });
            *selected = chosen.unwrap_or(page);
        })
    }

    #[test]
    fn the_arrows_walk_through_the_list() {
        let mut harness = pages(480.0);
        harness.key_press(Key::Tab);
        harness.run();
        let steps = [
            (Key::ArrowDown, 1),
            (Key::ArrowDown, 2),
            (Key::ArrowDown, 0),
            (Key::ArrowUp, 2),
            (Key::Home, 0),
            (Key::End, 2),
        ];
        for (key, page) in steps {
            harness.key_press(key);
            harness.run();
            assert_eq!(*harness.state(), page);
        }
        let tab = harness.get_by_role_and_label(Role::Tab, "Shortcuts");
        assert_eq!(tab.accesskit_node().is_selected(), Some(true));
        let panel = harness.get_by_role(Role::TabPanel);
        assert_eq!(panel.accesskit_node().label().as_deref(), Some("Shortcuts"));
        assert!(panel.rect().left() > tab.rect().right());
    }

    #[test]
    fn a_narrow_place_gets_a_drop_down_list() {
        let mut harness = pages(300.0);
        assert!(harness.query_by_role(Role::TabList).is_none());
        harness.key_press(Key::Tab);
        harness.run();
        assert_eq!(test_kit::focused(&harness).as_deref(), Some("Pages"));
        for key in [Key::Space, Key::ArrowDown, Key::Enter] {
            harness.key_press(key);
            harness.run();
        }
        assert_eq!(*harness.state(), 1);
    }
}

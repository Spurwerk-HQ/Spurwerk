// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The pages of a dialog, listed beside them (design system 12 §2).

use eframe::egui::AsIdSalt;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Rect;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MIN_PAGE_WIDTH;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::drop_down::DropDown;
use crate::kit::Kit;
use crate::tab_strip::StripLine;
use crate::tab_strip::Tab;
use crate::tab_strip::TabPointer;
use crate::tab_strip::TabStrip;
use crate::text;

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
        kit: &Kit,
        selected: usize,
        page: impl FnOnce(&mut Ui),
    ) -> Option<usize> {
        let id = ui.make_persistent_id(self.key);
        let labels = self.names.iter().map(|name| {
            let font = ControlLayout::new(ui, ControlRole::TextSegment).font;
            text::line(ui, name, font, f32::INFINITY).size().x
        });
        let list = labels.fold(0.0, f32::max) + 2.0 * kit.length(LengthToken::Space3);
        let gap = kit.length(LengthToken::Space6);
        let rest = ui.available_width() - list - gap;
        if rest < MIN_PAGE_WIDTH.get() * kit.text_growth() {
            let field = DropDown::new(self.key, self.label, self.names);
            let chosen = field.show(ui, kit, selected);
            self.page(ui, id, selected, page);
            return chosen;
        }

        let place = ui.available_rect_before_wrap();
        let chosen = self.list(ui, kit, (id, list), selected);
        let beside = Rect::from_min_size(
            place.min + vec2(list + gap, 0.0),
            vec2(rest, place.height()),
        );
        ui.scope_builder(UiBuilder::new().max_rect(beside), |ui| {
            self.page(ui, id, selected, page);
        });
        chosen
    }

    /// Draws the list, which stays in sight while the page scrolls.
    fn list(
        self,
        ui: &mut Ui,
        kit: &Kit,
        (id, width): (Id, f32),
        selected: usize,
    ) -> Option<usize> {
        let names = self.names.iter().enumerate();
        let tabs: Vec<_> = names
            .map(|(index, name)| Tab {
                id: id.with(index),
                name,
            })
            .collect();
        let strip = TabStrip {
            id,
            label: self.label,
            tabs: &tabs,
            selected_style: TextToken::Body,
            pointer: TabPointer::Click,
            line: StripLine::Column(width),
        };
        let mut place = ui.available_rect_before_wrap();
        place.min.y = place.min.y.max(ui.clip_rect().min.y);
        let builder = UiBuilder::new().max_rect(place);
        let input = ui.scope_builder(builder, |ui| strip.show(ui, kit, selected));
        let selection = input.inner.clicked.unwrap_or(input.inner.current);
        (selection != selected).then_some(selection)
    }

    fn page(self, ui: &mut Ui, id: Id, selected: usize, page: impl FnOnce(&mut Ui)) {
        let place = Container {
            id: id.with(("page", selected)),
            role: Role::TabPanel,
            name: self.names.get(selected).copied().unwrap_or_default(),
        };
        place.show(ui, page);
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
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

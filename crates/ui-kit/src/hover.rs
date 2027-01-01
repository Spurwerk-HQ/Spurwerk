// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The outline of what is under the pointer, for themes whose fills do not show it (design system
//! 03 §3).

use eframe::egui::CornerRadius;
use eframe::egui::Rect;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;

/// System contrast uses the platform's highlight where every surface has one fill.
pub(crate) fn outline(kit: &Kit) -> Option<Stroke> {
    kit.theme().uses_system_colours().then(|| {
        kit.stroke(
            LengthToken::StrokeContrastBorder,
            ColourToken::SelectionFill,
        )
    })
}

pub(crate) fn paint_outline(ui: &Ui, kit: &Kit, rect: Rect) {
    if let Some(stroke) = outline(kit) {
        ui.painter()
            .rect_stroke(rect, CornerRadius::ZERO, stroke, StrokeKind::Inside);
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Id;
    use eframe::egui::Shape;
    use eframe::egui::accesskit::Role;
    use eframe::egui::epaint::ClippedShape;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;
    use spwk_ports_platform::api::Availability;
    use spwk_ports_platform::api::CommandId;
    use spwk_ports_platform::api::ItemMark;
    use spwk_ports_platform::api::Marked;
    use spwk_ports_platform::api::Menu;
    use spwk_ports_platform::api::MenuEntry;
    use spwk_ports_platform::api::MenuItem;
    use spwk_theme::api::Colour;

    use crate::button::Button;
    use crate::check_box::CheckBox;
    use crate::drop_down::DropDown;
    use crate::menu_bar::MenuBar;
    use crate::menu_button::MenuButton;
    use crate::search_field::SearchField;
    use crate::shortcut_field::ShortcutField;
    use crate::tabs::Tabs;
    use crate::test_kit;
    use crate::text_field::TextField;

    const HIGHLIGHT: Colour = Colour::opaque(0x12, 0xCD, 0x34);

    fn outlines(harness: &Harness<'_>) -> usize {
        let colour = crate::kit::screen_colour(HIGHLIGHT);
        let shapes = harness.output().shapes.iter();
        let is_outline = |shape: &&ClippedShape| matches!(&shape.shape, Shape::Rect(rect) if rect.stroke.color == colour && (rect.stroke.width - 2.0).abs() < f32::EPSILON);
        shapes.filter(is_outline).count()
    }

    #[test]
    fn search_and_shortcut_show_the_system_highlight() {
        let kit = test_kit::system_contrast(Colour::opaque(0, 0, 0), HIGHLIGHT);
        let mut harness = test_kit::harness_with(kit, (), |ui, kit, ()| {
            SearchField::new("search", "Find", "Clear").show(ui, kit, "", "No results");
            ShortcutField::new("shortcut", "Open", "Press keys").show(ui, kit);
        });
        harness.fit_contents();
        harness.run();
        assert_eq!(outlines(&harness), 0);
        for (role, label) in [(Role::SearchInput, "Find"), (Role::Button, "Open")] {
            harness.get_by_role_and_label(role, label).hover();
            harness.run();
            assert_eq!(outlines(&harness), 1, "{label}");
        }
    }

    #[test]
    fn every_control_shows_the_pointer_without_a_fill() {
        let menus = [Menu {
            title: "File".to_owned(),
            entries: vec![MenuEntry::Item(MenuItem {
                command: CommandId::new("file.new"),
                label: "New".to_owned(),
                shortcut: None,
                mark: ItemMark::None,
                availability: Availability::Available,
            })],
        }];
        let more = Menu {
            title: "More".to_owned(),
            entries: Vec::new(),
        };
        let kit = test_kit::system_contrast(Colour::opaque(0, 0, 0), HIGHLIGHT);
        let mut harness = test_kit::harness_with(kit, (), |ui, kit, ()| {
            MenuBar::new("menu", "Menu bar", &menus).show(ui, kit);
            let id = Id::unique("more");
            MenuButton { id, menu: &more }.show(ui, kit);
            Button::new("save", "Save").show(ui, kit);
            CheckBox::new("grid", "Show grid").show(ui, kit, Marked::No);
            DropDown::new("side", "Side", &["Left", "Right"]).show(ui, kit, 0);
            TextField::new("name", "Name").show(ui, kit, "Siding");
            Tabs::new("tabs", "Views", &["Track", "Notes"]).show(ui, kit, 0, |_, _| {});
        });
        harness.fit_contents();
        harness.run();
        assert_eq!(outlines(&harness), 0);
        for name in ["File", "More", "Save", "Show grid", "Side", "Name", "Notes"] {
            let is_control =
                |node: &egui_kittest::Node<'_>| node.accesskit_node().role() != Role::Label;
            let nodes = harness.get_all_by_label(name);
            nodes.into_iter().find(is_control).unwrap().hover();
            harness.run();
            if name == "Show grid" {
                let row = harness.get_by_role(Role::CheckBox).rect();
                let colour = crate::kit::screen_colour(HIGHLIGHT);
                let mut outlines: Vec<_> = harness
                    .output()
                    .shapes
                    .iter()
                    .filter_map(|s| {
                        let Shape::Rect(r) = &s.shape else {
                            return None;
                        };
                        (r.stroke.color == colour && (r.stroke.width - 2.0).abs() < f32::EPSILON)
                            .then_some(r.rect)
                    })
                    .collect();
                outlines.sort_by(|a, b| a.width().total_cmp(&b.width()));
                let [mark, control] = outlines.as_slice() else {
                    panic!("Expected one mark and one control outline, got {outlines:?}");
                };
                assert_eq!(*control, row);
                assert!(control.contains_rect(*mark) && mark.height() < control.height());
            } else {
                assert_eq!(outlines(&harness), 1, "{name}");
            }
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The outline of what is under the pointer, for themes whose fills do not show it (design system
//! 03 §3).

use eframe::egui::CornerRadius;
use eframe::egui::Rect;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;

/// Draws the outline inside `rect`, where the theme has one.
pub(crate) fn paint_outline(ui: &Ui, kit: &Kit, rect: Rect) {
    let outline = kit.stroke(LengthToken::StrokeHover, ColourToken::BorderHover);
    if !outline.is_empty() {
        let square = CornerRadius::ZERO;
        ui.painter()
            .rect_stroke(rect, square, outline, StrokeKind::Inside);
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
    use spwk_ports_platform::api::Marked;
    use spwk_ports_platform::api::Menu;
    use spwk_theme::api::Colour;
    use spwk_theme::api::SystemColours;

    use super::*;
    use crate::button::Button;
    use crate::check_box::CheckBox;
    use crate::drop_down::DropDown;
    use crate::menu_bar::MenuBar;
    use crate::menu_button::MenuButton;
    use crate::platform::Platform;
    use crate::tabs::Tabs;
    use crate::test_kit;
    use crate::text_field::TextField;

    const HIGHLIGHT: Colour = Colour::opaque(0x12, 0xCD, 0x34);

    /// A kit with a theme in which every surface is black and only the outline has `HIGHLIGHT`.
    fn system_contrast() -> Kit {
        let [black, white] = [0x00, 0xFF].map(|tone| Colour::opaque(tone, tone, tone));
        let colours = SystemColours {
            window: black,
            window_text: white,
            hot_light: white,
            grey_text: white,
            highlight: HIGHLIGHT,
            highlight_text: black,
            button_face: black,
            button_text: white,
        };
        let default = spwk_theme::api::default_theme().unwrap();
        let bundled = spwk_theme::api::bundled_themes(&default).unwrap();
        let find = |id| bundled.iter().find(|one| one.id() == id).unwrap();
        let [dark, light] = ["high-contrast-dark", "high-contrast-light"].map(find);
        let theme = spwk_theme::api::system_contrast(&colours, dark, light)
            .unwrap()
            .theme;
        Kit::new(theme, Platform::Windows)
    }

    fn outlines(harness: &Harness<'_>) -> usize {
        let colour = crate::kit::screen_colour(HIGHLIGHT);
        let shapes = harness.output().shapes.iter();
        let is_outline = |shape: &&ClippedShape| matches!(&shape.shape, Shape::Rect(rect) if rect.stroke.color == colour);
        shapes.filter(is_outline).count()
    }

    #[test]
    fn every_control_shows_the_pointer_without_a_fill() {
        let menus = [Menu {
            title: "File".to_owned(),
            entries: Vec::new(),
        }];
        let more = Menu {
            title: "More".to_owned(),
            entries: Vec::new(),
        };
        let kit = system_contrast();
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
            assert_eq!(outlines(&harness), 1, "{name}");
        }
    }
}

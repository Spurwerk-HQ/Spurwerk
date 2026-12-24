// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A part of a form under a heading (design system 12 §4).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use eframe::egui::accesskit::Role;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::kit::Kit;
use crate::text;

/// Fields that belong together under a heading.
#[derive(Clone, Copy, Debug)]
#[must_use = "a section does nothing until it is shown"]
pub struct Section<'a> {
    key: IdSalt,
    title: &'a str,
}

impl<'a> Section<'a> {
    /// A section with a key that is unique among the elements beside it and the same in every
    /// frame.
    pub fn new(key: impl AsIdSalt, title: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            title,
        }
    }

    /// Adds the heading and `content` to `ui`, for assistive technology a group of that name.
    pub fn show<T>(self, ui: &mut Ui, kit: &Kit, content: impl FnOnce(&mut Ui) -> T) -> T {
        let id = ui.make_persistent_id(self.key);
        let group = Container {
            id,
            role: Role::Group,
            name: self.title,
        };
        group.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space2);
            let heading_id = id.with("heading");
            let style = (TextToken::BodyStrong, ColourToken::TextPrimary);
            text::paragraph(ui, kit, heading_id, self.title, style);
            ui.accesskit_node_builder(heading_id, |node| node.set_role(Role::Heading));
            content(ui)
        })
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::button::Button;
    use crate::platform::Platform;
    use crate::test_kit::harness;

    #[test]
    fn a_section_is_a_group_with_a_heading() {
        let harness = harness(Platform::Windows, (), |ui, kit, ()| {
            Section::new("position", "Position").show(ui, kit, |ui| {
                Button::new("inside", "Inside").show(ui, kit);
            });
        });
        let group = harness.get_by_role_and_label(Role::Group, "Position");
        group.get_by_role(Role::Heading);
        group.get_by_role_and_label(Role::Button, "Inside");
    }
}

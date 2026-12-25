// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The line below a canvas that says which tool is in use (design system 12 §11).

use eframe::egui::Align;
use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Layout;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::kit::Kit;
use crate::text;

/// The tool in use, how it works and the way back from it.
#[derive(Clone, Copy, Debug)]
#[must_use = "a tool line does nothing until it is shown"]
pub struct ToolLine<'a> {
    key: IdSalt,
    name: &'a str,
    hint: &'a str,
    end: Option<ToolEnd<'a>>,
}

/// The button that puts a tool away.
#[derive(Clone, Copy, Debug)]
struct ToolEnd<'a> {
    label: &'a str,
    description: &'a str,
}

/// What the user wants with the tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolLineOutcome {
    /// Goes on with it.
    Kept,
    /// Puts it away.
    Ended,
}

impl<'a> ToolLine<'a> {
    /// A line for the tool `name`, where `hint` says what the pointer does with it, with a key that
    /// is unique among the elements beside it and the same in every frame.
    pub fn new(key: impl AsIdSalt, name: &'a str, hint: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            name,
            hint,
            end: None,
        }
    }

    /// Adds the button `label` that puts the tool away; `description` says what comes then.
    pub const fn end(mut self, label: &'a str, description: &'a str) -> Self {
        self.end = Some(ToolEnd { label, description });
        self
    }

    /// The height of the line, which is the same with every tool.
    #[must_use]
    pub fn height(kit: &Kit) -> f32 {
        kit.length(LengthToken::SizeControl) + 2.0 * kit.length(LengthToken::Space1)
    }

    /// Fills `place` with the line.
    pub fn show(self, ui: &mut Ui, kit: &Kit, place: Rect) -> ToolLineOutcome {
        let fill = kit.colour(ColourToken::SurfacePanel);
        ui.painter().rect_filled(place, 0.0, fill);
        let stroke = kit.stroke(LengthToken::StrokeHairline, ColourToken::BorderHairline);
        let top = place.top() + stroke.width / 2.0;
        ui.painter().hline(place.x_range(), top, stroke);

        let around = vec2(
            kit.length(LengthToken::Space2),
            kit.length(LengthToken::Space1),
        );
        let builder = UiBuilder::new()
            .id_salt(self.key)
            .max_rect(place.shrink2(around))
            .layout(Layout::right_to_left(Align::Center));
        ui.scope_builder(builder, |ui| {
            ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space2);
            let outcome = self.show_end(ui, kit);
            self.show_text(ui, kit);
            outcome
        })
        .inner
    }

    fn show_end(self, ui: &mut Ui, kit: &Kit) -> ToolLineOutcome {
        let Some(end) = self.end else {
            return ToolLineOutcome::Kept;
        };
        let button = Button::new("end", end.label).show(ui, kit);
        ui.accesskit_node_builder(button.id, |node| node.set_description(end.description));
        let button = button.on_hover_text(end.description);
        if button.clicked() {
            ToolLineOutcome::Ended
        } else {
            ToolLineOutcome::Kept
        }
    }

    /// The name and as much of the hint as there is room for.
    fn show_text(self, ui: &Ui, kit: &Kit) {
        let place = ui.available_rect_before_wrap();
        let width = place.width().max(0.0);
        let strong = kit.font(TextToken::BodyStrong);
        let name = text::line(ui, self.name, strong, width);
        let gap = kit.length(LengthToken::Space3);
        let hint_place = place.with_min_x(place.left() + name.size().x + gap);
        let hint_width = hint_place.width().max(0.0);
        let hint = text::line(ui, self.hint, kit.font(TextToken::Body), hint_width);
        let is_cut = name.elided || hint.elided;
        text::paint_line(ui, place, name, kit.colour(ColourToken::TextPrimary));
        if hint_width > 0.0 {
            text::paint_line(ui, hint_place, hint, kit.colour(ColourToken::TextSecondary));
        }

        let id = ui.make_persistent_id("tool");
        let status = ui.interact(place, id, Sense::hover());
        status.widget_info(|| WidgetInfo::labeled(Role::Status, true, self.name));
        ui.accesskit_node_builder(id, |node| {
            node.set_description(self.hint);
            node.set_live(Live::Polite);
        });
        if is_cut {
            status.on_hover_ui(|ui| {
                ui.label(self.name);
                ui.label(self.hint);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Rect;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit::harness;

    const NAME: &str = "Draw track";
    const HINT: &str = "Drag from one point to another.";

    fn shown(ui: &mut Ui, kit: &Kit, width: f32) -> ToolLineOutcome {
        let size = vec2(width, ToolLine::height(kit));
        let place = Rect::from_min_size(ui.max_rect().min, size);
        let line = ToolLine::new("line", NAME, HINT).end("Done", "Back to selecting");
        line.show(ui, kit, place)
    }

    #[test]
    fn says_the_tool_and_ends_it() {
        let state = ToolLineOutcome::Kept;
        let mut harness = harness(Platform::Windows, state, |ui, kit, outcome| {
            let width = ui.available_width();
            if shown(ui, kit, width) == ToolLineOutcome::Ended {
                *outcome = ToolLineOutcome::Ended;
            }
        });
        let status = harness.get_by_role_and_label(Role::Status, NAME);
        let status = status.accesskit_node();
        assert_eq!(status.description().as_deref(), Some(HINT));
        assert_eq!(status.live(), Live::Polite);
        let end = harness.get_by_role_and_label(Role::Button, "Done");
        let description = end.accesskit_node().description();
        assert_eq!(description.as_deref(), Some("Back to selecting"));
        end.click();
        harness.run();
        assert_eq!(*harness.state(), ToolLineOutcome::Ended);
    }

    #[test]
    fn stays_inside_a_narrow_place_and_keeps_its_whole_text() {
        for width in [80.0, 160.0, 240.0] {
            let harness = harness(Platform::Windows, (), move |ui, kit, ()| {
                shown(ui, kit, width);
            });
            let status = harness.get_by_role_and_label(Role::Status, NAME);
            let description = status.accesskit_node().description();
            assert_eq!(description.as_deref(), Some(HINT), "{width}");
            let end = harness.get_by_label("Done").rect();
            assert!(end.left() >= 0.0, "{width}: {end:?}");
            let place = status.rect();
            assert!(place.right() <= end.left(), "{width}: {place:?} {end:?}");
        }
    }
}

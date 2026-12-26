// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The line between two docked panels, which changes their sizes (design system 12 §1).

use eframe::egui::AsIdSalt;
use eframe::egui::CursorIcon;
use eframe::egui::EventFilter;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Rangef;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::accesskit::Orientation;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::focus;
use crate::keys;
use crate::kit::Kit;

/// The largest value that assistive technology reads.
const WHOLE: f64 = 100.0;

/// A line that the user moves with the pointer or the arrow keys.
#[derive(Clone, Copy, Debug)]
#[must_use = "a separator does nothing until it is shown"]
pub struct Separator<'a> {
    key: IdSalt,
    name: &'a str,
    line: SeparatorLine,
    share: f32,
}

/// How a separator lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SeparatorLine {
    /// Between panels beside each other.
    Vertical,
    /// Between panels below each other.
    Horizontal,
}

impl<'a> Separator<'a> {
    /// A separator with a key that is unique in `ui` and the same in every frame.
    ///
    /// `share` is the size of the part before it, from 0 to 1 of both parts beside it.
    pub fn new(key: impl AsIdSalt, name: &'a str, line: SeparatorLine, share: f32) -> Self {
        Self {
            key: IdSalt::new(key),
            name,
            line,
            share,
        }
    }

    /// Draws the separator in the middle of `gap` and returns how far the user moved it, in
    /// points to the right or down.
    #[must_use = "the caller moves the line"]
    pub fn show(self, ui: &Ui, kit: &Kit, gap: Rect) -> Option<f32> {
        let id = ui.make_persistent_id(self.key);
        let grip = kit.length(LengthToken::Space1);
        let (place, cursor, back, forth) = match self.line {
            SeparatorLine::Vertical => (
                gap.expand2(vec2(grip, 0.0)),
                CursorIcon::ResizeHorizontal,
                Key::ArrowLeft,
                Key::ArrowRight,
            ),
            SeparatorLine::Horizontal => (
                gap.expand2(vec2(0.0, grip)),
                CursorIcon::ResizeVertical,
                Key::ArrowUp,
                Key::ArrowDown,
            ),
        };
        let response = ui.interact(place, id, Sense::click_and_drag());
        self.describe(ui, id);
        self.paint(
            ui,
            kit,
            gap,
            kit.shows_hover(&response) || response.dragged(),
        );
        if response.hovered() || response.dragged() {
            ui.set_cursor_icon(cursor);
        }
        if response.dragged() {
            let distance = response.interact_pointer_pos()? - gap.center();
            return Some(match self.line {
                SeparatorLine::Vertical => distance.x,
                SeparatorLine::Horizontal => distance.y,
            });
        }
        if kit.shows_focus(ui, &response) {
            focus::paint_ring(ui, kit, place);
        }
        if !response.has_focus() {
            return None;
        }

        let arrows = EventFilter {
            horizontal_arrows: self.line == SeparatorLine::Vertical,
            vertical_arrows: self.line == SeparatorLine::Horizontal,
            ..EventFilter::default()
        };
        focus::hold(ui, id, arrows);
        let step = kit.length(LengthToken::Space4);
        if keys::take(ui, back) {
            Some(-step)
        } else {
            keys::take(ui, forth).then_some(step)
        }
    }

    fn describe(&self, ui: &Ui, id: Id) {
        let orientation = match self.line {
            SeparatorLine::Vertical => Orientation::Vertical,
            SeparatorLine::Horizontal => Orientation::Horizontal,
        };
        let percent = (f64::from(self.share) * WHOLE).round();
        ui.accesskit_node_builder(id, |node| {
            node.set_role(Role::Splitter);
            node.set_label(self.name);
            node.set_orientation(orientation);
            node.set_min_numeric_value(0.0);
            node.set_max_numeric_value(WHOLE);
            node.set_numeric_value(percent);
        });
    }

    fn paint(&self, ui: &Ui, kit: &Kit, gap: Rect, is_active: bool) {
        let stroke = if is_active {
            kit.stroke(LengthToken::StrokeControl, ColourToken::BorderControl)
        } else {
            kit.stroke(LengthToken::StrokeHairline, ColourToken::PanelSeparator)
        };
        let Rangef { min, max } = match self.line {
            SeparatorLine::Vertical => gap.y_range(),
            SeparatorLine::Horizontal => gap.x_range(),
        };
        let middle = gap.center();
        match self.line {
            SeparatorLine::Vertical => ui.painter().vline(middle.x, min..=max, stroke),
            SeparatorLine::Horizontal => ui.painter().hline(min..=max, middle.y, stroke),
        };
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Event;
    use eframe::egui::Modifiers;
    use eframe::egui::PointerButton;
    use eframe::egui::pos2;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit::harness;

    const NAME: &str = "Size of Objects";

    fn shown(line: SeparatorLine) -> Harness<'static, Vec<f32>> {
        harness(Platform::Windows, Vec::new(), move |ui, kit, moves| {
            let gap = Rect::from_min_max(pos2(100.0, 100.0), pos2(102.0, 102.0));
            let separator = Separator::new("separator", NAME, line, 0.25);
            moves.extend(separator.show(ui, kit, gap));
        })
    }

    #[test]
    fn arrows_across_the_line_move_it() {
        for (line, back, forth) in [
            (SeparatorLine::Vertical, Key::ArrowLeft, Key::ArrowRight),
            (SeparatorLine::Horizontal, Key::ArrowUp, Key::ArrowDown),
        ] {
            let mut harness = shown(line);
            for key in [Key::Tab, forth, back] {
                harness.key_press(key);
                harness.run();
            }
            let node = harness.get_by_role_and_label(Role::Splitter, NAME);
            assert!(node.accesskit_node().is_focused());
            assert_eq!(node.accesskit_node().numeric_value(), Some(25.0));
            assert_eq!(harness.state().as_slice(), [16.0, -16.0], "{line:?}");
        }
    }

    #[test]
    fn the_pointer_drags_the_line() {
        let mut harness = shown(SeparatorLine::Vertical);
        let start = pos2(101.0, 101.0);
        harness.event(Event::PointerMoved(start));
        harness.event(Event::PointerButton {
            pos: start,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        });
        harness.run();
        harness.event(Event::PointerMoved(pos2(131.0, 90.0)));
        harness.run();
        assert_eq!(harness.state().last(), Some(&30.0));
    }
}

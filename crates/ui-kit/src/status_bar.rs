// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The bar at the bottom of a window for lasting states (design system 12 §7).

use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Panel;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::kit::Kit;
use crate::safety_symbol::SafetySymbol;
use crate::text;
use crate::track_power_control::expose_state;

/// Whether a segment of the bar asks for attention.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StatusTone {
    /// It informs.
    #[default]
    Plain,
    /// It warns, with the warning symbol.
    Warning,
}

/// One lasting state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusSegment {
    /// The state in a few words.
    pub text: String,
    /// Whether it asks for attention.
    pub tone: StatusTone,
}

/// Shows lasting states along the bottom of a window.
#[derive(Clone, Copy, Debug)]
#[must_use = "a bar does nothing until it is shown"]
pub struct StatusBar<'a> {
    name: &'a str,
    segments: &'a [StatusSegment],
}

impl<'a> StatusBar<'a> {
    /// A bar called `name` with `segments` in their order.
    pub const fn new(name: &'a str, segments: &'a [StatusSegment]) -> Self {
        Self { name, segments }
    }

    /// Takes the bottom of `ui` for the bar. Segments without room go to a further row.
    pub fn show(self, ui: &mut Ui, kit: &Kit) {
        let id = Id::unique(("status-bar", ui.viewport_id()));
        let bar = Container {
            id,
            role: Role::Status,
            name: self.name,
        };
        let frame = Frame::NONE.fill(kit.colour(ColourToken::SurfaceWindow));
        Panel::bottom(id)
            .frame(frame)
            .resizable(false)
            .show_separator_line(false)
            .show(ui, |ui| {
                bar.show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    let text_height = kit.theme().text_style(TextToken::Caption).line_height.get();
                    ui.spacing_mut().interact_size.y =
                        text_height.max(kit.length(LengthToken::SizeIconSmall));
                    ui.horizontal_wrapped(|ui| {
                        for (index, segment) in self.segments.iter().enumerate() {
                            show_segment(ui, kit, id.with(index), segment);
                        }
                    });
                });
            });
    }
}

fn show_segment(ui: &mut Ui, kit: &Kit, id: Id, segment: &StatusSegment) {
    let padding = kit.length(LengthToken::Space2);
    let symbol = kit.length(LengthToken::SizeIconSmall);
    let (colour, lead) = match segment.tone {
        StatusTone::Plain => (ColourToken::TextSecondary, 0.0),
        StatusTone::Warning => (
            ColourToken::TextPrimary,
            symbol + kit.length(LengthToken::Space1),
        ),
    };
    let room = ui.max_rect().width() - 2.0 * padding - lead;
    let line = text::line(ui, &segment.text, kit.font(TextToken::Caption), room);
    let size = vec2(
        line.size().x + lead + 2.0 * padding,
        ui.spacing().interact_size.y,
    );
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if rect.left() > ui.max_rect().left() {
        let hairline = kit.stroke(LengthToken::StrokeHairline, ColourToken::BorderHairline);
        ui.painter().vline(rect.left(), rect.y_range(), hairline);
    }
    let inside = rect.shrink2(vec2(padding, 0.0));
    if segment.tone == StatusTone::Warning {
        let place = Rect::from_center_size(
            inside.left_center() + vec2(symbol / 2.0, 0.0),
            vec2(symbol, symbol),
        );
        kit.protect(ui.painter(), place, ColourToken::StatusWarning);
        let warning = kit.colour(ColourToken::StatusWarning);
        let size = LengthToken::SizeIconSmall;
        SafetySymbol::Warning.paint(ui.painter(), kit, place.center(), size, warning);
    }
    let at_text = inside.with_min_x(inside.left() + lead);
    text::paint_line(ui, at_text, line, kit.colour(colour));
    expose_state(ui, id, rect, &segment.text, Live::Polite);
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit::harness;

    #[test]
    fn stays_at_the_bottom_and_tells_every_state() {
        let segment = |text: &str, tone| StatusSegment {
            text: text.to_owned(),
            tone,
        };
        let segments = [
            segment("One: on", StatusTone::Plain),
            segment("Two: off", StatusTone::Warning),
            segment(
                "A state that needs a row of its own in a narrow window",
                StatusTone::Plain,
            ),
        ];
        let harness = harness(Platform::Windows, 0.0, |ui, kit, left| {
            StatusBar::new("Status", &segments).show(ui, kit);
            *left = ui.available_rect_before_wrap().bottom();
        });
        let bar = harness.get_by_role_and_label(Role::Status, "Status").rect();
        assert!(*harness.state() <= bar.top());
        for segment in &segments {
            let node = harness.get_by_value(&segment.text);
            assert_eq!(node.accesskit_node().live(), Live::Polite);
            assert!(bar.contains_rect(node.rect()), "{}", segment.text);
        }
    }
}

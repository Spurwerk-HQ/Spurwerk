// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The check box (design system 11 §3).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use eframe::egui::vec2;
use spwk_ports_platform::api::Marked;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::field;
use crate::focus;
use crate::hover;
use crate::keys;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::text;

/// An option that is on or off.
#[derive(Clone, Copy, Debug)]
#[must_use = "a check box does nothing until it is shown"]
pub struct CheckBox<'a> {
    key: IdSalt,
    label: &'a str,
    hint: Option<&'a str>,
}

/// What a check box shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CheckState {
    /// On.
    Checked,
    /// Off.
    Unchecked,
    /// On for some of what it stands for and off for the rest.
    Mixed,
}

impl From<Marked> for CheckState {
    fn from(marked: Marked) -> Self {
        match marked {
            Marked::Yes => Self::Checked,
            Marked::No => Self::Unchecked,
        }
    }
}

impl<'a> CheckBox<'a> {
    /// A box with a key that is unique among the elements beside it and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            hint: None,
        }
    }

    /// Sets a text below the box that describes it.
    pub const fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Adds the box to `ui` in this state and returns the other state once the user chooses
    /// it. A mixed box becomes checked.
    pub fn show(self, ui: &mut Ui, kit: &Kit, state: impl Into<CheckState>) -> Option<Marked> {
        let state = state.into();
        let id = ui.make_persistent_id(self.key);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
            let side = kit.length(LengthToken::SizeIconSmall);
            let gap = kit.length(LengthToken::Space2);
            let widest = ui.available_width() - side - gap;
            let label = text::line(ui, self.label, kit.font(TextToken::Body), widest);
            let height = kit.length(LengthToken::SizeTargetMin).max(label.size().y);
            let (_, rect) = ui.allocate_space(vec2(side + gap + label.size().x, height));
            let response = ui.interact(rect, id, Sense::click());
            if response.clicked() {
                response.request_focus();
                keys::take_activation(ui);
            }
            response
                .widget_info(|| WidgetInfo::labeled(Role::CheckBox, ui.is_enabled(), self.label));
            let toggled = match state {
                CheckState::Checked => Toggled::True,
                CheckState::Unchecked => Toggled::False,
                CheckState::Mixed => Toggled::Mixed,
            };
            ui.accesskit_node_builder(id, |node| node.set_toggled(toggled));

            let (border, content) = if !response.enabled() {
                (ColourToken::BorderHairline, ColourToken::TextDisabled)
            } else if response.hovered() {
                (ColourToken::FieldBorderHover, ColourToken::TextPrimary)
            } else {
                (ColourToken::CheckBoxRest, ColourToken::TextPrimary)
            };
            let corner = rect.left_center() - vec2(0.0, side / 2.0);
            let place = Rect::from_min_size(corner, Vec2::splat(side));
            let radius = kit.radius(LengthToken::RadiusControl);
            if state == CheckState::Checked && response.enabled() {
                let fill = kit.colour(ColourToken::CheckFillChecked);
                ui.painter().rect_filled(place, radius, fill);
            }
            let outline = kit.stroke(LengthToken::StrokeControl, border);
            ui.painter()
                .rect_stroke(place, radius, outline, StrokeKind::Inside);
            if response.enabled() && response.hovered() {
                hover::paint_outline(ui, kit, place);
            }
            match state {
                CheckState::Checked => {
                    let colour = if response.enabled() {
                        ColourToken::CheckMark
                    } else {
                        content
                    };
                    mark::paint(ui.painter(), kit, place, Mark::Check, kit.colour(colour));
                }
                CheckState::Mixed => {
                    let bar = kit.stroke(LengthToken::StrokeSelectionIndicator, content);
                    let inset = kit.length(LengthToken::Space1);
                    let across = place.x_range().shrink(inset);
                    ui.painter().hline(across, place.center().y, bar);
                }
                CheckState::Unchecked => {}
            }
            let beside = rect.with_min_x(place.right() + gap);
            text::paint_line(ui, beside, label, kit.colour(content));
            if response.has_focus() && focus::is_visible(ui) {
                focus::paint_ring(ui, kit, rect);
            }
            field::explain(ui, kit, id, None, self.hint);
            response.clicked().then_some(match state {
                CheckState::Checked => Marked::No,
                CheckState::Unchecked | CheckState::Mixed => Marked::Yes,
            })
        })
        .inner
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::test_kit;
    use crate::test_kit::PLATFORMS;

    fn harness(platform: crate::platform::Platform) -> Harness<'static, Marked> {
        test_kit::harness(platform, Marked::No, |ui, kit, marked| {
            let field = CheckBox::new("grid", "Show grid").hint("Lines on the plan");
            if let Some(chosen) = field.show(ui, kit, *marked) {
                *marked = chosen;
            }
        })
    }

    fn toggled(harness: &Harness<'_, Marked>) -> Option<Toggled> {
        let node = harness.get_by_role_and_label(Role::CheckBox, "Show grid");
        node.accesskit_node().toggled()
    }

    #[test]
    fn space_and_a_click_on_the_label_toggle() {
        for platform in PLATFORMS {
            let mut harness = harness(platform);
            assert_eq!(toggled(&harness), Some(Toggled::False));
            harness.key_press(Key::Tab);
            harness.run();
            assert_eq!(test_kit::focused(&harness).as_deref(), Some("Show grid"));
            harness.key_press(Key::Space);
            harness.run();
            assert_eq!(toggled(&harness), Some(Toggled::True));
            harness.get_by_label("Show grid").click();
            harness.run();
            assert_eq!(toggled(&harness), Some(Toggled::False));
        }
    }

    #[test]
    fn the_hint_describes_the_box() {
        let mut harness = harness(PLATFORMS[0]);
        harness.run();
        let node = harness.get_by_role_and_label(Role::CheckBox, "Show grid");
        let description = node.accesskit_node().description();
        assert_eq!(description.as_deref(), Some("Lines on the plan"));
    }
}

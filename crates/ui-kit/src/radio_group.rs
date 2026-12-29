// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The radio group (design system 11 §4).

use eframe::egui::AsIdSalt;
use eframe::egui::EventFilter;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use flieder_egui::inputs::Choice;
use flieder_egui::inputs::Choices;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::text;

/// The keys that move between the options.
const ARROWS: EventFilter = EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: false,
};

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
        if kit.uses_standard_inputs() {
            let items: Vec<_> = self
                .options
                .iter()
                .enumerate()
                .map(|(key, name)| Choice::new(key, name))
                .collect();
            let id = ui.make_persistent_id(self.key);
            let group = Choices::new(id, self.label, &items);
            let choice = match self.line {
                RadioLine::Vertical => group.radio(ui, selected),
                RadioLine::Horizontal => group.radio_wrapped(ui, selected),
            };
            crate::container::locate(ui, id);
            return choice;
        }
        let id = ui.make_persistent_id(self.key);
        let current = self.follow_keys(ui, id, selected);
        let group = Container {
            id,
            role: Role::RadioGroup,
            name: self.label,
        };
        let clicked = group.show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space1);
            let style = (TextToken::Body, ColourToken::TextPrimary);
            text::paragraph(ui, kit, id.with("label"), self.label, style);
            let options = |ui: &mut Ui| {
                ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space2);
                self.options(ui, kit, id, current)
            };
            match self.line {
                RadioLine::Vertical => ui.vertical(options).inner,
                RadioLine::Horizontal => {
                    ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space4);
                    ui.horizontal_wrapped(options).inner
                }
            }
        });
        let chosen = clicked.unwrap_or(current);
        (chosen != selected).then_some(chosen)
    }

    /// The option that is chosen after the keys pressed in this pass.
    fn follow_keys(&self, ui: &Ui, id: Id, selected: usize) -> usize {
        let option = option_id(id, selected);
        let count = self.options.len();
        if count == 0 || focus::focused(ui) != Some(option) {
            return selected;
        }
        focus::hold(ui, option, ARROWS);
        let mut current = selected;
        for (key, step) in [
            (Key::ArrowDown, 1),
            (Key::ArrowRight, 1),
            (Key::ArrowUp, count - 1),
            (Key::ArrowLeft, count - 1),
        ] {
            if keys::take(ui, key) {
                current = (current + step) % count;
            }
        }
        if current != selected {
            focus::move_to(ui, option_id(id, current));
        }
        current
    }

    /// Adds the options; returns the one that was clicked.
    fn options(&self, ui: &mut Ui, kit: &Kit, id: Id, current: usize) -> Option<usize> {
        let mut clicked = None;
        for (index, name) in self.options.iter().enumerate() {
            let response = option(ui, kit, option_id(id, index), name, index == current);
            if response.clicked() {
                keys::take_activation(ui);
                focus::move_to(ui, response.id);
                clicked = Some(index);
            }
        }
        clicked
    }
}

fn option_id(group: Id, index: usize) -> Id {
    group.with(("option", index))
}

/// Adds one option; only the chosen one is a stop of the Tab key.
fn option(ui: &mut Ui, kit: &Kit, id: Id, name: &str, is_chosen: bool) -> Response {
    let side = kit.length(LengthToken::SizeIconSmall);
    let gap = kit.length(LengthToken::Space2);
    let widest = ui.available_width() - side - gap;
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let label = text::line(ui, name, layout.font, widest);
    let height = kit
        .length(LengthToken::SizeControl)
        .max(layout.minimum.y)
        .max(label.size().y);
    let (_, rect) = ui.allocate_space(vec2(side + gap + label.size().x, height));
    let sense = if is_chosen {
        Sense::click()
    } else {
        Sense::click() - Sense::FOCUSABLE
    };
    let response = ui.interact(rect, id, sense);
    response.widget_info(|| WidgetInfo::labeled(Role::RadioButton, ui.is_enabled(), name));
    let toggled = if is_chosen {
        Toggled::True
    } else {
        Toggled::False
    };
    ui.accesskit_node_builder(id, |node| node.set_toggled(toggled));

    let (circle, dot, content) = if !response.enabled() {
        (
            ColourToken::BorderHairline,
            ColourToken::TextDisabled,
            ColourToken::TextDisabled,
        )
    } else if kit.shows_hover(&response) {
        (
            ColourToken::FieldBorderHover,
            ColourToken::RadioDot,
            ColourToken::TextPrimary,
        )
    } else {
        (
            ColourToken::RadioCircleRest,
            ColourToken::RadioDot,
            ColourToken::TextPrimary,
        )
    };
    let outline = kit.stroke(LengthToken::StrokeControl, circle);
    let centre = rect.left_center() + vec2(side / 2.0, 0.0);
    let radius = (side - outline.width) / 2.0;
    ui.painter().circle_stroke(centre, radius, outline);
    if kit.shows_hover(&response) {
        let hover = kit.stroke(LengthToken::StrokeHover, ColourToken::BorderHover);
        ui.painter().circle_stroke(centre, radius, hover);
    }
    if is_chosen {
        let dot = kit.colour(dot);
        ui.painter().circle_filled(centre, radius / 2.0, dot);
    }
    let beside = rect.with_min_x(rect.left() + side + gap);
    text::paint_line(ui, beside, label, kit.colour(content));
    if is_chosen && kit.shows_focus(ui, &response) {
        focus::paint_ring(ui, kit, rect);
    }
    response
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit;

    const OPTIONS: [&str; 3] = ["Backwards", "Neutral", "Forwards"];

    fn harness(line: RadioLine) -> Harness<'static, usize> {
        test_kit::harness(Platform::Windows, 1, move |ui, kit, chosen| {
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
        let harness = harness(RadioLine::Vertical);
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

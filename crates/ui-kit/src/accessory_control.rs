// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The control for one accessory (design system 15 §8).

use eframe::egui::AsIdSalt;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Live;
use flieder_egui::responsive::Toolbar;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::card;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::text;

/// Switches one accessory with two positions and shows how it is set.
#[derive(Clone, Copy, Debug)]
#[must_use = "a control does nothing until it is shown"]
pub struct AccessoryControl<'a> {
    key: IdSalt,
    texts: AccessoryTexts<'a>,
    report: AccessoryReport,
    access: AccessoryAccess,
}

/// What the control for an accessory says.
#[derive(Clone, Copy, Debug)]
pub struct AccessoryTexts<'a> {
    /// The accessory.
    pub name: &'a str,
    /// How it is set, and what it was told.
    pub state: &'a str,
    /// Its positions, in the order of [`AccessoryPosition::ALL`].
    pub positions: [&'a str; 2],
    /// Takes the control away.
    pub remove: &'a str,
}

/// A position of an accessory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccessoryPosition {
    /// The way goes straight on.
    Straight,
    /// The way branches off.
    Diverging,
}

/// How much is known about the position of an accessory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccessoryReport {
    /// It is reported.
    Known,
    /// It is not reported.
    Unknown,
    /// The accessory was told to switch and has not reported yet.
    Awaited,
}

/// Whether an accessory can be switched.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AccessoryAccess {
    /// It can.
    #[default]
    Operable,
    /// Something keeps every accessory from being switched, which shows elsewhere.
    Blocked,
}

/// What the user wants from an accessory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccessoryInput {
    /// Sets it.
    Set(AccessoryPosition),
    /// Takes its control away.
    Remove,
}

impl AccessoryPosition {
    /// Both, in the order of their buttons.
    pub const ALL: [Self; 2] = [Self::Straight, Self::Diverging];
}

impl<'a> AccessoryControl<'a> {
    /// A control with a key that is unique among the elements beside it and the same in every
    /// frame.
    pub fn new(key: impl AsIdSalt, texts: AccessoryTexts<'a>, report: AccessoryReport) -> Self {
        Self {
            key: IdSalt::new(key),
            texts,
            report,
            access: AccessoryAccess::Operable,
        }
    }

    /// Sets whether the accessory can be switched.
    pub const fn access(mut self, access: AccessoryAccess) -> Self {
        self.access = access;
        self
    }

    /// Adds the control to `ui` over its whole width and returns what the user wants.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Option<AccessoryInput> {
        let id = ui.make_persistent_id(self.key);
        let shown = card::show(ui, kit, (id, self.texts.name), |ui| {
            ui.spacing_mut().item_spacing = Vec2::splat(kit.length(LengthToken::Space2));
            let style = (TextToken::BodyStrong, ColourToken::TextPrimary);
            text::paragraph(ui, kit, id.with("name"), self.texts.name, style);
            let state = id.with("state");
            self.show_state(ui, kit, state);
            let (set, has_focus) = self.show_positions(ui, kit);
            if has_focus {
                ui.accesskit_node_builder(state, |node| node.set_live(Live::Polite));
            }
            let remove = Button::new("remove", self.texts.remove).show(ui, kit);
            set.or(remove.clicked().then_some(AccessoryInput::Remove))
        });
        shown.inner
    }

    fn show_state(&self, ui: &mut Ui, kit: &Kit, id: Id) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space1);
            let mark = match self.report {
                AccessoryReport::Known => None,
                AccessoryReport::Unknown => Some(Mark::Unknown),
                AccessoryReport::Awaited => Some(Mark::Busy),
            };
            if let Some(mark) = mark {
                let side = Vec2::splat(kit.length(LengthToken::SizeIconSmall));
                let (_, place) = ui.allocate_space(side);
                let colour = kit.colour(ColourToken::TextSecondary);
                mark::paint(ui.painter(), kit, place, mark, colour);
            }
            let style = (TextToken::Body, ColourToken::TextPrimary);
            text::paragraph(ui, kit, id, self.texts.state, style);
        });
    }

    /// Adds a button for each position; returns also whether one of them has the focus.
    fn show_positions(&self, ui: &mut Ui, kit: &Kit) -> (Option<AccessoryInput>, bool) {
        let is_operable = self.access == AccessoryAccess::Operable;
        let mut set = None;
        let mut has_focus = false;
        ui.add_enabled_ui(is_operable, |ui| {
            let id = ui.make_persistent_id("positions");
            let buttons = self.texts.positions.map(|label| {
                let action = Button::new("position", label);
                let width = action.action_width(ui, kit);
                (action, width)
            });
            let mut row = Toolbar::new(ui, id);
            for (position, (action, width)) in AccessoryPosition::ALL.iter().zip(buttons) {
                let button = row.group(id.with(position), width, |ui| action.show(ui, kit));
                has_focus |= button.has_focus();
                if button.clicked() {
                    set = Some(AccessoryInput::Set(*position));
                }
            }
            let _layout = row.finish();
        });
        (set, has_focus)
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
    use crate::test_kit;
    use crate::test_kit::PLATFORMS;

    struct Turnout {
        access: AccessoryAccess,
        inputs: Vec<AccessoryInput>,
    }

    fn turnout_control() -> AccessoryControl<'static> {
        let texts = AccessoryTexts {
            name: "Accessory 5",
            state: "Position unknown",
            positions: ["Straight", "Diverging"],
            remove: "Remove",
        };
        AccessoryControl::new(5, texts, AccessoryReport::Unknown)
    }

    fn turnout(platform: crate::platform::Platform) -> Harness<'static, Turnout> {
        let turnout = Turnout {
            access: AccessoryAccess::Operable,
            inputs: Vec::new(),
        };
        test_kit::harness(platform, turnout, |ui, kit, turnout| {
            let control = turnout_control();
            let input = control.access(turnout.access).show(ui, kit);
            turnout.inputs.extend(input);
        })
    }

    #[test]
    fn narrow_cards_keep_both_positions_at_touch_size_on_separate_lines() {
        let harness = test_kit::harness_with(test_kit::touch_kit(), (), |ui, kit, ()| {
            ui.set_width(96.0);
            let control = turnout_control();
            let _ = control.show(ui, kit);
        });
        let straight = harness
            .get_by_role_and_label(Role::Button, "Straight")
            .rect();
        let other = harness
            .get_by_role_and_label(Role::Button, "Diverging")
            .rect();
        assert!(
            straight.width() >= 48.0 && other.width() >= 48.0,
            "{straight:?} {other:?}"
        );
        assert_eq!(straight.left(), other.left());
        assert!(
            straight.bottom() + 12.0 <= other.top(),
            "{straight:?} {other:?}"
        );
    }

    #[test]
    fn the_keyboard_sets_both_positions_and_removes_the_control() {
        for platform in PLATFORMS {
            let mut harness = turnout(platform);
            harness.get_by_role_and_label(Role::Group, "Accessory 5");
            for _button in 0..3 {
                harness.key_press(Key::Tab);
                harness.run();
                harness.key_press(Key::Enter);
                harness.run();
            }
            let [straight, diverging] = AccessoryPosition::ALL.map(AccessoryInput::Set);
            let expected = [straight, diverging, AccessoryInput::Remove];
            assert_eq!(harness.state().inputs, expected);
        }
    }

    #[test]
    fn the_state_is_announced_while_the_user_works_with_the_control() {
        let mut harness = turnout(crate::platform::Platform::Windows);
        let live = |harness: &Harness<'_, Turnout>| {
            let state = harness.get_by_value("Position unknown");
            state.accesskit_node().live()
        };
        assert_eq!(live(&harness), Live::Off);
        harness.key_press(Key::Tab);
        harness.run();
        assert_eq!(live(&harness), Live::Polite);
    }

    #[test]
    fn a_blocked_accessory_can_only_be_removed() {
        let mut harness = turnout(crate::platform::Platform::Windows);
        harness.state_mut().access = AccessoryAccess::Blocked;
        harness.run();
        for (label, is_disabled) in [("Straight", true), ("Diverging", true), ("Remove", false)] {
            let button = harness.get_by_role_and_label(Role::Button, label);
            assert_eq!(button.accesskit_node().is_disabled(), is_disabled);
        }
    }
}

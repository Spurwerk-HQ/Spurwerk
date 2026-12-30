// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The switch (design system 11 §12).

use eframe::egui::AsIdSalt;
use eframe::egui::IdSalt;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use eframe::egui::vec2;
use flieder_egui::inputs::Setting;
use spwk_ports_platform::api::Marked;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::kit::Kit;
use crate::option_row::MarkLook;
use crate::option_row::OptionRow;

/// A setting that is on or off and takes effect at once.
#[derive(Clone, Copy, Debug)]
#[must_use = "a switch does nothing until it is shown"]
pub struct Switch<'a> {
    key: IdSalt,
    label: &'a str,
    hint: Option<&'a str>,
}

impl<'a> Switch<'a> {
    /// A switch with a key that is unique among the elements beside it and the same in every
    /// frame. The label says what is so while it is on.
    pub fn new(key: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            hint: None,
        }
    }

    /// Sets a text below the switch that describes it.
    pub const fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    /// Adds the switch to `ui` and returns the other state once the user chooses it.
    pub fn show(self, ui: &mut Ui, kit: &Kit, marked: Marked) -> Option<Marked> {
        if kit.uses_standard_inputs() {
            let id = ui.make_persistent_id(self.key);
            let change = Setting::new(id, self.label)
                .with_hint(self.hint)
                .switch_response(ui, marked == Marked::Yes);
            if change.inner.is_some() {
                crate::focus::leave_other_field(ui, &change.response);
            }
            crate::focus::reveal_input(ui, &change.response);
            return change
                .inner
                .map(|enabled| if enabled { Marked::Yes } else { Marked::No });
        }
        let (toggled, other) = match marked {
            Marked::Yes => (Toggled::True, Marked::No),
            Marked::No => (Toggled::False, Marked::Yes),
        };
        let height = kit.length(LengthToken::SizeIconSmall);
        let row = OptionRow {
            id: ui.make_persistent_id(self.key),
            label: self.label,
            hint: self.hint,
            role: Role::Switch,
            toggled,
            mark_size: vec2(2.0 * height, height),
        };
        let is_chosen = row.show(ui, kit, |ui, look| paint(ui, kit, marked, look));
        is_chosen.then_some(other)
    }
}

/// A track with a thumb at its left end while off, and filled with the thumb at its right end
/// while on, so that the state shows without colour.
fn paint(ui: &Ui, kit: &Kit, marked: Marked, look: MarkLook) {
    let track = look.place;
    let radius = track.height() / 2.0;
    let thumb = radius - kit.length(LengthToken::Space1);
    let (centre, colour) = match marked {
        Marked::Yes => {
            if look.is_enabled {
                let fill = kit.colour(ColourToken::CheckFillChecked);
                ui.painter().rect_filled(track, radius, fill);
            }
            let centre = track.right_center() - vec2(radius, 0.0);
            (centre, ColourToken::CheckMark)
        }
        Marked::No => (track.left_center() + vec2(radius, 0.0), look.border),
    };
    let outline = kit.stroke(LengthToken::StrokeControl, look.border);
    ui.painter()
        .rect_stroke(track, radius, outline, StrokeKind::Inside);
    let colour = if look.is_enabled {
        colour
    } else {
        look.content
    };
    ui.painter()
        .circle_filled(centre, thumb, kit.colour(colour));
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::test_kit;
    use crate::test_kit::PLATFORMS;

    #[test]
    fn space_and_a_click_on_the_label_switch() {
        for platform in PLATFORMS {
            let mut harness = test_kit::harness(platform, Marked::No, |ui, kit, marked| {
                let switch = Switch::new("motion", "Reduce motion").hint("Nothing slides");
                if let Some(chosen) = switch.show(ui, kit, *marked) {
                    *marked = chosen;
                }
            });
            harness.key_press(Key::Tab);
            harness.run();
            harness.key_press(Key::Space);
            harness.run();
            assert_eq!(*harness.state(), Marked::Yes);
            let node = harness.get_by_role_and_label(Role::Switch, "Reduce motion");
            assert_eq!(node.accesskit_node().toggled(), Some(Toggled::True));
            let description = node.accesskit_node().description();
            assert_eq!(description.as_deref(), Some("Nothing slides"));
            node.click();
            harness.run();
            assert_eq!(*harness.state(), Marked::No);
        }
    }
}

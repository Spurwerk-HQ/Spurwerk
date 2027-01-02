// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Event;
use eframe::egui::Modifiers;
use eframe::egui::PointerButton;
use eframe::egui::pos2;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::dialog::Dialog;
use crate::emergency_stop_control::EmergencyStopControl;
use crate::platform::Platform;
use crate::safety_row::SafetyPlaces;
use crate::safety_row::show_safety_row;
use crate::test_kit::focused;
use crate::test_kit::harness;

/// What a test shows and sees.
#[derive(Default)]
struct Shown {
    focus: StopBandFocus,
    is_released: bool,
    /// What follows the release.
    after: After,
    below: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum After {
    #[default]
    Nothing,
    /// A band that says what is left to do.
    Warning,
}

fn open(shown: Shown) -> Harness<'static, Shown> {
    harness(Platform::Windows, shown, |ui, kit, shown| {
        show_safety_row(ui, kit, SafetyPlaces::Beside, |ui| {
            EmergencyStopControl::new("Stop", "Stop active", "").show(ui, kit)
        });
        if !shown.is_released {
            let line = |text: &str, progress| StopLine {
                text: text.to_owned(),
                progress,
            };
            let lines = [
                line("One: sent", StopProgress::Awaited),
                line("Two: confirmed", StopProgress::Confirmed),
                line("Three: lost", StopProgress::Lost),
            ];
            let band = StopBand::new("Emergency stop", "Stopped", &lines)
                .outcome(StopOutcome::Unconfirmed, "Trains may run")
                .release("Release");
            shown.is_released = band.show(ui, kit, shown.focus);
        } else if shown.after == After::Warning {
            let band = StopBand::new("Emergency stop", "Not confirmed", &[]).close("Close");
            if band.show(ui, kit, StopBandFocus::Left) {
                shown.after = After::Nothing;
            }
        }
        shown.below = ui.cursor().top();
        let _outcome = Dialog::<()>::new("dialog", "Question", "Cancel").show(ui, kit, |_| {});
    })
}

#[test]
fn announces_the_stop_and_what_every_backend_does() {
    let harness = open(Shown::default());
    harness.get_by_role_and_label(Role::Group, "Emergency stop");
    for (text, live) in [
        ("Stopped", Live::Assertive),
        ("Trains may run", Live::Polite),
        ("One: sent", Live::Polite),
        ("Two: confirmed", Live::Polite),
        ("Three: lost", Live::Assertive),
    ] {
        let node = harness.get_by_value(text);
        assert_eq!(node.accesskit_node().live(), live, "{text}");
    }
    let band = harness.get_by_label("Emergency stop").rect();
    assert!(harness.state().below >= band.bottom());
}

#[test]
fn is_released_with_its_button_above_a_dialog() {
    let mut harness = open(Shown {
        focus: StopBandFocus::Taken,
        ..Shown::default()
    });
    harness.run();
    assert_eq!(focused(&harness).as_deref(), Some("Release"));
    harness.get_by_label("Release").click();
    harness.run();
    assert!(harness.state().is_released);
    assert!(harness.query_by_label("Emergency stop").is_none());
    assert_eq!(focused(&harness).as_deref(), Some("Stop"));
}

#[test]
fn says_what_is_left_to_do_until_the_user_closes_it() {
    let mut harness = open(Shown {
        is_released: true,
        after: After::Warning,
        ..Shown::default()
    });
    let title = harness.get_by_value("Not confirmed");
    assert_eq!(title.accesskit_node().live(), Live::Assertive);
    assert!(harness.query_by_label("Release").is_none());
    harness.get_by_label("Close").click();
    harness.run();
    assert!(harness.query_by_label("Emergency stop").is_none());
    assert_eq!(focused(&harness).as_deref(), Some("Stop"));
}

#[test]
fn a_double_click_on_the_release_leaves_the_warning_open() {
    let mut harness = open(Shown {
        after: After::Warning,
        ..Shown::default()
    });
    // The harness gives every event a frame of a quarter of a second.
    harness
        .ctx
        .options_mut(|options| options.input_options.max_double_click_delay = 10.0);
    let release = harness.get_by_label("Release").rect();
    let place = pos2(release.right() - 4.0, release.center().y);
    for _ in 0..2 {
        for pressed in [true, false] {
            harness.event(Event::PointerMoved(place));
            harness.event(Event::PointerButton {
                pos: place,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
            harness.step();
        }
    }
    assert!(harness.state().is_released);
    let close = harness.get_by_label("Close").rect();
    assert!(close.contains(place), "{close:?} {place:?}");
    assert_eq!(harness.state().after, After::Warning);
}

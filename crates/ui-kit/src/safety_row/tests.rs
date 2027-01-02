// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Shape;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::emergency_stop_control::EmergencyStopControl;
use crate::emergency_stop_control::StopState;
use crate::test_kit;
use crate::track_power_control::PowerLabel;
use crate::track_power_control::PowerState;
use crate::track_power_control::TrackPowerControl;

const LABELS: [(&str, [&str; 6]); 2] = [
    ("Stop", ["Off", "On", "On…", "Off…", "Part", "?"]),
    ("Halt", ["Aus", "Ein", "Ein…", "Aus…", "Teil", "?"]),
];

#[test]
fn full_size_short_labels_fit_the_smallest_main_window() {
    for (stop, states) in LABELS {
        for (index, state) in PowerState::ALL.into_iter().enumerate() {
            let kit = test_kit::touch_kit().with_text_scale(3.0);
            let name = "Emergency stop active";
            let labels = move |power| {
                let position = PowerState::ALL
                    .iter()
                    .position(|one| *one == power)
                    .unwrap();
                PowerLabel {
                    full: format!("Track power {power:?}"),
                    short: format!("Power {power:?}"),
                    compact: states[position].to_owned(),
                }
            };
            let mut harness = test_kit::harness_with(kit, (), move |ui, kit, ()| {
                let power = TrackPowerControl::least_width(ui, kit, labels);
                let control = EmergencyStopControl::new("Emergency stop", name, "Shift+Esc")
                    .state(StopState::Triggered)
                    .short_label(stop)
                    .fit(ui, kit, power);
                let width = ui.available_width() - safety_gap(kit) - control.width(ui, kit);
                let places = if power <= width {
                    SafetyPlaces::Beside
                } else {
                    SafetyPlaces::Below
                };
                show_safety_row(ui, kit, places, |ui| {
                    let room = match places {
                        SafetyPlaces::Beside => width,
                        SafetyPlaces::Below => ui.available_width(),
                    };
                    TrackPowerControl::new("Track power", state).show(ui, kit, room, labels);
                    control.show(ui, kit);
                });
            });
            for width in [400.0, 320.0] {
                harness.set_size(vec2(width, 300.0));
                harness.run();
                let window = harness.ctx.content_rect();
                let stop_rect = harness.get_by_label(name).rect();
                let power_rect = harness.get_by_label("Track power").rect();
                assert_eq!(harness.get_by_value(&labels(state).full).rect(), power_rect);
                if width >= 400.0 {
                    assert!(stop_rect.left() - power_rect.right() >= 16.0);
                } else {
                    assert!(stop_rect.top() - power_rect.bottom() >= 12.0);
                }
                assert!(stop_rect.width() >= 144.0);
                for (label, target) in [(stop, stop_rect), (states[index], power_rect)] {
                    assert!(window.contains_rect(target), "{label} {target:?}");
                    assert_eq!(target.height(), 84.0);
                    let letters = harness
                        .output()
                        .shapes
                        .iter()
                        .find_map(|clipped| {
                            let Shape::Text(text) = &clipped.shape else {
                                return None;
                            };
                            (text.galley.text() == label).then_some(text)
                        })
                        .unwrap();
                    let bounds = Rect::from_min_size(letters.pos, letters.galley.size());
                    assert!(
                        target.contains_rect(bounds),
                        "{label} {bounds:?} in {target:?}"
                    );
                    assert!(letters.galley.size().y >= 60.0);
                }
            }
        }
    }
}

/// A language pack decides how long the labels are.
#[test]
fn no_label_pushes_a_control_out_of_the_window() {
    let long = "Long label ".repeat(200);
    let long_stop = "Long stop ".repeat(200);
    for (stop_label, power_label) in [
        (long_stop.as_str(), "On"),
        ("Stop", &long),
        (&long_stop, &long),
    ] {
        for has_power in [true, false] {
            let labels = |_| PowerLabel {
                full: power_label.to_owned(),
                short: power_label.to_owned(),
                compact: power_label.to_owned(),
            };
            let mut harness = test_kit::harness_with(test_kit::touch_kit(), (), |ui, kit, ()| {
                let power = if has_power {
                    TrackPowerControl::least_width(ui, kit, labels)
                } else {
                    0.0
                };
                let control = EmergencyStopControl::new(stop_label, stop_label, "Shift+Esc")
                    .short_label(stop_label)
                    .fit(ui, kit, power);
                let width = ui.available_width() - safety_gap(kit) - control.width(ui, kit);
                let (places, room) = if power <= width {
                    (SafetyPlaces::Beside, width)
                } else {
                    (SafetyPlaces::Below, ui.available_width())
                };
                show_safety_row(ui, kit, places, |ui| {
                    if has_power {
                        TrackPowerControl::new("Track power", PowerState::On)
                            .show(ui, kit, room, labels);
                    }
                    control.show(ui, kit);
                });
            });
            harness.set_size(vec2(400.0, 300.0));
            harness.run();
            let window = harness.ctx.content_rect();
            let stop = harness.get_by_label(stop_label).rect();
            assert!(window.contains_rect(stop), "{stop:?}");
            if has_power {
                let power = harness.get_by_label("Track power").rect();
                assert!(window.contains_rect(power), "{power:?}");
                assert!(!power.intersects(stop), "{power:?} {stop:?}");
            }
        }
    }
}

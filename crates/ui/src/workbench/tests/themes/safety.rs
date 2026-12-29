// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Safety controls and announcements at maximum zoom.

use spwk_hal::api::TrackPower;

use super::super::operation::operate;
use super::*;

fn large_window(language: &str, factor: f32, station: &FakeStation) -> Window {
    let reports = Reports::default();
    let start = Start {
        reports: reports.clone(),
        size: smallest(2.0),
        preferences: in_language(language),
        ..Start::default()
    };
    let mut window = operate(station, TrackPowerSupport::Switched, start);
    reports.send(
        &mut window,
        PlatformLook {
            text_scale: TextScale::new(factor),
            ..LIGHT
        },
    );
    window
}

fn interrupt_station(station: &FakeStation, window: &mut Window) {
    window.press(Modifiers::NONE, Key::Pause);
    window.settle();
    station.cut();
    window.settle();
    window.press(Modifiers::NONE, Key::Pause);
    window.settle();
}

#[test]
fn the_safety_controls_stay_visible_with_large_system_text_and_maximum_zoom() {
    for language in LANGUAGES {
        for factor in [2.25, 3.0] {
            let station = FakeStation::new(TrackPower::Off);
            let mut window = large_window(language, factor, &station);
            for state in ["emergency-stop", "emergency-stop-active"] {
                if state == "emergency-stop-active" {
                    window.press(Modifiers::NONE, Key::Pause);
                    window.settle();
                }
                let inside = window.harness.ctx.content_rect();
                let rect = |name| window.harness.get_by_label(&window.text(name)).rect();
                let stop = rect(state);
                let power = rect("track-power");
                assert!(
                    inside.contains_rect(stop)
                        && inside.contains_rect(power)
                        && !stop.intersects(power),
                    "{language} {factor} {state} {inside:?} {stop:?} {power:?}"
                );
                if state == "emergency-stop-active" {
                    let release = rect("emergency-stop-release");
                    assert!(
                        inside.contains_rect(release)
                            && !release.intersects(stop)
                            && !release.intersects(power),
                        "{language} {factor} {release:?}"
                    );
                    check_reports(&mut window, release, inside);
                }
            }
        }
    }
}

fn check_reports(window: &mut Window, release: Rect, inside: Rect) {
    let details = window.text("emergency-stop-details");
    let title = window.text("emergency-stop-cause-shortcut");
    let outcome = window.text("emergency-stop-complete");
    let short = window.text("emergency-stop-confirmed-short");
    let button = window.text("emergency-stop-release");
    let reports = window.harness.get_by_label(&details).rect();
    let result = window.harness.get_by_value(&short).rect();
    let start = window.harness.get_by_value(&title).rect();
    window.harness.get_by_value(&outcome);
    assert!(
        inside.contains_rect(reports)
            && inside.contains_rect(result)
            && !reports.intersects(release)
            && !result.intersects(release),
        "{inside:?} {reports:?} {result:?} {release:?}"
    );
    window.tab_to(&button);
    window.press(Modifiers::SHIFT, Key::Tab);
    assert_eq!(window.focused(), Some(details));
    window.press(Modifiers::NONE, Key::PageDown);
    window.settle();
    let next = window.harness.get_by_value(&title).rect();
    assert!(next.top() < start.top(), "{next:?} {start:?}");
    assert_eq!(window.harness.get_by_value(&short).rect(), result);
    assert_eq!(window.harness.get_by_label(&button).rect(), release);
    window.press(Modifiers::NONE, Key::PageUp);
    window.settle();
    assert_eq!(window.harness.get_by_value(&title).rect(), start);
}

#[test]
fn the_unconfirmed_warning_and_its_action_stay_visible_at_maximum_text_scale() {
    for language in LANGUAGES {
        let station = FakeStation::new(TrackPower::Off);
        let mut window = large_window(language, 3.0, &station);
        interrupt_station(&station, &mut window);
        let unconfirmed = window.text("emergency-stop-unconfirmed");
        window.harness.get_by_value(&unconfirmed);
        check_warning(&window, "emergency-stop-release");
        window
            .harness
            .get_by_label(&window.text("emergency-stop-release"))
            .click();
        window.settle();
        check_warning(&window, "emergency-stop-close-warning");
    }
}

fn check_warning(window: &Window, action: &'static str) {
    let area = window.harness.ctx.content_rect();
    let action = window.harness.get_by_label(&window.text(action)).rect();
    let details = window
        .harness
        .get_by_label(&window.text("emergency-stop-details"))
        .rect();
    let status = window
        .harness
        .get_by_value(&window.text("emergency-stop-pending-short"))
        .rect();
    assert!(
        area.contains_rect(action)
            && area.contains_rect(status)
            && area.contains_rect(details)
            && !status.intersects(action)
            && !details.intersects(action),
        "{area:?} {action:?} {status:?} {details:?}"
    );
}

#[cfg(windows)]
#[test]
fn compact_stop_look() {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = large_window("de-DE", 3.0, &station);
    draw_alone(|| window.harness.snapshot("compact-controls"));
    interrupt_station(&station, &mut window);
    draw_alone(|| window.harness.snapshot("compact-stop"));
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::{PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase};
use spwk_theme::api::LengthToken;

use super::*;

const PRECISE: PlatformLook = PlatformLook {
    input: InputCapabilities::Precise,
    ..LIGHT
};
const HYBRID: PlatformLook = PlatformLook {
    input: InputCapabilities::Hybrid,
    ..LIGHT
};

fn height(window: &Window) -> f32 {
    window.harness.state().kit.length(LengthToken::SizeControl)
}

fn touch(phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch {
        device_id: TouchDeviceId(1),
        id: TouchId(1),
        phase,
        pos,
        force: None,
    }
}

#[test]
fn a_touch_outweighs_a_stale_report_until_the_device_is_removed() {
    for (initial, expected) in [(Some(PRECISE), 36.0), (Some(LIGHT), 36.0), (None, 36.0)] {
        let mut window = Start {
            platform: Platform::Linux,
            look: initial,
            ..Start::default()
        }
        .open();
        let requests = window.looks.asks.get();
        assert_eq!(height(&window), expected);
        for phase in [TouchPhase::Start, TouchPhase::End] {
            window.harness.event(touch(phase, Pos2::ZERO));
            window.harness.run();
            assert_eq!(height(&window), 48.0);
        }
        assert_eq!(window.looks.asks.get(), requests + 1);
        window.report(PlatformLook {
            cursor_width: Some(5),
            ..PRECISE
        });
        assert_eq!(height(&window), 48.0);
        window.report(HYBRID);
        window.report(PRECISE);
        assert_eq!(height(&window), 36.0);
        assert!(window.saved.borrow().is_empty());
    }
}

fn file_button(window: &Window) -> Rect {
    window
        .harness
        .get_by_role_and_label(Role::MenuItem, "File")
        .rect()
}

#[test]
fn a_report_arriving_with_a_touch_keeps_the_displayed_target_for_the_press() {
    for (initial, report) in [
        (None, PRECISE),
        (Some(LIGHT), PRECISE),
        (Some(PRECISE), HYBRID),
    ] {
        let mut window = Start {
            platform: Platform::Linux,
            look: initial,
            ..Start::default()
        }
        .open();
        window.harness.run();
        let displayed = file_button(&window);
        let pos = Pos2::new(displayed.right() - 1.0, displayed.center().y);
        window.looks.look.set(Some(report));
        window.harness.input_mut().events.extend([
            Event::PointerMoved(pos),
            touch(TouchPhase::Start, pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ]);
        window.harness.step();
        assert_eq!(
            window
                .harness
                .ctx
                .input(|input| input.pointer.press_origin()),
            Some(pos)
        );
        assert_eq!(file_button(&window), displayed, "{initial:?} to {report:?}");
        assert_eq!(height(&window), 48.0);
        window.harness.input_mut().events.extend([
            touch(TouchPhase::End, pos),
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
        ]);
        window.harness.run();
        window.harness.get_by_role_and_label(Role::MenuItem, "New");
    }
}

#[test]
fn a_touch_in_a_floating_window_preserves_explicit_compact_on_hybrid() {
    let mut preferences = docking::objects_float();
    preferences.look.control_size = ControlSize::Compact;
    let (mut window, children) = desktop::open_with(Start {
        preferences,
        platform: Platform::Linux,
        look: Some(PRECISE),
        ..Start::default()
    });
    let requests = window.looks.asks.get();
    assert_eq!(height(&window), 32.0);
    children
        .borrow_mut()
        .get_mut("Objects – Spurwerk")
        .unwrap()
        .events
        .push(touch(TouchPhase::Start, Pos2::new(50.0, 50.0)));
    window.harness.step();
    window.harness.run();
    assert_eq!(height(&window), 32.0);
    assert_eq!(window.looks.asks.get(), requests + 1);
    window.looks.intermediate.set(Some(HYBRID));
    window.harness.step();
    assert_eq!(height(&window), 32.0);
    assert!(window.saved.borrow().is_empty());
}

#[test]
fn saved_touch_survives_without_touch_and_returns_after_confirmation() {
    let mut host = start(LIGHT);
    host.preferences.look.control_size = ControlSize::Touch;
    let mut window = host.open();
    assert_eq!(height(&window), 36.0);
    for (report, target) in [
        (PRECISE, 36.0),
        (HYBRID, 48.0),
        (LIGHT, 36.0),
        (HYBRID, 48.0),
        (PRECISE, 36.0),
    ] {
        window.report(report);
        assert_eq!(height(&window), target);
        assert!(window.saved.borrow().is_empty());
    }
}

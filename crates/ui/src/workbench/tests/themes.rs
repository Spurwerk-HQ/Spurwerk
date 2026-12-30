// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Theme as SystemTheme;
use spwk_ports_platform::api::ColourScheme;
use spwk_ports_platform::api::ContrastColours;
use spwk_ports_platform::api::ControlSize;
use spwk_ports_platform::api::InputCapabilities;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformLook;
use spwk_ports_platform::api::PlatformMotion;
use spwk_ports_platform::api::PlatformScheme;
use spwk_ports_platform::api::TextScale;
use spwk_theme::api::DurationToken;
use spwk_theme::api::Mode;
use spwk_theme::api::TextToken;

use super::*;
use crate::look::PlatformLooks;

mod touch;

const LIGHT: PlatformLook = PlatformLook {
    input: InputCapabilities::Unknown,
    scheme: PlatformScheme::Prefers(ColourScheme::Light),
    contrast: PlatformContrast::Normal,
    motion: PlatformMotion::Full,
    text_scale: TextScale::NORMAL,
    cursor_width: None,
};

/// The colours of the contrast theme "Aquatic" as an example.
const CONTRAST: PlatformContrast = PlatformContrast::Colours(ContrastColours {
    window: [0x20, 0x20, 0x20],
    window_text: [0xFF, 0xFF, 0xFF],
    hot_light: [0x75, 0xE9, 0xFC],
    grey_text: [0xA6, 0xA6, 0xA6],
    highlight: [0x8E, 0xE3, 0xF0],
    highlight_text: [0x26, 0x3B, 0x50],
    button_face: [0x20, 0x20, 0x20],
    button_text: [0xFF, 0xFF, 0xFF],
});

#[derive(Clone, Debug, Default)]
pub(super) struct Reports {
    look: Rc<Cell<Option<PlatformLook>>>,
    intermediate: Rc<Cell<Option<PlatformLook>>>,
    requests: Rc<Cell<u32>>,
}

impl PlatformLooks for Reports {
    fn on_change(&mut self, _notify: Box<dyn Fn() + Send + Sync>) {}

    fn latest(&mut self) -> Option<PlatformLook> {
        self.look.get()
    }

    fn for_each_report(&mut self, visit: &mut dyn FnMut(PlatformLook)) {
        if let Some(report) = self.intermediate.take() {
            visit(report);
        }
        if let Some(report) = self.latest() {
            visit(report);
        }
    }

    fn ask(&mut self) {
        self.requests.set(self.requests.get() + 1);
    }
}

impl Reports {
    fn send(&self, window: &mut Window, look: PlatformLook) {
        self.look.set(Some(look));
        window.harness.run();
    }
}

#[test]
fn the_size_choice_returns_after_a_touch_device_disconnects() {
    use spwk_theme::api::LengthToken;

    let precise = PlatformLook {
        input: InputCapabilities::Precise,
        ..LIGHT
    };
    let hybrid = PlatformLook {
        input: InputCapabilities::Hybrid,
        ..LIGHT
    };
    let reports = Reports::default();
    reports.look.set(Some(precise));
    let mut window = Start {
        platform: Platform::Linux,
        reports: reports.clone(),
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Comma);
    window.tab_to("Automatic · Comfortable");
    window.press(Modifiers::NONE, Key::ArrowRight);
    let height = |window: &Window| window.harness.state().kit.length(LengthToken::SizeControl);
    assert_eq!(window.focused().as_deref(), Some("Compact"));
    assert_eq!(height(&window), 36.0);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(height(&window), 32.0);
    reports.send(&mut window, hybrid);
    assert_eq!(height(&window), 32.0);
    assert_eq!(window.focused().as_deref(), Some("Compact"));
    assert_eq!(
        window.saved.borrow().last().unwrap().control_size,
        ControlSize::Compact
    );
    reports.send(&mut window, precise);
    assert_eq!(height(&window), 32.0);
    window.press(Modifiers::NONE, Key::ArrowLeft);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(
        window.saved.borrow().last().unwrap().control_size,
        ControlSize::Automatic
    );
    assert_eq!(height(&window), 36.0);
}

#[test]
fn the_window_follows_native_contrast_changes_without_saving_a_choice() {
    let reports = Reports::default();
    reports.look.set(Some(LIGHT));
    let mut window = Start {
        reports: reports.clone(),
        ..Start::default()
    }
    .open();
    assert_eq!(window.harness.state().kit.theme().mode(), Mode::Light);
    window.harness.input_mut().system_theme = Some(SystemTheme::Light);
    for scheme in [ColourScheme::Dark, ColourScheme::Light] {
        reports.send(
            &mut window,
            PlatformLook {
                scheme: PlatformScheme::Prefers(scheme),
                contrast: PlatformContrast::High,
                ..LIGHT
            },
        );
        let theme = window.harness.state().kit.theme();
        assert_eq!(theme.mode(), Mode::HighContrast);
        assert_eq!(theme.is_light(), scheme == ColourScheme::Light);
    }
    reports.send(
        &mut window,
        PlatformLook {
            contrast: CONTRAST,
            motion: PlatformMotion::Reduced,
            ..LIGHT
        },
    );
    let theme = window.harness.state().kit.theme();
    assert_eq!(theme.mode(), Mode::HighContrast);
    assert!(theme.duration(DurationToken::MotionNormal).is_zero());
    let ground = window.harness.ctx.global_style().visuals.panel_fill;
    assert_eq!([ground.r(), ground.g(), ground.b()], [0x20, 0x20, 0x20]);
    reports.send(&mut window, LIGHT);
    let theme = window.harness.state().kit.theme();
    assert_eq!(theme.mode(), Mode::Light);
    assert!(!theme.duration(DurationToken::MotionNormal).is_zero());
    reports.send(
        &mut window,
        PlatformLook {
            scheme: PlatformScheme::NoPreference,
            ..LIGHT
        },
    );
    assert_eq!(window.harness.state().kit.theme().mode(), Mode::Dark);
    reports.send(&mut window, PlatformLook::default());
    assert_eq!(window.harness.state().kit.theme().mode(), Mode::Light);
    assert!(window.saved.borrow().is_empty());
}

#[test]
fn a_fixed_theme_keeps_its_colours_and_follows_motion_text_and_cursor_changes() {
    let reports = Reports::default();
    let mut window = Start {
        reports: reports.clone(),
        preferences: Preferences {
            theme: Some("light".to_owned()),
            ..Preferences::default()
        },
        ..Start::default()
    }
    .open();
    let initial = window.harness.ctx.global_style().visuals.panel_fill;
    let size = window.harness.state().kit.font(TextToken::Body).size;
    reports.send(
        &mut window,
        PlatformLook {
            contrast: CONTRAST,
            motion: PlatformMotion::Reduced,
            text_scale: TextScale::new(1.5),
            cursor_width: Some(9),
            ..LIGHT
        },
    );
    let kit = &window.harness.state().kit;
    assert_eq!(kit.theme().mode(), Mode::Light);
    assert_eq!(
        window.harness.ctx.global_style().visuals.panel_fill,
        initial
    );
    assert!(kit.theme().duration(DurationToken::MotionNormal).is_zero());
    assert_eq!(kit.font(TextToken::Body).size, size * 1.5);
    assert_eq!(
        window
            .harness
            .ctx
            .global_style()
            .visuals
            .text_cursor
            .stroke
            .width,
        9.0
    );
    assert_eq!(window.harness.ctx.zoom_factor(), 1.0);
    assert!(window.saved.borrow().is_empty());
}

#[test]
fn a_late_x11_text_scale_is_removed_from_display_zoom_only_once() {
    let reports = Reports::default();
    let mut window = Start {
        platform: Platform::Linux,
        reports: reports.clone(),
        ..Start::default()
    }
    .open();
    window.harness.state_mut().take_text_out_of_display();
    for factor in [1.25, 2.0] {
        reports.send(
            &mut window,
            PlatformLook {
                text_scale: TextScale::new(factor),
                ..LIGHT
            },
        );
        assert_eq!(window.harness.ctx.zoom_factor(), 1.0 / 1.25);
    }
    let before = reports.requests.get();
    window
        .harness
        .input_mut()
        .events
        .push(Event::WindowFocused(true));
    window.harness.run();
    assert!(reports.requests.get() > before);
}

#[test]
fn the_system_choice_follows_the_desktop_and_falls_back_to_dark() {
    let mut window = Start::default().open();
    for (signal, expected) in [
        (None, Mode::Dark),
        (Some(SystemTheme::Light), Mode::Light),
        (Some(SystemTheme::Dark), Mode::Dark),
        (Some(SystemTheme::Light), Mode::Light),
        (None, Mode::Dark),
    ] {
        window.harness.input_mut().system_theme = signal;
        window.harness.run();
        let kit = &window.harness.state().kit;
        assert_eq!(kit.theme().mode(), expected);
        let background = window
            .harness
            .output()
            .shapes
            .iter()
            .filter_map(|clipped| {
                let Shape::Rect(shape) = &clipped.shape else {
                    return None;
                };
                Some(shape)
            })
            .max_by(|a, b| a.rect.area().total_cmp(&b.rect.area()))
            .map(|shape| shape.fill);
        assert_eq!(background, Some(kit.colour(ColourToken::SurfaceWindow)));
    }
    assert_eq!(window.saved.borrow().len(), 0);
}

#[test]
fn a_fixed_choice_survives_system_changes_until_the_user_resumes_following() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Comma);
    window.tab_to("Theme");
    window.press(Modifiers::NONE, Key::Space);
    for name in [
        "System",
        "Dark",
        "Light",
        "Dimmed",
        "High contrast dark",
        "High contrast light",
    ] {
        window
            .harness
            .get_by_role_and_label(Role::ListBoxOption, name);
    }
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Enter);
    window.harness.input_mut().system_theme = Some(SystemTheme::Light);
    window.harness.run();
    assert_eq!(window.harness.state().kit.theme().mode(), Mode::Dark);
    assert_eq!(
        window.saved.borrow().last().unwrap().theme.as_deref(),
        Some("dark")
    );
    window.press(Modifiers::NONE, Key::Space);
    window.press(Modifiers::NONE, Key::Home);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.saved.borrow().last().unwrap().theme, None);
    assert_eq!(window.harness.state().kit.theme().mode(), Mode::Light);
}

#[test]
fn the_user_can_replace_a_missing_pack_with_dark() {
    let mut window = Start {
        platform: Platform::Linux,
        preferences: Preferences {
            theme: Some("absent".to_owned()),
            ..Preferences::default()
        },
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Comma);
    window.tab_to("Theme");
    window.press(Modifiers::NONE, Key::Space);
    window
        .harness
        .get_by_role_and_label(Role::ListBoxOption, "Dark")
        .click();
    window.harness.run();
    assert_eq!(
        window.saved.borrow().last().unwrap().theme.as_deref(),
        Some("dark")
    );
}

mod safety;

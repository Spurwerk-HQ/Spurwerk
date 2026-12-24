// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The window follows the appearance settings of the platform.

use spwk_ports_platform::api::ColourScheme;
use spwk_ports_platform::api::ContrastColours;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformMotion;
use spwk_ports_platform::api::TextScale;
use spwk_theme::api::DurationToken;
use spwk_theme::api::Mode;
use spwk_theme::api::TextToken;

use super::*;

const LIGHT: PlatformLook = PlatformLook {
    scheme: Some(ColourScheme::Light),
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

/// A window of Linux, where a shortcut opens the settings.
fn start(look: PlatformLook) -> Start {
    Start {
        platform: Platform::Linux,
        look: Some(look),
        ..Start::default()
    }
}

impl Window {
    fn report(&mut self, look: PlatformLook) {
        self.looks.look.set(Some(look));
        self.harness.run();
    }

    fn kit(&self) -> &Kit {
        &self.harness.state().kit
    }

    fn look(&self) -> LookPreferences {
        self.saved.borrow().last().unwrap().look.clone()
    }
}

#[test]
fn the_open_window_changes_with_the_platform() {
    let mut window = start(LIGHT).open();
    assert!(window.kit().theme().is_light());
    window.report(PlatformLook {
        scheme: Some(ColourScheme::Dark),
        ..LIGHT
    });
    assert!(!window.kit().theme().is_light());
    window.report(PlatformLook {
        contrast: CONTRAST,
        motion: PlatformMotion::Reduced,
        ..LIGHT
    });
    let theme = window.kit().theme();
    assert_eq!(theme.mode(), Mode::HighContrast);
    assert!(theme.duration(DurationToken::MotionNormal).is_zero());
    let ground = window.harness.ctx.global_style().visuals.panel_fill;
    assert_eq!([ground.r(), ground.g(), ground.b()], [0x20, 0x20, 0x20]);
}

#[test]
fn larger_text_leaves_the_rest_at_its_size() {
    let mut window = start(LIGHT).open();
    window.report(PlatformLook {
        text_scale: TextScale::new(1.5),
        cursor_width: Some(9),
        ..LIGHT
    });
    let context = &window.harness.ctx;
    assert_eq!(window.kit().font(TextToken::Body).size, 21.0);
    assert_eq!(context.zoom_factor(), 1.0);
    let cursor = context.global_style().visuals.text_cursor;
    assert_eq!(cursor.stroke.width, 9.0);
}

#[test]
fn a_display_with_the_text_scale_in_it_is_scaled_back() {
    let large = PlatformLook {
        text_scale: TextScale::new(1.25),
        ..LIGHT
    };
    let mut window = start(large).open();
    let workbench = window.harness.state_mut();
    workbench.take_text_out_of_display();
    assert_eq!(workbench.zoom(), 1.0 / 1.25);
    window.report(PlatformLook {
        text_scale: TextScale::new(2.0),
        ..LIGHT
    });
    let context = &window.harness.ctx;
    assert_eq!(
        context.zoom_factor(),
        1.0 / 1.25,
        "the display keeps its scale"
    );
    assert_eq!(window.kit().font(TextToken::Body).size, 28.0);
}

#[test]
fn the_window_asks_again_when_it_gets_the_focus() {
    let mut window = start(LIGHT).open();
    let before = window.looks.asks.get();
    for is_focused in [false, true] {
        window.harness.event(Event::WindowFocused(is_focused));
        window.harness.run();
    }
    assert_eq!(window.looks.asks.get(), before + 1);
}

#[test]
fn the_settings_offer_a_theme_for_light_and_one_for_dark() {
    let mut window = start(LIGHT).open();
    window.open_settings("settings-appearance");
    let light = ["Light", "High contrast light"];
    assert_eq!(window.options("settings-light-theme"), light);
    let dark = ["Dark", "Dimmed", "High contrast dark"];
    assert_eq!(window.options("settings-dark-theme"), dark);
    window.pick_text("Dark theme", "Dimmed");
    assert_eq!(window.look().dark_theme.as_deref(), Some("dimmed"));
    assert!(window.kit().theme().is_light());

    window.click_on(Role::Switch, "Follow the look of the system");
    assert_eq!(window.look().following, Following::Off);
    assert!(!window.kit().theme().is_light());
    window.pick_text("Theme", "High contrast light");
    assert!(window.kit().theme().is_light());
    window.click_on(Role::Switch, "Reduce motion");
    let theme = window.kit().theme();
    assert!(theme.duration(DurationToken::MotionNormal).is_zero());
    let tooltip = theme.duration(DurationToken::DelayTooltip);
    assert!(!tooltip.is_zero());
}

#[test]
fn everything_can_be_reached_with_the_largest_text() {
    for language in LANGUAGES {
        for factor in [0.5, 2.25, 3.0] {
            let look = PlatformLook {
                text_scale: TextScale::new(factor),
                ..LIGHT
            };
            let mut window = Start {
                preferences: in_language(language),
                ..start(look)
            }
            .open();
            window.press(Modifiers::COMMAND, Key::Comma);
            let content = window.harness.ctx.content_rect();
            for _ in 0..20 {
                window.press(Modifiers::NONE, Key::Tab);
                let focused = window.harness.get_by(is_focused);
                let is_visible = content.contains_rect(focused.rect());
                assert!(is_visible, "{language} at {factor}: {focused:?}");
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn system_contrast_looks_as_agreed() {
    let mut window = start(PlatformLook {
        contrast: CONTRAST,
        ..LIGHT
    })
    .open();
    window.open_settings("settings-appearance");
    window.harness.get_by_label("Reduce motion").hover();
    window.harness.run();
    window.harness.snapshot("theme-system-contrast");
}

#[cfg(windows)]
#[test]
fn large_text_looks_as_agreed() {
    let mut window = Start {
        preferences: in_language("de-DE"),
        ..start(PlatformLook {
            text_scale: TextScale::new(2.25),
            ..LIGHT
        })
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Comma);
    window.pick("settings-pages", "settings-appearance");
    window.harness.snapshot("large-text");
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The window follows the appearance settings of the platform.

use spwk_ports_platform::api::ColourScheme;
use spwk_ports_platform::api::ContrastColours;
use spwk_ports_platform::api::ControlSize;
use spwk_ports_platform::api::InputCapabilities;
use spwk_ports_platform::api::PlatformContrast;
use spwk_ports_platform::api::PlatformMotion;
use spwk_ports_platform::api::PlatformScheme;
use spwk_ports_platform::api::TextScale;
use spwk_theme::api::DurationToken;
use spwk_theme::api::Mode;
use spwk_theme::api::TextToken;

use super::*;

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
    let mut window = start(precise).open();
    window.open_settings("settings-appearance");
    window.tab_to("Automatic · Comfortable");
    window.press(Modifiers::NONE, Key::ArrowRight);
    let height = |window: &Window| window.harness.state().kit.length(LengthToken::SizeControl);
    assert_eq!(window.focused().as_deref(), Some("Compact"));
    assert_eq!(height(&window), 36.0);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(height(&window), 32.0);
    window.report(hybrid);
    assert_eq!(height(&window), 48.0);
    assert_eq!(window.focused().as_deref(), Some("Compact"));
    assert_eq!(
        window.saved.borrow().last().unwrap().look.control_size,
        ControlSize::Compact
    );
    window.report(precise);
    assert_eq!(height(&window), 32.0);
    window.press(Modifiers::NONE, Key::ArrowLeft);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(
        window.saved.borrow().last().unwrap().look.control_size,
        ControlSize::Automatic
    );
    assert_eq!(height(&window), 36.0);
}

#[test]
fn the_open_window_changes_with_the_platform() {
    let mut window = start(LIGHT).open();
    assert!(window.kit().theme().is_light());
    window.report(PlatformLook {
        scheme: PlatformScheme::Prefers(ColourScheme::Dark),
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

#[test]
fn the_largest_text_is_not_cut_in_the_smallest_window() {
    for language in LANGUAGES {
        for factor in [2.25, 3.0] {
            let look = PlatformLook {
                text_scale: TextScale::new(factor),
                ..LIGHT
            };
            let mut window = Start {
                preferences: in_language(language),
                size: smallest(1.0),
                ..start(look)
            }
            .open();
            let case = format!("{language} with text at {factor}");
            assert_fits(&window, &case);
            for page in ["settings-general", "settings-appearance", "settings-saving"] {
                window.open_settings(page);
                assert_fits(&window, &format!("{case}, {page}"));
                window.press(Modifiers::NONE, Key::Escape);
            }
            window.open_settings("settings-shortcuts");
            for _ in 0..Command::all(&Workspace::ALL).len() + 3 {
                assert_fits(&window, &format!("{case}, shortcuts"));
                window.press(Modifiers::NONE, Key::Tab);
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
    draw_alone(|| window.harness.snapshot("theme-system-contrast"));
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
    draw_alone(|| window.harness.snapshot("large-text"));
}

#[test]
fn the_settings_say_what_the_platform_does_not_report() {
    let hint = |look: PlatformLook, following: Following, switch: &str| {
        let mut window = Start {
            preferences: Preferences {
                look: LookPreferences {
                    following,
                    ..LookPreferences::default()
                },
                ..Preferences::default()
            },
            ..start(look)
        }
        .open();
        window.open_settings("settings-appearance");
        let field = window.harness.get_by_role_and_label(Role::Switch, switch);
        field.accesskit_node().description().unwrap_or_default()
    };
    let follow = "Follow the look of the system";
    for following in [Following::On, Following::Off] {
        let silent = hint(PlatformLook::default(), following, follow);
        assert!(silent.contains("does not report light or dark"), "{silent}");
        assert!(silent.contains("does not report high contrast"), "{silent}");
    }
    let only_scheme = PlatformLook {
        contrast: PlatformContrast::Unreported,
        ..LIGHT
    };
    let partly = hint(only_scheme, Following::On, follow);
    assert!(partly.contains("Light or dark changes"), "{partly}");
    assert!(partly.contains("does not report high contrast"), "{partly}");
    let motion = hint(PlatformLook::default(), Following::On, "Reduce motion");
    assert!(motion.contains("does not report"), "{motion}");
    assert!(!hint(LIGHT, Following::On, follow).contains("not report"));
    assert_eq!(hint(LIGHT, Following::On, "Reduce motion"), "");
}

#[test]
fn safety_colours_that_the_system_makes_unreadable_are_replaced_with_a_notice() {
    let PlatformContrast::Colours(colours) = CONTRAST else {
        panic!("the example has colours");
    };
    for (window_colour, is_told) in [([0x20; 3], false), ([0x7F; 3], true)] {
        let mut window = start(PlatformLook {
            contrast: PlatformContrast::Colours(ContrastColours {
                window: window_colour,
                ..colours
            }),
            ..LIGHT
        })
        .open();
        window.open_settings("settings-appearance");
        let follow = "Follow the look of the system";
        let field = window.harness.get_by_role_and_label(Role::Switch, follow);
        let hint = field.accesskit_node().description().unwrap();
        assert_eq!(hint.contains("safety colours"), is_told, "{hint}");
    }
}

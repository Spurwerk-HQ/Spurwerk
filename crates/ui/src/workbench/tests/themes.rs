// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Theme as SystemTheme;
use spwk_theme::api::Mode;

use super::*;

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

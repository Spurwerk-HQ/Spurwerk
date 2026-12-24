// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menus in the window.

use spwk_ports_platform::api::TextScale;

use super::*;
use crate::menus;

#[test]
fn every_menu_item_can_be_reached_in_the_smallest_window() {
    for (scale, text) in [(2.0, 1.0), (1.0, 3.0)] {
        let look = PlatformLook {
            text_scale: TextScale::new(text),
            ..PlatformLook::default()
        };
        let window = Start {
            preferences: in_language("de-DE"),
            size: smallest(scale),
            look: Some(look),
            ..Start::default()
        };
        let mut window = window.open();
        let content = window.harness.ctx.content_rect();
        window.press(Modifiers::NONE, Key::F10);
        for menu in menus::contents(&Command::all(&Workspace::ALL)) {
            window.press(Modifiers::NONE, Key::ArrowDown);
            for _ in menu.1.iter().flatten() {
                let item = window.harness.get_by(is_focused);
                let place = item.rect();
                let is_seen = content.contains_rect(place);
                assert!(is_seen, "{item:?} at {place:?} in {content:?}");
                window.press(Modifiers::NONE, Key::ArrowDown);
            }
            window.press(Modifiers::NONE, Key::Escape);
            window.press(Modifiers::NONE, Key::ArrowRight);
        }
    }
}

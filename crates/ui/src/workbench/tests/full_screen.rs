// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Windows that fill a monitor and come back to it.

use eframe::egui::ViewportId;

use super::desktop::Screens;
use super::desktop::open_on;
use super::docking::objects_float;
use super::*;
use crate::docking::monitor::ChosenMonitor;

const LEFT: Monitor = Monitor {
    position: [-1920.0, 0.0],
    size: [1920.0, 1080.0],
    scale: 1.0,
    refresh_rate: Some(60.0),
};
const MAIN: Monitor = Monitor {
    position: [0.0, 0.0],
    size: [2560.0, 1440.0],
    scale: 1.0,
    refresh_rate: Some(144.0),
};

impl Window {
    fn open_on(preferences: Preferences, monitors: &[Monitor]) -> Self {
        let start = Start {
            preferences,
            monitors: monitors.to_vec(),
            ..Start::default()
        };
        let mut window = start.open();
        window.harness.run();
        window
    }

    /// The monitors that windows fill, the main window first.
    fn screens(&self) -> (Option<usize>, Vec<usize>) {
        let plugin = self.harness.ctx.plugin::<Screens>();
        let mut screens = plugin.lock().0.clone();
        let main = screens.remove(&ViewportId::ROOT);
        (main, screens.into_values().collect())
    }

    fn screen(&self) -> Option<usize> {
        self.screens().0
    }

    /// The monitor that the preferences hold after the last save.
    fn saved_screen(&mut self) -> Option<ChosenMonitor> {
        while self.harness.state().changed_at.is_some() {
            self.harness.step();
        }
        let saved = self.saved.borrow();
        saved.last().and_then(|saved| saved.full_screen)
    }
}

#[test]
fn with_one_monitor_the_window_fills_it_at_once() {
    let mut window = Window::open_on(Preferences::default(), &[MAIN]);
    window.press(Modifiers::NONE, Key::F11);
    assert_eq!(window.screen(), Some(0));
    assert_eq!(window.saved_screen(), Some(ChosenMonitor::new(0, &MAIN)));
    window.press(Modifiers::NONE, Key::F11);
    assert_eq!(window.screen(), None);
    assert_eq!(window.saved_screen(), None);
}

#[test]
fn with_several_monitors_the_user_chooses_with_the_keyboard() {
    for (language, monitor) in [
        ("en-GB", "Monitor 1 (1920 × 1080)"),
        ("de-DE", "Monitor 1 (1920 × 1080)"),
    ] {
        let mut window = Window::open_on(in_language(language), &[MAIN, LEFT]);
        window.press(Modifiers::NONE, Key::F11);
        assert!(window.has_dialog());
        assert_eq!(window.screen(), None);
        let list = window.harness.get_by_role(Role::ComboBox);
        assert_eq!(list.accesskit_node().value().as_deref(), Some(monitor));
        let fill = window.text("full-screen-title");
        window.tab_to(&fill);
        window.press(Modifiers::NONE, Key::Enter);
        // The left monitor is the second in the list of the platform.
        assert_eq!(window.screen(), Some(1), "{language}");
        assert!(!window.has_dialog());
        assert_eq!(window.saved_screen(), Some(ChosenMonitor::new(1, &LEFT)));
    }
}

#[test]
fn escape_closes_the_dialog_but_does_not_leave_full_screen() {
    let mut window = Window::open_on(Preferences::default(), &[MAIN, LEFT]);
    window.press(Modifiers::NONE, Key::F11);
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    assert_eq!(window.screen(), None);

    let mut window = Window::open_on(Preferences::default(), &[MAIN]);
    window.press(Modifiers::NONE, Key::F11);
    window.press(Modifiers::NONE, Key::Escape);
    assert_eq!(window.screen(), Some(0));
}

#[test]
fn a_window_returns_to_its_monitor() {
    let filled = Preferences {
        full_screen: Some(ChosenMonitor::new(1, &LEFT)),
        ..Preferences::default()
    };
    let window = Window::open_on(filled.clone(), &[MAIN, LEFT]);
    assert_eq!(window.screen(), Some(1));

    for monitors in [vec![MAIN], vec![MAIN, MAIN], vec![LEFT, MAIN]] {
        let mut window = Window::open_on(filled.clone(), &monitors);
        assert_eq!(window.screen(), None, "{monitors:?}");
        assert!(window.saved.borrow().is_empty());
        window.press(Modifiers::COMMAND, Key::Num2);
        let kept = window.harness.state().preferences.full_screen;
        assert_eq!(kept, filled.full_screen);
    }
}

#[test]
fn full_screen_that_the_desktop_ends_is_not_repeated() {
    let mut window = Window::open_on(Preferences::default(), &[MAIN]);
    window.press(Modifiers::NONE, Key::F11);
    window.harness.ctx.plugin::<Screens>().lock().0.clear();
    window.harness.step();
    window.harness.run();
    assert_eq!(window.saved_screen(), None);
}

#[test]
fn the_view_menu_names_what_the_command_does() {
    let mut window = Window::open_on(Preferences::default(), &[MAIN]);
    for label in ["Full screen…", "Leave full screen"] {
        let view = window.harness.get_by_label("View");
        view.click();
        window.harness.run();
        window.harness.get_by_label_contains(label).scroll_to_me();
        window.harness.run();
        window.harness.get_by_label_contains(label).click();
        window.harness.run();
    }
    assert_eq!(window.screen(), None);
}

#[test]
fn a_floating_window_fills_a_monitor_of_its_own() {
    let (mut window, children) = open_on(objects_float(), vec![MAIN]);
    let press = |window: &mut Window| {
        for pressed in [true, false] {
            for child in children.borrow_mut().values_mut() {
                child.events.push(Event::Key {
                    key: Key::F11,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                });
            }
            window.harness.run();
        }
    };
    let stored = |window: &Window| {
        let arrangement = window.harness.state().docks.arrangement();
        arrangement.floating.first().and_then(|one| one.full_screen)
    };
    press(&mut window);
    assert_eq!(window.screens(), (None, vec![0]));
    assert_eq!(stored(&window), Some(ChosenMonitor::new(0, &MAIN)));
    assert_eq!(window.harness.state().preferences.full_screen, None);
    press(&mut window);
    assert_eq!(window.screens(), (None, vec![]));
    assert_eq!(stored(&window), None);
}

#[test]
fn a_floating_window_returns_to_its_monitor() {
    let mut preferences = objects_float();
    for arrangement in preferences.arrangements.values_mut() {
        for window in &mut arrangement.floating {
            window.full_screen = Some(ChosenMonitor::new(1, &LEFT));
        }
    }
    for (monitors, expected) in [(vec![MAIN, LEFT], vec![1]), (vec![MAIN], vec![])] {
        let (window, _) = open_on(preferences.clone(), monitors);
        assert_eq!(window.screens(), (None, expected));
    }
}

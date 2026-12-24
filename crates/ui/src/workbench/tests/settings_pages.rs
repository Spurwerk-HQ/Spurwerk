// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The pages of the settings (design system 13 §21).

use spwk_theme::api::PAGES_DIALOG_HEIGHT;

use super::*;

const PAGES: [&str; 4] = [
    "settings-general",
    "settings-appearance",
    "settings-saving",
    "settings-shortcuts",
];

fn large(preferences: Preferences) -> Window {
    Start {
        platform: Platform::Linux,
        size: Vec2::new(1000.0, 800.0),
        preferences,
        ..Start::default()
    }
    .open()
}

fn dialog_size(window: &Window) -> (f64, f64) {
    let dialog = window.harness.get_by_role(Role::Dialog).accesskit_node();
    let place = dialog.bounding_box().unwrap();
    (place.width().round(), place.height().round())
}

fn fields(window: &Window) -> usize {
    let page = window.harness.get_by_role(Role::Dialog);
    page.query_all_by_role(Role::Button)
        .filter(|button| button.accesskit_node().value().is_some())
        .count()
}

#[test]
fn short_pages_do_not_change_the_size_of_the_dialog() {
    let mut window = large(in_language("en-GB"));
    window.open_settings("settings-general");
    window.harness.run_steps(3);
    let size = dialog_size(&window);
    assert!(size.1 > f64::from(PAGES_DIALOG_HEIGHT.get()));
    for page in ["settings-appearance", "settings-saving"] {
        let name = window.text(page);
        window.press_until(Key::ArrowDown, &name);
        window.harness.run_steps(3);
        assert_eq!(dialog_size(&window), size, "{page}");
    }
}

#[test]
fn every_page_can_be_reached_in_the_smallest_window() {
    for language in LANGUAGES {
        let start = Start {
            size: smallest(2.0),
            preferences: in_language(language),
            ..Start::default()
        };
        let mut window = start.open();
        window.harness.state_mut().dialog = Some(OpenDialog::Settings(SettingsDialog::default()));
        window.harness.run();
        for page in PAGES {
            window.pick("settings-pages", page);
            let list = window.text("settings-pages");
            assert_eq!(window.value(Role::ComboBox, &list), Some(window.text(page)));
        }
    }
}

#[test]
fn what_depends_on_a_switch_stays_and_is_unavailable() {
    let mut window = large(in_language("en-GB"));
    window.open_settings("settings-saving");
    let (switch, interval) = (
        window.text("settings-autosave"),
        window.text("settings-autosave-interval"),
    );
    let is_disabled = |window: &Window| {
        let field = window
            .harness
            .get_by_role_and_label(Role::ComboBox, &interval);
        field.accesskit_node().is_disabled()
    };
    assert!(!is_disabled(&window));
    window.click_on(Role::Switch, &switch);
    assert!(is_disabled(&window));
}

#[test]
fn shortcuts_stand_in_the_order_of_the_menus() {
    let mut window = large(in_language("en-GB"));
    window.open_settings("settings-shortcuts");
    let headings = window.harness.query_all_by_role(Role::Heading);
    let headings = headings.filter_map(|heading| heading.accesskit_node().value());
    let headings: Vec<_> = headings.filter(|one| one != "Preferences").collect();
    assert_eq!(
        headings,
        ["File", "Edit", "Track", "Drawing", "View", "Help"]
    );
}

#[test]
fn a_search_finds_a_command_by_its_name_and_by_its_keys() {
    let mut window = large(in_language("en-GB"));
    window.open_settings("settings-shortcuts");
    let all = fields(&window);
    let search = window.text("shortcuts-search");
    window.tab_to(&search);
    window
        .harness
        .input_mut()
        .events
        .push(Event::Text("undo".to_owned()));
    window.harness.run();
    assert_eq!(fields(&window), 1);
    assert!(window.harness.query_by_label("Undo").is_some());

    window.press(Modifiers::NONE, Key::Escape);
    assert_eq!(fields(&window), all);
    window
        .harness
        .input_mut()
        .events
        .push(Event::Text("ctrl+z".to_owned()));
    window.harness.run();
    assert!(window.harness.query_by_label("Undo").is_some());

    window
        .harness
        .input_mut()
        .events
        .push(Event::Text("zzz".to_owned()));
    window.harness.run();
    assert_eq!(fields(&window), 0);
    assert!(window.shows(&window.text("shortcuts-none-found")));
}

#[test]
fn restoring_the_shortcuts_asks_first() {
    let mut window = large(in_language("en-GB"));
    window.open_settings("settings-shortcuts");
    let restore = window.text("shortcuts-restore");
    let is_disabled = |window: &Window| {
        let button = window.harness.get_by_role_and_label(Role::Button, &restore);
        button.accesskit_node().is_disabled()
    };
    assert!(is_disabled(&window));
    window.tab_to("Undo");
    window.press(Modifiers::NONE, Key::Delete);
    assert!(!is_disabled(&window));

    let button = window.harness.get_by_role_and_label(Role::Button, &restore);
    button.click_accesskit();
    window.harness.run();
    assert!(window.harness.query_by_role(Role::AlertDialog).is_some());
    let confirm = window.text("shortcuts-restore-confirm");
    window.click_on(Role::Button, &confirm);
    assert!(is_disabled(&window));
    assert!(window.saved.borrow().last().unwrap().shortcuts.is_empty());
}

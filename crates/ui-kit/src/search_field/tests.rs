// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use eframe::egui::Key;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;

use super::*;
use crate::platform::Platform;
use crate::test_kit::harness;

#[derive(Default)]
struct List {
    filter: String,
    entries: usize,
}

fn list() -> Harness<'static, List> {
    harness(Platform::Windows, List::default(), |ui, kit, list| {
        let field = SearchField::new("search", "Search articles", "Clear search");
        let results = format!("{} results", 9 - list.filter.len());
        match field.show(ui, kit, &list.filter, &results) {
            Some(SearchRequest::Filter(filter)) => list.filter = filter,
            Some(SearchRequest::EnterResults) => list.entries += 1,
            None => {}
        }
    })
}

fn type_text(harness: &mut Harness<'_, List>, text: &str) {
    harness.key_press(Key::Tab);
    harness.run();
    harness
        .get_by_role_and_label(Role::SearchInput, "Search articles")
        .type_text(text);
    harness.step();
    harness.step();
}

#[test]
fn typing_filters_at_once_and_the_count_waits_for_a_pause() {
    let mut harness = list();
    type_text(&mut harness, "abc");
    assert_eq!(harness.state().filter, "abc");
    let label = harness.get_by(|node| {
        node.role() == Role::Label && node.value().as_deref() == Some("Search articles")
    });
    assert_eq!(label.accesskit_node().role(), Role::Label);
    let input = harness.get_by_role_and_label(Role::SearchInput, "Search articles");
    assert!(label.rect().bottom() <= input.rect().top());
    let count = harness
        .get_by(|node| node.role() == Role::Status && node.value().as_deref() == Some("9 results"));
    assert_eq!(count.accesskit_node().live(), Live::Polite);
    harness.run_steps(60);
    harness
        .get_by(|node| node.role() == Role::Status && node.value().as_deref() == Some("6 results"));
}

#[test]
fn escape_clears_first_and_then_leaves() {
    let mut harness = list();
    type_text(&mut harness, "abc");
    let has_focus = |harness: &Harness<'_, List>| {
        let field = harness.get_by_role_and_label(Role::SearchInput, "Search articles");
        field.is_focused()
    };
    harness.key_press(Key::Escape);
    harness.run();
    assert_eq!(harness.state().filter, "");
    assert!(has_focus(&harness));
    harness.key_press(Key::Escape);
    harness.run();
    assert!(!has_focus(&harness));
}

#[test]
fn the_button_clears_and_down_enters_the_results() {
    let mut harness = list();
    assert!(harness.query_by_label("Clear search").is_none());
    type_text(&mut harness, "ab");
    harness.key_press(Key::ArrowDown);
    harness.run();
    assert_eq!(harness.state().entries, 1);
    harness.get_by_label("Clear search").click();
    harness.run();
    assert_eq!(harness.state().filter, "");
}

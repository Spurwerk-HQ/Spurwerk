// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panel with the vehicles of the Collection and the form for one of them.

use std::sync::Arc;

use spwk_collection::api::Collection;
use spwk_collection::api::CollectionCommand;
use spwk_collection::api::CollectionEditor;
use spwk_rolling_stock::api::Dimensions;
use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::VehicleData;
use spwk_shared_kernel::api::Length;

use super::*;
use crate::browser::GuideTopic;
use crate::collection_desk::CollectionAccess;
use crate::collection_desk::CollectionFault;

pub(super) fn vehicle(name: &str, manufacturer: &str, number: &str) -> NewVehicle {
    NewVehicle::new(VehicleData {
        name: name.to_owned(),
        manufacturer: manufacturer.to_owned(),
        article_number: number.to_owned(),
        railway_company: "Example Railways".to_owned(),
        road_number: "12 345".to_owned(),
        dimensions: Dimensions {
            length_over_buffers: Some(Length::from_millimetres(189.5)),
            ..Dimensions::default()
        },
        ..VehicleData::default()
    })
    .unwrap()
}

pub(super) fn having(vehicles: Vec<NewVehicle>) -> ProjectState {
    let mut editor = CollectionEditor::default();
    let command = CollectionCommand::AddVehicles(vehicles);
    editor.execute(command).unwrap();
    let mut project = ProjectState::default();
    project.collection.collection = Arc::new(Collection::clone(editor.collection()));
    project
}

pub(super) fn double() -> UiScale {
    UiScale::from_percent(200).unwrap()
}

/// The vehicles 1 to 3, whose names are not in this order.
pub(super) fn three() -> ProjectState {
    having(vec![
        vehicle("Shunter", "Example", "S1"),
        vehicle("baggage car", "Other", "B7"),
        vehicle("", "Example", "X9"),
    ])
}

pub(super) fn open(language: &str, project: ProjectState, scale: UiScale) -> Window {
    let preferences = Preferences {
        scale,
        ..in_language(language)
    };
    let mut window = Start {
        project,
        preferences,
        size: smallest(scale.factor()),
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Num4);
    window
}

impl Window {
    fn names(&self) -> Vec<String> {
        self.harness
            .query_all_by_role(Role::GridCell)
            .filter(|cell| cell.accesskit_node().data().column_index() == Some(0))
            .map(|cell| cell.accesskit_node().label().unwrap_or_default())
            .collect()
    }

    fn select_cell(&mut self, label: &str) {
        let cell = self.harness.get_by_role_and_label(Role::GridCell, label);
        cell.click();
        // Selection changes the command row before the outer scroll can follow the cell.
        self.harness.run_steps(2);
        self.harness.run();
    }
}

#[test]
fn the_first_vehicle_is_added_with_the_keyboard() {
    let mut window = open("en-GB", ProjectState::default(), UiScale::default());
    assert!(window.shows("This list shows the vehicles that you own."));
    window.enter_on("vehicles-add");
    assert!(window.has_dialog());
    window.enter_on("vehicle-add");
    assert!(window.has_dialog());
    assert_eq!(window.files.requests(), Vec::<String>::new());

    window.write_in(Role::TextInput, "Length over buffers", "long");
    assert!(window.shows("Enter a length up to 10,000\u{a0}mm, for example 250\u{a0}mm."));
    window.write_in(Role::TextInput, "Length over buffers", "18 cm");
    window.write_in(Role::TextInput, "Name", "Shunter");
    window.enter_on("vehicle-add");
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), ["add Shunter"]);
}

#[test]
fn vehicles_are_sorted_and_those_without_the_text_come_last() {
    let mut window = open("en-GB", three(), UiScale::default());
    assert_eq!(window.names(), ["baggage car", "Shunter", ""]);
    window.click_on(Role::ColumnHeader, "Name, sorted ascending");
    assert_eq!(window.names(), ["Shunter", "baggage car", ""]);
    window.click_on(Role::ColumnHeader, "Article number");
    assert_eq!(window.names(), ["baggage car", "Shunter", ""]);
}

#[test]
fn a_vehicle_is_changed_and_keeps_what_the_user_leaves() {
    let mut window = open("en-GB", three(), UiScale::default());
    window.select_cell("S1");
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
    window.write_in(Role::TextInput, "Name", "Small shunter");
    window.enter_on("vehicle-apply");
    assert_eq!(window.files.requests(), ["change 1 to Small shunter"]);
}

#[test]
fn several_vehicles_are_deleted_together() {
    let mut window = open("en-GB", three(), UiScale::default());
    window.select_cell("baggage car");
    window.press(Modifiers::SHIFT, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Delete);
    assert_eq!(window.files.requests(), ["remove 1, 2"]);
    window.click("Delete");
    assert_eq!(window.files.requests().len(), 2);
}

#[test]
fn a_collection_that_cannot_be_changed_can_be_looked_at() {
    let mut project = three();
    let access = CollectionAccess::ReadOnly(CollectionFault::OtherVersion);
    project.collection.access = access;
    let mut window = open("en-GB", project, UiScale::default());
    assert!(window.shows("Another version of Spurwerk saved the Collection"));
    window.select_cell("S1");
    window.press(Modifiers::NONE, Key::Delete);
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
    let apply = window.text("vehicle-apply");
    assert!(window.harness.query_by_label(&apply).is_none());
    window.enter_on("dialog-close");
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), Vec::<String>::new());
}

#[test]
fn help_leads_to_the_vehicles() {
    let mut window = open("en-GB", three(), UiScale::default());
    window.select_cell("S1");
    window.press(Modifiers::NONE, Key::F1);
    let page = help::guide(GuideTopic::Collection, "en-GB");
    assert_eq!(*window.opened.borrow(), [page]);
}

#[test]
fn the_menu_leaves_room_for_the_whole_add_vehicle_button() {
    for language in ["de-DE", "en-GB"] {
        let window = open(language, three(), double());
        let label = window.text("vehicles-add");
        let button = window.harness.get_by_role_and_label(Role::Button, &label);
        let content = window.harness.ctx.content_rect();
        assert!(
            content.contains_rect(button.rect()),
            "{language}: {button:?}"
        );
    }
}

#[test]
fn the_panel_and_the_form_fit_the_smallest_window() {
    for language in ["en-GB", "de-DE"] {
        for scale in [UiScale::default(), double()] {
            let case = format!("{language} at {} %", scale.percent());
            let mut window = open(language, ProjectState::default(), scale);
            assert_fits(&window, &case);
            window.enter_on("vehicles-add");
            assert_fits(&window, &case);
            let mut window = open(language, three(), scale);
            window.select_cell("baggage car");
            assert_fits(&window, &case);
        }
    }
}

/// Compares the empty panel and the form with reference images, as the tests of `ui-kit` do.
#[cfg(windows)]
#[test]
fn the_form_looks_as_agreed() {
    let mut window = open("de-DE", ProjectState::default(), UiScale::default());
    draw_alone(|| window.harness.snapshot("vehicles-empty"));
    window.enter_on("vehicles-add");
    draw_alone(|| window.harness.snapshot("vehicle-form"));
}

/// Compares the list with a reference image.
#[cfg(windows)]
#[test]
fn the_list_looks_as_agreed() {
    let mut window = open("de-DE", three(), UiScale::default());
    window.select_cell("S1");
    draw_alone(|| window.harness.snapshot("vehicles"));
}

/// Compares the list and the form at the largest scale with reference images.
#[cfg(windows)]
#[test]
fn the_vehicles_look_as_agreed_at_the_largest_scale() {
    let mut window = open("de-DE", three(), double());
    window.select_cell("baggage car");
    draw_alone(|| window.harness.snapshot("vehicles-double"));
    window.enter_on("vehicles-add");
    draw_alone(|| window.harness.snapshot("vehicle-form-double"));
}

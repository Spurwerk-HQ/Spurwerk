// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Choosing the vehicles of another program's file for the Collection.

use std::collections::BTreeMap;
use std::sync::Arc;

use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedVehicle;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_interchange::api::UnusedPart;
use spwk_ports_interchange::api::VehicleImporterDescriptor;
use spwk_ports_interchange::api::VehicleProblem;
use spwk_ports_interchange::api::VehicleProblemKind;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;
use spwk_shared_kernel::api::Length;

use super::vehicles::double;
use super::vehicles::having;
use super::vehicles::open;
use super::vehicles::three;
use super::vehicles::vehicle;
use super::*;
use crate::browser::GuideTopic;
use crate::catalogue_desk::ImportFailure;
use crate::collection_desk::CollectionAccess;
use crate::collection_desk::CollectionFault;
use crate::layout_preview::LayoutPreview;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;
use crate::project_desk::Work;
use crate::vehicle_preview::VehiclePreview;

const FILES: &[FileType] = &[FileType {
    name: MessageId::new("file-type-rocrail-plan"),
    extension: "xml",
    media_type: "application/xml",
}];

pub(super) const IMPORTER: VehicleImporterDescriptor = VehicleImporterDescriptor {
    component: ComponentDescriptor {
        id: ComponentId::new("import-rocrail"),
        name: MessageId::new("import-rocrail-name"),
        description: MessageId::new("import-rocrail-description"),
        extension_point: ExtensionPoint::Importer,
        origin: Origin::BuiltIn,
    },
    files: FILES,
};

/// The first vehicle is the first one of `three`.
fn read() -> ImportedVehicles {
    let vehicles = [
        vehicle("Shunter", "Example", "S1"),
        vehicle("Tank wagon", "Example", "T2"),
        vehicle("Box wagon", "", "B3"),
    ];
    let vehicles = vehicles.into_iter().zip(10..);
    ImportedVehicles {
        vehicles: vehicles
            .map(|(vehicle, line)| ImportedVehicle { line, vehicle })
            .collect(),
        problems: vec![VehicleProblem {
            line: Some(12),
            kind: VehicleProblemKind::OddLength(Length::from_millimetres(3.0)),
        }],
        unused: BTreeMap::from([(UnusedPart::Turnouts, 14), (UnusedPart::Functions, 6)]),
    }
}

fn preview(read: ImportedVehicles) -> Arc<VehiclePreview> {
    let name = "Harbour".to_owned();
    Arc::new(VehiclePreview { name, read })
}

fn chooses(language: &str, project: ProjectState, scale: UiScale) -> Window {
    let mut window = open(language, project, scale);
    window.tell(ProjectMessage::Vehicles(preview(read())));
    window
}

impl Window {
    /// What becomes of each vehicle.
    fn results(&self) -> Vec<String> {
        let cells = self.cells();
        let results = cells.iter().filter(|cell| {
            ["Is added", "Already there", "Is left out"]
                .iter()
                .any(|text| cell.starts_with(text))
        });
        results.take(3).cloned().collect()
    }
}

#[test]
fn the_keyboard_alone_adds_vehicles_of_a_file() {
    let mut window = open("en-GB", three(), UiScale::default());
    let file = FileLocation::new("/layouts/Harbour.xml".into());
    window
        .files
        .change(|content| content.answer = FileAnswer::Chosen(file));
    let (menu, command) = (
        window.text("menu-file"),
        window.text("command-import-vehicles"),
    );
    window.go_to_item(&menu, &command);
    window.press(Modifiers::NONE, Key::Enter);
    window.files.change(|content| {
        let question = content.questions.last().unwrap();
        let is_open =
            matches!(&question.purpose, FilePurpose::Open(kind) if kind.extensions == ["xml"]);
        assert!(is_open, "{question:?}");
    });
    window.harness.run();
    let asked = "read vehicles in Harbour.xml";
    assert_eq!(window.files.requests(), [asked]);

    window.tell(ProjectMessage::Vehicles(preview(read())));
    for text in [
        "Harbour holds 3 vehicles",
        "1 vehicle seems to be in the Collection already",
        "Line 12",
        "The length 3\u{a0}mm cannot be right",
        "Turnouts",
        "Functions of vehicles",
    ] {
        assert!(window.shows(text), "{text}");
    }
    window.press(Modifiers::NONE, Key::F1);
    let page = help::guide(GuideTopic::Collection, "en-GB");
    assert_eq!(*window.opened.borrow(), [page]);
    window.click("Add 2 vehicles");
    assert!(!window.has_dialog());
    let added = "add Tank wagon, Box wagon";
    assert_eq!(window.files.requests(), [asked, added]);
}

#[test]
fn every_vehicle_is_chosen_on_its_own() {
    let mut window = chooses("en-GB", three(), UiScale::default());
    let (added, known) = ("Is added", "Already there");
    assert_eq!(window.results(), [known, added, added]);
    window.select_vehicle("Shunter");
    assert_eq!(window.results(), ["Is added once more", added, added]);
    window.select_vehicle("Tank wagon");
    assert_eq!(
        window.results(),
        ["Is added once more", "Is left out", added]
    );
    window.press(Modifiers::NONE, Key::Space);
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Space);
    assert_eq!(
        window.results(),
        ["Is added once more", added, "Is left out"]
    );
    window.click("Choose none");
    assert_eq!(window.results(), [known, "Is left out", "Is left out"]);
    assert!(!window.shows("Add 0 vehicles"));
    window.click("Choose all");
    window.click("Add 3 vehicles");
    let added = "add Shunter, Tank wagon, Box wagon";
    assert_eq!(window.files.requests(), [added]);
}

#[test]
fn shift_chooses_the_vehicles_on_the_way() {
    let mut window = chooses("en-GB", ProjectState::default(), UiScale::default());
    window.click("Choose none");
    window.select_vehicle("Shunter");
    window.press(Modifiers::SHIFT, Key::ArrowDown);
    let (added, left_out) = ("Is added", "Is left out");
    assert_eq!(window.results(), [added, added, left_out]);
}

impl Window {
    fn select_vehicle(&mut self, name: &str) {
        let dialog = self.harness.get_by_role(Role::Dialog);
        dialog.get_by_role_and_label(Role::GridCell, name).click();
        self.harness.run();
    }
}

#[test]
fn a_toast_tells_that_the_vehicles_are_in_the_collection() {
    for (after, is_told) in [(three(), true), (ProjectState::default(), false)] {
        let mut window = chooses("en-GB", ProjectState::default(), UiScale::default());
        window
            .files
            .change(|content| content.state.work = Work::Busy);
        window.click("Add 3 vehicles");
        window.files.change(|content| {
            content.state.collection = after.collection;
            content.state.work = Work::Done;
        });
        window.harness.run();
        let text = "3 vehicles added to the Collection";
        let toast = window.harness.query_by_value(text);
        assert_eq!(toast.is_some(), is_told);
    }
}

#[test]
fn a_file_without_vehicles_says_what_it_holds() {
    let mut window = open("en-GB", ProjectState::default(), UiScale::default());
    let read = ImportedVehicles {
        vehicles: Vec::new(),
        ..read()
    };
    window.tell(ProjectMessage::Vehicles(preview(read)));
    assert!(window.shows("Harbour holds no vehicle that can be imported"));
    assert!(window.shows("Turnouts"));
    assert!(!window.shows("Choose all"));
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
}

#[test]
fn the_button_of_the_panel_asks_for_a_file_if_the_collection_can_change() {
    let mut window = open("en-GB", ProjectState::default(), UiScale::default());
    window.enter_on("vehicles-import");
    let questions = |window: &Window| {
        let mut count = 0;
        window
            .files
            .change(|content| count = content.questions.len());
        count
    };
    assert_eq!(questions(&window), 1);

    let mut project = three();
    project.collection.access = CollectionAccess::ReadOnly(CollectionFault::Damaged);
    let mut window = open("en-GB", project, UiScale::default());
    window.click("Import…");
    assert_eq!(questions(&window), 0);
}

fn layout(import: LayoutImport) -> ProjectMessage {
    ProjectMessage::Layout(Arc::new(LayoutPreview {
        name: "Harbour".to_owned(),
        import,
        confirmed: None,
        vehicles: Some(preview(ImportedVehicles {
            vehicles: read().vehicles,
            ..ImportedVehicles::default()
        })),
    }))
}

fn empty() -> LayoutImport {
    let layout = ImportedLayout::default();
    let catalogue = spwk_catalogue::api::Catalogue::default();
    LayoutImport::new(&layout, &catalogue, Suggestions::Unconfirmed).unwrap()
}

#[test]
fn the_vehicles_of_a_layout_are_chosen_after_it_opens() {
    let mut window = open("en-GB", ProjectState::default(), UiScale::default());
    window.tell(layout(layouts::sketch()));
    assert!(window.shows("You choose them for the Collection next"));
    window.enter_on("layout-open");
    assert!(window.shows("Harbour holds 3 vehicles"));
    window.click("Add 3 vehicles");
    let added = "add Shunter, Tank wagon, Box wagon";
    assert_eq!(window.files.requests(), ["open layout Harbour", added]);
}

#[test]
fn a_file_with_vehicles_alone_opens_no_project() {
    let mut window = open("en-GB", ProjectState::default(), UiScale::default());
    window.tell(layout(empty()));
    assert!(window.shows("Harbour holds no layout, but vehicles"));
    assert!(!window.shows("Open as Project"));
    window.enter_on("layout-choose-vehicles");
    assert!(window.shows("Harbour holds 3 vehicles"));
    assert_eq!(window.files.requests(), Vec::<String>::new());
}

#[test]
fn a_layout_opens_without_its_vehicles_if_the_collection_cannot_change() {
    let mut project = having(Vec::new());
    project.collection.access = CollectionAccess::ReadOnly(CollectionFault::Unreachable);
    let mut window = open("en-GB", project, UiScale::default());
    window.tell(layout(layouts::sketch()));
    assert!(window.shows("the Collection cannot be changed"));
    window.enter_on("layout-open");
    assert!(!window.has_dialog());
}

#[test]
fn a_file_that_is_not_read_is_explained() {
    for language in LANGUAGES {
        let mut window = open(language, ProjectState::default(), double());
        window.tell(ProjectNotice::VehiclesNotImported(
            "x.xml".to_owned(),
            ImportFailure::OtherKind,
        ));
        assert!(window.shows("Rocrail"));
        window.press(Modifiers::NONE, Key::Escape);
        assert!(!window.has_dialog());
    }
}

#[test]
fn the_choice_fits_the_smallest_window() {
    for language in LANGUAGES {
        for scale in [UiScale::default(), double()] {
            let case = format!("{language} at {} %", scale.percent());
            let mut window = chooses(language, three(), scale);
            assert_fits(&window, &case);
            window.enter_on("vehicle-import-all");
            assert_fits(&window, &case);
        }
    }
}

/// Compares the dialog with reference images, as the tests of `ui-kit` do.
#[cfg(windows)]
#[test]
fn the_choice_looks_as_designed() {
    let mut window = chooses("de-DE", three(), UiScale::default());
    window.select_vehicle("Tank wagon");
    draw_alone(|| window.harness.snapshot("vehicle-import"));
}

/// Compares the dialog at the largest scale with a reference image.
#[cfg(windows)]
#[test]
fn the_choice_looks_as_designed_at_the_largest_scale() {
    let mut window = chooses("de-DE", three(), double());
    let select = window
        .harness
        .get_by_role_and_label(Role::Button, "Alle auswählen");
    let submit = window.harness.get_by_label("2 Fahrzeuge hinzufügen");
    assert!(select.is_focused());
    assert!(select.rect().bottom() <= submit.rect().top());
    draw_alone(|| window.harness.snapshot("vehicle-import-double"));
}

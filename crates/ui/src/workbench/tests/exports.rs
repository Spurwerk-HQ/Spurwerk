// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writing the Project for other programs.

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;

use super::*;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectMessage;
use crate::project_desk::SaveProblem;

fn exporter(
    id: &'static str,
    extension: &'static str,
    [name, description, kind]: [MessageId; 3],
) -> ExporterDescriptor {
    ExporterDescriptor {
        component: ComponentDescriptor {
            id: ComponentId::new(id),
            name,
            description,
            extension_point: ExtensionPoint::Exporter,
            origin: Origin::BuiltIn,
        },
        file: FileType {
            name: kind,
            extension,
        },
    }
}

/// Two exporters, for tables and for programs.
pub(super) fn exporters() -> Vec<ExporterDescriptor> {
    let csv = [
        MessageId::new("export-parts-csv-name"),
        MessageId::new("export-parts-csv-description"),
        MessageId::new("file-type-csv"),
    ];
    let json = [
        MessageId::new("export-parts-json-name"),
        MessageId::new("export-parts-json-description"),
        MessageId::new("file-type-json"),
    ];
    vec![
        exporter("parts-csv", "csv", csv),
        exporter("parts-json", "json", json),
    ]
}

/// The window with the dialog over it.
fn open(language: &str) -> Window {
    let mut window = Start {
        preferences: in_language(language),
        ..Start::default()
    }
    .open();
    let (menu, command) = (window.text("menu-file"), window.text("command-export"));
    window.go_to_item(&menu, &command);
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
    window
}

#[test]
fn the_chosen_exporter_writes_the_chosen_file() {
    let mut window = open("de-DE");
    let label = window.text("export-what");
    let field = window.harness.get_by_role_and_label(Role::ComboBox, &label);
    field.focus();
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    let json = window.text("export-parts-json-name");
    let option = window
        .harness
        .get_by_role_and_label(Role::ListBoxOption, &json);
    option.click_accesskit();
    window.harness.run();
    let button = window.text("export-choose-file");
    let button = window
        .harness
        .get_by_role_and_label(Role::DefaultButton, &button);
    button.click();
    window.harness.run_steps(3);
    window.files.change(|content| {
        let [question] = content.questions.as_slice() else {
            panic!("{:?}", content.questions);
        };
        assert_eq!(question.kind.extension, "json");
        assert!(matches!(question.purpose, FilePurpose::Save { .. }));
        let file = FileLocation::new("/lists/Parts.json".into());
        content.answer = FileAnswer::Chosen(file);
    });
    window.harness.run_steps(3);
    let expected = ["parts-json into Parts.json in de-DE"];
    assert_eq!(window.files.requests(), expected);
    assert!(!window.has_dialog());
}

#[test]
fn escape_exports_nothing() {
    let mut window = open("en-GB");
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), [""; 0]);
}

#[test]
fn only_a_complete_project_can_be_exported() {
    let read_only = ProjectState {
        access: ProjectAccess::ReadOnly(Vec::new()),
        ..ProjectState::default()
    };
    for (project, exporters, expected) in [
        (ProjectState::default(), exporters(), true),
        (ProjectState::default(), Vec::new(), false),
        (read_only, exporters(), false),
    ] {
        let mut window = Start {
            project,
            exporters,
            ..Start::default()
        }
        .open();
        let (menu, command) = (window.text("menu-file"), window.text("command-export"));
        assert_eq!(window.is_item_enabled(&menu, &command), expected);
    }
}

#[test]
fn a_failed_export_says_why() {
    let mut window = Start::default().open();
    window.files.change(|content| {
        let file = "Parts.csv".to_owned();
        let message = ProjectMessage::NotExported(file, SaveProblem::Denied);
        content.messages.push_back(message);
    });
    window.harness.run_steps(3);
    let text = "Parts.csv or its folder is protected. \
        Export into another folder or under another name.";
    window.harness.get_by_value(text);
}

#[test]
fn the_dialog_looks_as_designed() {
    let mut window = open("en-GB");
    window.harness.snapshot("export-dialog");
}

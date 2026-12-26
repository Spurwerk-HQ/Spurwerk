// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading vehicles from files of other programs.

use spwk_collection::api::CollectionCommand;
use spwk_ui::api::CollectionRequest;
use spwk_ui::api::ImportFailure;

use super::*;

const PLAN: &[u8] = include_bytes!("../../../../../fuzz/corpus/rocrail-plan/vehicles.xml");

const LAYOUT: &[u8] = include_bytes!("../../../../../fuzz/corpus/xtrackcad-layout/version-10.xtc");

/// Asks for the vehicles in a file with this name and content.
fn read(desk: &mut ModelThread, name: &str, content: &[u8]) -> Option<ProjectMessage> {
    let folder = TestFolder::new();
    let file = folder.location(name);
    fs::write(file.as_path(), content).unwrap();
    ask(desk, ProjectRequest::ReadVehicles(file));
    desk.take_message()
}

#[test]
fn vehicles_of_a_plan_go_into_the_collection_and_out_again_as_one_edit() {
    with_desk(|desk| {
        let before = settled(desk);
        let Some(ProjectMessage::Vehicles(preview)) = read(desk, "Harbour.XML", PLAN) else {
            panic!("no preview");
        };
        assert_eq!(preview.name, "Harbour");
        let vehicles = preview.read.vehicles.iter().map(|one| one.vehicle.clone());
        let command = CollectionCommand::AddVehicles(vehicles.collect());
        let added = ask(
            desk,
            ProjectRequest::Collection(CollectionRequest::Execute(command)),
        );
        assert_eq!(added.collection.collection.vehicles().len(), 3);
        assert_eq!(added.project, before.project);
        let undone = ask(desk, ProjectRequest::Collection(CollectionRequest::Undo));
        assert_eq!(undone.collection.collection.vehicles().len(), 0);
    });
}

#[test]
fn a_file_without_a_plan_is_refused() {
    with_desk(|desk| {
        for (name, content) in [("Plan.txt", PLAN), ("Plan.xml", LAYOUT)] {
            let expected =
                ProjectNotice::VehiclesNotImported(name.to_owned(), ImportFailure::OtherKind);
            assert_eq!(read(desk, name, content), Some(expected.into()), "{name}");
        }
    });
}

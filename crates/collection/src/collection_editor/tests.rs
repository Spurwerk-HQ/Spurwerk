// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use proptest::prelude::*;
use spwk_rolling_stock::api::NewVehicle;
use spwk_rolling_stock::api::VehicleData;

use super::*;
use crate::collection::InvalidCollection;

fn new_vehicle(name: &str) -> NewVehicle {
    let data = VehicleData {
        name: name.to_owned(),
        ..VehicleData::default()
    };
    NewVehicle::new(data).unwrap()
}

fn id(number: u64) -> ObjectId {
    ObjectId::new(number).unwrap()
}

fn add(editor: &mut CollectionEditor, names: &[&str]) -> BTreeSet<ObjectId> {
    let vehicles = names.iter().map(|name| new_vehicle(name)).collect();
    let command = CollectionCommand::AddVehicles(vehicles);
    editor.execute(command).unwrap()
}

fn names(editor: &CollectionEditor) -> Vec<String> {
    let vehicles = editor.collection().vehicles();
    vehicles
        .map(|vehicle| vehicle.data().name.clone())
        .collect()
}

#[test]
fn several_vehicles_are_added_and_undone_as_one_edit() {
    let mut editor = CollectionEditor::default();
    let added = add(&mut editor, &["Tank wagon", "Shunter"]);
    assert_eq!(added, BTreeSet::from([id(1), id(2)]));
    assert_eq!(names(&editor), ["Tank wagon", "Shunter"]);
    assert_eq!(editor.next_undo(), Some(CollectionEdit::AddVehicles));
    assert_eq!(editor.undo(), Some(added.clone()));
    assert_eq!(editor.collection().vehicles().len(), 0);
    assert_eq!(editor.undo(), None);
    assert_eq!(editor.next_redo(), Some(CollectionEdit::AddVehicles));
    assert_eq!(editor.redo(), Some(added));
    assert_eq!(names(&editor), ["Tank wagon", "Shunter"]);
}

#[test]
fn a_vehicle_is_known_by_its_texts_as_often_as_the_collection_holds_it() {
    let mut editor = CollectionEditor::default();
    add(&mut editor, &["Tank wagon", "Shunter", "Tank wagon"]);
    let named = |name| new_vehicle(name).data().clone();
    let other_number = VehicleData {
        article_number: "7".to_owned(),
        ..named("Shunter")
    };
    let with_note = VehicleData {
        note: "With sound".to_owned(),
        ..named("Shunter")
    };
    let tank_wagon = || named("Tank wagon");
    let vehicles = [
        tank_wagon(),
        other_number,
        tank_wagon(),
        with_note,
        tank_wagon(),
    ];
    let vehicles = vehicles.map(|data| NewVehicle::new(data).unwrap());
    let known = editor.collection().known_among(&vehicles);
    assert_eq!(known, BTreeSet::from([0, 2, 3]));
}

#[test]
fn a_vehicle_changes_and_changes_back() {
    let mut editor = CollectionEditor::default();
    add(&mut editor, &["Tank wagon"]);
    let changed = Vehicle::new(id(1), new_vehicle("Box wagon"));
    let command = CollectionCommand::ChangeVehicle(changed);
    editor.execute(command).unwrap();
    assert_eq!(names(&editor), ["Box wagon"]);
    editor.undo();
    assert_eq!(names(&editor), ["Tank wagon"]);
}

#[test]
fn several_vehicles_are_removed_and_come_back_with_their_ids() {
    let mut editor = CollectionEditor::default();
    add(&mut editor, &["Tank wagon", "Shunter", "Box wagon"]);
    let removed = BTreeSet::from([id(1), id(3)]);
    let command = CollectionCommand::RemoveVehicles(removed.clone());
    assert_eq!(editor.execute(command), Ok(removed));
    assert_eq!(names(&editor), ["Shunter"]);
    editor.undo();
    assert_eq!(names(&editor), ["Tank wagon", "Shunter", "Box wagon"]);
}

#[test]
fn what_changes_nothing_is_no_edit() {
    let mut editor = CollectionEditor::default();
    assert!(add(&mut editor, &[]).is_empty());
    assert_eq!(editor.next_undo(), None);
    add(&mut editor, &["Tank wagon"]);
    editor.mark_saved(editor.state());
    let same = Vehicle::new(id(1), new_vehicle("Tank wagon"));
    let same = CollectionCommand::ChangeVehicle(same);
    assert_eq!(editor.execute(same), Ok(BTreeSet::new()));
    assert!(!editor.is_changed());
}

#[test]
fn a_command_on_an_unknown_vehicle_changes_nothing() {
    let mut editor = CollectionEditor::default();
    add(&mut editor, &["Tank wagon"]);
    let change = CollectionCommand::ChangeVehicle(Vehicle::new(id(7), new_vehicle("Shunter")));
    let remove = CollectionCommand::RemoveVehicles(BTreeSet::from([id(1), id(7)]));
    for command in [change, remove] {
        let refused = editor.execute(command);
        assert_eq!(refused, Err(CollectionCommandError::UnknownVehicle));
    }
    assert_eq!(names(&editor), ["Tank wagon"]);
}

#[test]
fn an_id_is_never_given_again() {
    let mut editor = CollectionEditor::default();
    add(&mut editor, &["Tank wagon"]);
    editor.undo();
    assert_eq!(add(&mut editor, &["Shunter"]), BTreeSet::from([id(2)]));
    let command = CollectionCommand::RemoveVehicles(BTreeSet::from([id(2)]));
    editor.execute(command).unwrap();
    let mut reopened = CollectionEditor::new(editor.collection().clone());
    assert_eq!(add(&mut reopened, &["Box wagon"]), BTreeSet::from([id(3)]));
}

#[test]
fn a_collection_beyond_its_limits_is_refused() {
    let vehicle = |number| Vehicle::new(id(number), new_vehicle("Tank wagon"));
    let twice = Collection::new([vehicle(1), vehicle(1)], Some(id(1)));
    assert_eq!(twice, Err(InvalidCollection::RepeatedId));
    let above = Collection::new([vehicle(2)], Some(id(1)));
    assert_eq!(above, Err(InvalidCollection::UnknownLastId));
    let most = (1..=10_000).map(vehicle);
    let full = Collection::new(most, Some(id(10_000))).unwrap();
    let mut editor = CollectionEditor::new(full);
    let command = CollectionCommand::AddVehicles(vec![new_vehicle("Shunter")]);
    assert_eq!(editor.execute(command), Err(CollectionCommandError::Full));
    let too_many = Collection::new((1..=10_001).map(vehicle), Some(id(10_001)));
    assert_eq!(too_many, Err(InvalidCollection::TooMany));
}

#[test]
fn the_saved_state_returns_with_an_undo() {
    let mut editor = CollectionEditor::default();
    assert!(!editor.is_changed());
    add(&mut editor, &["Tank wagon"]);
    assert!(editor.is_changed());
    let saved = editor.state();
    add(&mut editor, &["Shunter"]);
    editor.mark_saved(saved);
    assert!(editor.is_changed());
    editor.undo();
    assert!(!editor.is_changed());
    editor.undo();
    add(&mut editor, &["Box wagon"]);
    assert!(editor.is_changed());
}

#[test]
fn an_earlier_version_comes_back_as_one_edit() {
    let mut editor = CollectionEditor::default();
    add(&mut editor, &["Tank wagon", "Shunter"]);
    let version = editor.collection().clone();
    let changed = Vehicle::new(id(1), new_vehicle("Box wagon"));
    let edits = [
        CollectionCommand::ChangeVehicle(changed),
        CollectionCommand::RemoveVehicles(BTreeSet::from([id(2)])),
    ];
    for command in edits {
        editor.execute(command).unwrap();
    }
    add(&mut editor, &["Railcar"]);
    editor.mark_saved(editor.state());

    let restore = CollectionCommand::RestoreVersion(version);
    let touched = editor.execute(restore.clone()).unwrap();
    assert_eq!(touched, BTreeSet::from([id(1), id(2), id(3)]));
    assert_eq!(names(&editor), ["Tank wagon", "Shunter"]);
    assert_eq!(editor.next_undo(), Some(CollectionEdit::RestoreVersion));
    assert!(editor.is_changed());
    assert_eq!(editor.execute(restore), Ok(BTreeSet::new()));
    editor.undo();
    assert_eq!(names(&editor), ["Box wagon", "Railcar"]);
    assert!(!editor.is_changed());
}

#[test]
fn an_id_that_a_restored_version_gave_is_not_given_again() {
    let version = Collection::new([], Some(id(5))).unwrap();
    let mut editor = CollectionEditor::default();
    let restore = CollectionCommand::RestoreVersion(version);
    editor.execute(restore).unwrap();
    assert_eq!(add(&mut editor, &["Shunter"]), BTreeSet::from([id(6)]));
}

proptest! {
    #[test]
    fn undo_and_redo_give_back_every_state(steps in prop::collection::vec((0..3_u8, 1..6_u64), 1..20)) {
        let mut editor = CollectionEditor::default();
        let mut states = vec![names(&editor)];
        for (kind, number) in steps {
            let command = match kind {
                0 => CollectionCommand::AddVehicles(vec![new_vehicle(&number.to_string()); 2]),
                1 => {
                    let vehicle = new_vehicle(&format!("changed {number}"));
                    CollectionCommand::ChangeVehicle(Vehicle::new(id(number), vehicle))
                }
                _ => CollectionCommand::RemoveVehicles(BTreeSet::from([id(number)])),
            };
            if editor.execute(command).is_ok_and(|touched| !touched.is_empty()) {
                states.push(names(&editor));
            }
        }
        for state in states.iter().rev().skip(1) {
            editor.undo().unwrap();
            prop_assert_eq!(&names(&editor), state);
        }
        prop_assert_eq!(editor.undo(), None);
        for state in states.iter().skip(1) {
            editor.redo().unwrap();
            prop_assert_eq!(&names(&editor), state);
        }
    }
}

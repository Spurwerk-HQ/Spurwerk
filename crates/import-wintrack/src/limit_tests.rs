// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The limits of the importer, each kept and passed by one.

use std::sync::Arc;

use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LayoutImporter;

use crate::api::WintrackImporter;
use crate::test_plan::OWN;
use crate::test_plan::STRAIGHT;
use crate::test_plan::TestObject;
use crate::test_plan::TestPlan;
use crate::test_plan::object;
use crate::test_plan::station;

/// Reads a plan with these objects and this drawing of its own.
fn read(objects: Vec<TestObject>, drawing: &str) -> Result<ImportedLayout, ImportError> {
    let plan = TestPlan {
        objects,
        own_articles: vec![("85125", drawing.to_owned())],
        ..station()
    };
    WintrackImporter.read(&plan.file())
}

#[test]
fn a_file_has_a_limit_of_bytes() {
    let most = 4 * 1024 * 1024;
    assert_eq!(WintrackImporter.size_limit(), most);
    let read = |bytes: usize| WintrackImporter.read(&vec![0; bytes]);
    let most = usize::try_from(most).unwrap();
    assert_eq!(read(most), Err(ImportError::OtherKind));
    assert_eq!(read(most + 1), Err(ImportError::TooLarge));
}

#[test]
fn the_drawings_of_a_plan_have_a_limit_in_all_their_places() {
    let read = |places: usize, drawing: &str| {
        let place = object(OWN, [0.0, 0.0, 0.0], &[]);
        read(vec![place; places], drawing).map(|layout| layout.drawings.len())
    };
    // A thousand points and as many letters.
    let freehand = format!("IT0,0,PL1{},#", ",IT9,1".repeat(998));
    let text = format!("AS{},#", "x".repeat(1_000));
    for drawing in [freehand, text] {
        assert_eq!(read(1_000, &drawing), Ok(1_000));
        assert_eq!(read(1_001, &drawing), Err(ImportError::TooLarge));
    }
}

#[test]
fn the_places_of_an_article_share_what_it_is_called() {
    let track = object(OWN, [0.0, 0.0, 0.0], &[0, 0]);
    let layout = read(vec![track.clone(), track], "").unwrap();
    let [one, other] = layout.pieces.as_slice() else {
        panic!("{layout:?}");
    };
    let label = |label: &Option<Arc<_>>| Arc::as_ptr(label.as_ref().unwrap());
    assert_eq!(label(&one.label), label(&other.label));
}

#[test]
fn an_object_has_a_limit_of_ends() {
    let read = |ends: usize| {
        let track = object(OWN, [0.0, 0.0, 0.0], &vec![0; ends]);
        read(vec![track], "").map(|layout| layout.pieces.len())
    };
    assert_eq!(read(200), Ok(1));
    assert_eq!(read(201), Err(ImportError::Damaged));
}

#[test]
fn a_plan_has_a_limit_of_objects() {
    let read = |objects: usize| {
        let track = object(STRAIGHT, [0.0, 0.0, 0.0], &[0, 0]);
        read(vec![track; objects], "").map(|layout| layout.pieces.len())
    };
    assert_eq!(read(25_503), Ok(25_503));
    assert_eq!(read(25_504), Err(ImportError::Damaged));
}

#[test]
fn a_plan_has_a_limit_of_layers() {
    let read = |layer: u8| {
        let mut track = object(STRAIGHT, [0.0, 0.0, 0.0], &[0, 0]);
        track.layer = layer;
        read(vec![track], "").map(|layout| layout.pieces.len())
    };
    assert_eq!(read(98), Ok(1));
    assert_eq!(read(99), Err(ImportError::Damaged));
}

#[test]
fn a_version_has_a_limit_of_characters() {
    let read = |version: &'static str| {
        let plan = TestPlan {
            version,
            ..station()
        };
        WintrackImporter.read(&plan.file()).unwrap_err()
    };
    let longest = "1.23456789012345";
    assert_eq!(longest.len(), 16);
    assert_eq!(read(longest), ImportError::OtherVersion(longest.to_owned()));
    assert_eq!(read("1.234567890123456"), ImportError::Damaged);
}

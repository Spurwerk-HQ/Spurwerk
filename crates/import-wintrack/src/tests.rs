// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fs;
use std::path::Path;

use glam::DVec2;
use proptest::prelude::*;
use spwk_catalogue::api::Catalogue;
use spwk_geometry::api::Pose;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedEnd;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_shared_kernel::api::Angle;
use spwk_testkit::api::LayoutSample;
use spwk_testkit::api::check_layout_importer;
use spwk_track::api::Cover;
use spwk_track::api::DrawingShape;

use crate::api::WintrackImporter;
use crate::test_plan::STRAIGHT;
use crate::test_plan::TestPlan;
use crate::test_plan::object;
use crate::test_plan::station;

fn read(plan: &TestPlan) -> ImportedLayout {
    WintrackImporter.read(&plan.file()).unwrap()
}

#[track_caller]
fn assert_at(end: Pose, x: f64, y: f64, direction: f64) {
    let gap = end.position.distance(DVec2::new(x, y));
    let kink = (end.direction - Angle::from_radians(direction)).normalised();
    assert!(gap < 0.01 && kink.radians().abs() < 1e-3, "{end:?}");
}

fn problems(layout: &ImportedLayout) -> Vec<(Option<usize>, LayoutProblemKind)> {
    let problems = layout.problems.iter();
    problems
        .map(|LayoutProblem { line, kind }| (*line, kind.clone()))
        .collect()
}

#[test]
fn the_importer_keeps_the_rules_of_its_port() {
    let mut torn = station();
    torn.objects[1].neighbours = vec![1, 5];
    let (whole, torn) = (station().file(), torn.file());
    let sample = |file, joints, problems| LayoutSample {
        file,
        pieces: 5,
        joints,
        drawings: 5,
        problems,
    };
    let samples = [sample(&whole, 4, &[]), sample(&torn, 3, &[2, 3])];
    check_layout_importer(&WintrackImporter, &samples).unwrap();
}

#[test]
fn every_end_is_where_a_neighbour_shows_it() {
    let layout = read(&station());
    assert_eq!(layout.places, Places::Objects);
    let ends: Vec<_> = layout
        .pieces
        .iter()
        .map(|piece| piece.shape.ends())
        .collect();
    assert!(
        layout
            .pieces
            .iter()
            .all(|piece| matches!(piece.shape, ImportedShape::Ends(_)))
    );
    assert_at(ends[0][0], 0.0, 0.0, std::f64::consts::PI);
    assert_at(ends[0][1], 228.0, 0.0, 0.0);
    assert_at(ends[2][1], 634.0, 0.0, 0.0);
    assert_at(ends[2][2], 630.0, 30.0, 0.25);
    // The open end of the last straight piece is known from the other straight pieces.
    assert_at(ends[3][1], 862.0, 0.0, 0.0);
    let far = DVec2::new(630.0, 30.0) + DVec2::from_angle(0.5) * 100.0;
    assert_at(ends[4][1], far.x, far.y, 0.75);
}

#[test]
fn flex_track_can_be_placed_by_its_other_end() {
    let mut plan = station();
    let flex = &mut plan.objects[4];
    flex.anchor_end = 1;
    flex.place = [717.758_26, 77.942_55, 0.75 + std::f32::consts::PI];
    let layout = read(&plan);
    assert_at(
        layout.pieces[4].shape.ends()[0],
        630.0,
        30.0,
        0.25 + std::f64::consts::PI,
    );
}

#[test]
fn every_joint_is_kept_in_the_project() {
    let layout = read(&station());
    let pairs: Vec<_> = layout
        .joints
        .iter()
        .map(|joint| joint.ends.map(|ImportedEnd { piece, end }| (piece, end)))
        .collect();
    assert_eq!(
        pairs,
        [
            [(0, 1), (1, 0)],
            [(1, 1), (2, 0)],
            [(2, 1), (3, 0)],
            [(2, 2), (4, 0)]
        ]
    );
    let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
    let import = import.unwrap();
    assert_eq!(import.project().track().connections().count(), 4);
    assert_eq!(import.suggested(), 5);
    assert_eq!((import.drawings(), import.markers()), (4, 1));
    assert!(import.groups().iter().all(|group| group.is_derived));
}

#[test]
fn an_article_is_only_suggested() {
    let layout = read(&station());
    let named = |piece: usize| {
        let piece = &layout.pieces[piece];
        let label = piece.label.as_ref().unwrap();
        let suggestion = piece.suggestion.as_ref().unwrap();
        [
            &label.number,
            &label.name,
            &suggestion.brand,
            &suggestion.number,
        ]
        .map(|text| &**text)
    };
    assert_eq!(named(0), ["", "5118", "Tillig", "85118"]);
    assert_eq!(named(4), ["85125", "Größe", "Tillig", "85125"]);
}

#[test]
fn an_end_without_a_place_and_a_gap_are_told() {
    let alone = TestPlan {
        objects: vec![object(STRAIGHT, [0.0; 3], &[0, 0])],
        ..station()
    };
    let layout = read(&alone);
    assert!(matches!(
        &layout.pieces[0].shape,
        ImportedShape::SomeEnds { known, missing: 1 } if known.len() == 1
    ));
    let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
    let import = import.unwrap();
    assert!(import.problems().contains(&LayoutProblem {
        line: Some(1),
        kind: LayoutProblemKind::MissingEnds(1),
    }));

    let mut apart = station();
    apart.objects.truncate(2);
    apart.objects[1].neighbours = vec![1, 0];
    // Three equal joints teach the length of the article, and a fourth has a gap.
    let mut row: Vec<_> = (0..4_u8)
        .map(|place| object(STRAIGHT, [f32::from(place) * 228.0, 0.0, 0.0], &[]))
        .collect();
    row.push(object(STRAIGHT, [915.0, 0.0, 0.0], &[]));
    for (index, piece) in (0_u16..).zip(&mut row) {
        piece.neighbours = vec![index, if index == 4 { 0 } else { index + 2 }];
    }
    apart.objects = row;
    let told = problems(&read(&apart));
    let [
        (None, LayoutProblemKind::NoScale),
        (Some(4), LayoutProblemKind::Gap(gap)),
    ] = told.as_slice()
    else {
        panic!("{told:?}");
    };
    assert!((gap.millimetres() - 3.0).abs() < 1e-3);
}

#[test]
fn what_is_left_out_is_counted() {
    let layout = read(&station());
    let left_out: Vec<_> = layout
        .left_out
        .iter()
        .map(|(what, count)| (*what, *count))
        .collect();
    assert_eq!(left_out, [(LeftOut::TextLook, 2)]);
}

/// The heights of the ends of a piece in millimetres.
fn heights(layout: &ImportedLayout, piece: usize) -> Vec<(usize, f64)> {
    let heights = layout.pieces[piece].heights.iter();
    heights
        .map(|(end, height)| (*end, height.millimetres()))
        .collect()
}

#[test]
fn track_keeps_its_heights_and_its_cover() {
    let layout = read(&station());
    assert_eq!(heights(&layout, 0), [(0, 0.0), (1, 0.0)]);
    assert_eq!(heights(&layout, 1), [(0, 0.0), (1, 6.0)]);
    // The turnout begins 6 mm below the end that it joins, which is a step.
    assert_eq!(heights(&layout, 2)[0], (0, 0.0));
    let covers: Vec<_> = layout.pieces.iter().map(|piece| piece.bed.cover).collect();
    let open = Cover::Open;
    assert_eq!(covers, [open, open, open, Cover::Hidden, open]);

    let mut level = station();
    level.objects[1].heights = [0, 0];
    assert!((0..5).all(|piece| heights(&read(&level), piece).is_empty()));
}

#[test]
fn a_grade_lifts_the_far_ends_of_a_turnout_within_the_rounding_of_the_file() {
    let mut plan = station();
    plan.objects[2].heights = [6, 10];
    // The straight end of the turnout lies 178 mm behind its first and 1.78 mm higher.
    plan.objects[3].heights = [8, 20];
    let layout = read(&plan);
    let [(0, first), (1, straight), (2, diverging)] = heights(&layout, 2)[..] else {
        panic!("{:?}", layout.pieces[2]);
    };
    assert_eq!(first, 6.0);
    assert!((straight - 7.89).abs() < 1e-3, "{straight}");
    assert!(diverging > 6.0);
    assert_eq!(heights(&layout, 3)[0].1, straight);
}

#[test]
fn a_height_that_makes_no_sense_is_left_out() {
    let mut plan = station();
    plan.objects[1].heights = [i16::MAX, 6];
    let layout = read(&plan);
    assert_eq!(heights(&layout, 1), [(1, 6.0)]);
    assert_eq!(layout.left_out.get(&LeftOut::Heights), Some(&1));
}

#[test]
fn layers_in_use_keep_their_names_and_visibility() {
    let layout = read(&station());
    let layers: Vec<_> = layout
        .layers
        .iter()
        .map(|layer| (&*layer.name, layer.is_visible))
        .collect();
    assert_eq!(
        layers,
        [("Track", true), ("Tunnel", false), ("Gebäude", true)]
    );
    let of_pieces: Vec<_> = layout.pieces.iter().map(|piece| piece.layer).collect();
    assert_eq!(of_pieces, [0, 0, 0, 1, 0]);
    assert!(layout.drawings.iter().all(|drawing| drawing.layer == 2));
}

#[test]
fn lines_and_texts_keep_their_place_and_shape() {
    let layout = read(&station());
    let shapes: Vec<_> = layout
        .drawings
        .iter()
        .map(|drawn| &drawn.drawing.shape)
        .collect();
    let [
        DrawingShape::Text(depot),
        DrawingShape::Line(ends),
        DrawingShape::Text(length),
        DrawingShape::Path(freehand),
        DrawingShape::Marker(tree),
    ] = shapes.as_slice()
    else {
        panic!("{shapes:?}");
    };
    assert_eq!((&*depot.text, &*length.text), ("Depot", "1,2 m"));
    assert_eq!(tree.words(), "WinTrack 943");
    assert!(tree.at.distance(DVec2::splat(90.0)) < 0.01, "{tree:?}");
    assert_at(depot.start, 10.0, 50.0, std::f64::consts::FRAC_PI_2);
    assert_eq!(ends.map(|end| end.x.round()), [-200.0, 1000.0]);
    let end = freehand.curves().last().unwrap().end();
    assert!(
        end.position.distance(DVec2::new(15.0, -179.5)) < 0.01,
        "{end:?}"
    );
}

#[test]
fn a_drawing_that_is_not_understood_is_told() {
    let mut plan = station();
    "Q1,#\n".clone_into(&mut plan.own_articles[1].1);
    let layout = read(&plan);
    assert_eq!(layout.drawings.len(), 4);
    let told = (Some(6), LayoutProblemKind::Damaged);
    assert!(problems(&layout).contains(&told));
}

#[test]
fn another_version_is_refused_by_its_name() {
    let plan = TestPlan {
        version: "9.0",
        ..station()
    };
    let refused = Err(ImportError::OtherVersion("9.0".to_owned()));
    let mut file = plan.file();
    assert_eq!(WintrackImporter.read(&file), refused);
    // The objects may be written in another way, too.
    file[5003] = 4;
    assert_eq!(WintrackImporter.read(&file), refused);
}

#[test]
fn a_damaged_file_is_refused() {
    let file = station().file();
    for size in 3..file.len() {
        let read = WintrackImporter.read(&file[..size]);
        assert_eq!(read, Err(ImportError::Damaged), "{size}");
    }
    let mut longer = file;
    longer.push(0);
    assert_eq!(WintrackImporter.read(&longer), Err(ImportError::Damaged));
    let picture = b"\x89PNG\r\n\x1a\n";
    assert_eq!(WintrackImporter.read(picture), Err(ImportError::OtherKind));
}

#[test]
fn the_seed_of_the_fuzz_target_is_the_station() {
    let seed = Path::new(env!("CARGO_MANIFEST_DIR"));
    let seed = seed.join("../../fuzz/corpus/wintrack/station.tra");
    let file = station().file();
    if std::env::var_os("SPWK_UPDATE_SPEC").is_some() {
        fs::create_dir_all(seed.parent().unwrap()).unwrap();
        fs::write(&seed, &file).unwrap();
    }
    assert!(fs::read(seed).unwrap() == file);
}

proptest! {
    #[test]
    fn a_changed_byte_never_breaks_the_import(place in any::<prop::sample::Index>(), byte: u8) {
        let mut file = station().file();
        // The picture at the beginning is not looked at.
        let place = 5003 + place.index(file.len() - 5003);
        file[place] = byte;
        if let Ok(layout) = WintrackImporter.read(&file) {
            let import =
                LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Confirmed);
            prop_assert!(import.is_ok(), "{import:?}");
        }
    }
}

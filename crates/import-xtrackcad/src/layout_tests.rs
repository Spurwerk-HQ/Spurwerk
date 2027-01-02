// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use proptest::prelude::*;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_shared_kernel::api::Scale;
use spwk_testkit::api::LayoutSample;
use spwk_testkit::api::check_layout_importer;
use spwk_track::api::Cover;
use spwk_track::api::Insulation;
use spwk_track::api::Sleepers;
use spwk_track::api::Support;
use spwk_track::api::TrackBed;

use crate::api::XtrackcadLayoutImporter;

const VERSION_7: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-7.xtc");
const VERSION_10: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-10.xtc");
const VERSION_12: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-12.xtc");
const VERSION_2: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-2.xtc");
const VERSION_8: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-8.xtc");
const VERSION_13: &str = include_str!("../../../fuzz/corpus/xtrackcad-layout/version-13.xtc");
const DRAWINGS: &[u8] = include_bytes!("../../../fuzz/corpus/xtrackcad-layout/drawings.xtc");
const ARCHIVE: &[u8] = include_bytes!("../../../fuzz/corpus/xtrackcad-layout/version-12.xtce");

fn read(file: &str) -> ImportedLayout {
    XtrackcadLayoutImporter.read(file.as_bytes()).unwrap()
}

/// The ends that each way of a piece joins.
fn ways(layout: &ImportedLayout, piece: usize) -> Vec<[Option<usize>; 2]> {
    let ImportedShape::Ways(shape) = &layout.pieces[piece].shape else {
        panic!("{:?}", layout.pieces[piece]);
    };
    shape
        .routes()
        .map(|way| [way.from(), way.to()].map(|end| end.map(|end| end.0)))
        .collect()
}

#[test]
fn keeps_the_contract_of_importers() {
    let sample = |file, [pieces, joints, drawings]: [usize; 3], problems| LayoutSample {
        file,
        pieces,
        joints,
        drawings,
        problems,
    };
    let samples = [
        sample(VERSION_7.as_bytes(), [2, 1, 1], &[]),
        sample(VERSION_10.as_bytes(), [5, 3, 4], &[]),
        sample(VERSION_12.as_bytes(), [3, 1, 4], &[33]),
        sample(ARCHIVE, [3, 1, 4], &[33]),
        sample(VERSION_2.as_bytes(), [3, 2, 4], &[]),
        sample(VERSION_8.as_bytes(), [3, 1, 3], &[]),
        sample(VERSION_13.as_bytes(), [2, 1, 1], &[]),
    ];
    check_layout_importer(&XtrackcadLayoutImporter, &samples).unwrap();
}

#[test]
fn every_joined_end_meets_its_neighbour() {
    let files = [
        VERSION_2, VERSION_7, VERSION_8, VERSION_10, VERSION_12, VERSION_13,
    ];
    for file in files {
        let layout = read(file);
        for joint in &layout.joints {
            let [one, other] = joint
                .ends
                .map(|end| layout.pieces[end.piece].shape.ends()[end.end]);
            assert!(one.position.distance(other.position) < 1e-3, "{joint:?}");
            let kink = (one.direction - other.reversed().direction).normalised();
            assert!(kink.abs().degrees() < 1e-3, "{joint:?}");
        }
    }
}

#[test]
fn an_archive_holds_the_same_layout() {
    let archive = XtrackcadLayoutImporter.read(ARCHIVE).unwrap();
    assert_eq!(archive, read(VERSION_12));
}

#[test]
fn the_ways_lead_to_the_ends() {
    let old = read(VERSION_7);
    assert_eq!(ways(&old, 0), [[Some(0), Some(1)], [Some(2), Some(3)]]);
    let layout = read(VERSION_10);
    let one_way = [[Some(0), Some(1)]];
    for (piece, expected) in [
        (0, &one_way[..]),
        (1, &one_way),
        (2, &[[Some(0), Some(1)], [Some(0), Some(2)]]),
        (3, &one_way),
        (4, &[[Some(0), None], [Some(1), None]]),
    ] {
        assert_eq!(ways(&layout, piece), expected, "{piece}");
    }
    let newest = read(VERSION_12);
    assert!((0..3).all(|piece| ways(&newest, piece) == one_way));
}

#[test]
fn a_turnout_says_what_it_is() {
    let layout = read(VERSION_10);
    let label = layout.pieces[2].label.as_ref().unwrap();
    assert_eq!(
        [&*label.tool, &*label.brand, &*label.number, &*label.name],
        ["XTrackCAD", "Maker", "T-1", "Left 9\" Turnout"]
    );
    assert_eq!(layout.pieces[0].label, None);
    assert_eq!(layout.pieces[2].scale, Scale::new(87.1));
}

#[test]
fn the_file_describes_the_whole_layout() {
    let layout = read(VERSION_10);
    assert_eq!(layout.title, "Synthetic \u{2013} Version ten");
    assert_eq!(layout.scale, Scale::new(87.1));
    assert!((layout.gauge.unwrap().millimetres() - 16.5).abs() < 1e-9);
    let layers: Vec<_> = layout
        .layers
        .iter()
        .map(|layer| (&*layer.name, layer.is_visible, layer.colour.is_some()))
        .collect();
    // The file does not describe the layer of the building.
    assert_eq!(
        layers,
        [("Main", true, true), ("", false, false), ("", true, false)]
    );
    let on: Vec<_> = layout.pieces.iter().map(|piece| piece.layer).collect();
    assert_eq!(on, [0, 1, 0, 0, 0]);
}

#[test]
fn what_is_left_out_is_counted() {
    let layout = read(VERSION_10);
    let left_out: Vec<_> = layout.left_out.into_iter().collect();
    assert_eq!(
        left_out,
        [
            (LeftOut::VehicleValues, 1),
            (LeftOut::TextFrames, 1),
            (LeftOut::LayerSettings, 1),
            (LeftOut::Room, 1),
            (LeftOut::View, 3),
        ]
    );
    assert_eq!(read(VERSION_12).left_out[&LeftOut::Controls], 2);
}

#[test]
fn track_keeps_the_heights_that_are_set() {
    let layout = read(VERSION_10);
    for (piece, end) in [(0, 0), (1, 1)] {
        let heights = &layout.pieces[piece].heights;
        assert_eq!(heights.len(), 1, "{piece}");
        assert!((heights[&end].millimetres() - 50.8).abs() < 1e-9, "{piece}");
    }
    let newest = read(VERSION_12);
    assert!((newest.pieces[0].heights[&0].millimetres() - 38.1).abs() < 1e-9);
}

#[test]
fn track_keeps_what_it_lies_on() {
    let usual = TrackBed::default();
    let beds = |file: &str| -> Vec<_> { read(file).pieces.iter().map(|piece| piece.bed).collect() };
    let hidden = TrackBed {
        cover: Cover::Hidden,
        ..usual
    };
    let street = TrackBed {
        sleepers: Sleepers::Covered,
        support: Support::Roadbed,
        ..usual
    };
    let bridge = TrackBed {
        support: Support::Bridge,
        ..usual
    };
    let newest = |look: &str| beds(&VERSION_12.replace("0 HO 18 ", &format!("0 HO {look} ")))[1];
    for (look, bed) in [("0", hidden), ("2", usual), ("22", street), ("10", bridge)] {
        assert_eq!(newest(look), bed, "{look}");
    }
    assert!(beds(VERSION_7).iter().all(|bed| *bed == usual));
}

#[test]
fn problems_are_told_with_their_lines() {
    for (from, to, expected) in [
        (
            "T 2 5.000000 1.0",
            "T 9 5.000000 1.0",
            vec![(Some(8), "LooseEnd"), (Some(18), "LooseEnd")],
        ),
        (
            "T 1 5.000000 1.0",
            "T 1 5.000000 x",
            vec![(Some(8), "LooseEnd"), (Some(18), "Damaged")],
        ),
        (
            "T 1 5.000000 1.0",
            "T 1 5.000000 0.5",
            vec![(Some(8), "Gap")],
        ),
        (
            "P \"Normal\" 1 0 2",
            "P \"Normal\" 1 0 7",
            vec![(Some(8), "BrokenWays")],
        ),
        ("TABLEEDGE", "FUTURE", vec![(Some(22), "UnknownKind")]),
        ("SCALE HO", "SCALE XY", vec![(None, "UnknownScale")]),
        ("24.000000\nEND", "24.000000", vec![(None, "CutOff")]),
        ("LAYERS 0 1", "LAYERS 0 x", vec![(Some(7), "Damaged")]),
    ] {
        assert!(VERSION_7.contains(from), "{from}");
        let problems = read(&VERSION_7.replace(from, to)).problems;
        let told: Vec<_> = problems
            .iter()
            .map(|problem| {
                let kind = format!("{:?}", problem.kind);
                let name = kind.split('(').next().unwrap_or_default();
                (problem.line, name.to_owned())
            })
            .collect();
        let expected: Vec<_> = expected
            .into_iter()
            .map(|(line, kind)| (line, kind.to_owned()))
            .collect();
        assert_eq!(told, expected, "{to}");
    }
}

#[test]
fn a_gap_in_a_rail_insulates_its_joint() {
    // The first end is that of the crossing, whose neighbour begins with an old end.
    let own = ("T 2 5.000000 1.000000 180.000000", "T 2 5 1 180 256 0 0");
    let of_neighbour = (
        "T 1 5.000000 1.000000 0.000000",
        "T4 1 5 1 0 0 0 0 0 0 0 0 1 0",
    );
    for (changes, expected) in [
        (&[][..], Insulation::None),
        (&[own], Insulation::Right),
        (&[of_neighbour], Insulation::Left),
        (&[own, of_neighbour], Insulation::Both),
    ] {
        let mut file = VERSION_7.to_owned();
        for (from, to) in changes {
            assert!(file.contains(from), "{from}");
            file = file.replace(from, to);
        }
        let layout = read(&file);
        assert_eq!(layout.problems, []);
        assert_eq!(layout.joints[0].insulation, expected);
    }
}

#[test]
fn the_width_of_a_gap_is_told() {
    let file = VERSION_7.replace("T 1 5.000000 1.0", "T 1 5.000000 0.5");
    let problems = read(&file).problems;
    let LayoutProblemKind::Gap(gap) = &problems[0].kind else {
        panic!("{problems:?}");
    };
    assert!((gap.inches() - 0.5).abs() < 1e-9);
}

#[test]
fn a_turnout_without_ways_keeps_its_ends() {
    let file = VERSION_7.replace("\tP \"Normal\" 1 0 2\n", "");
    let layout = read(&file);
    assert_eq!(layout.problems, []);
    assert!(matches!(&layout.pieces[0].shape, ImportedShape::Ends(ends) if ends.len() == 4));
}

#[test]
fn an_end_beside_its_track_moves_there() {
    let file = VERSION_7.replace("E 7.000000 3.0", "E 7.050000 3.0");
    let layout = read(&file);
    assert_eq!(layout.problems, []);
    let end = layout.pieces[0].shape.ends()[3];
    assert!((end.position.x - 7.0 * 25.4).abs() < 1e-6);
}

#[test]
fn a_piece_has_a_limit_of_ends() {
    let end = "\tE 5.000000 5.000000 0.000000\n";
    let layout = read(&VERSION_7.replace(end, &end.repeat(400)));
    assert_eq!(layout.pieces.len(), 1);
    assert_eq!(layout.problems[0].kind, LayoutProblemKind::Damaged);
}

#[test]
fn paths_that_repeat_their_track_have_a_limit() {
    let turnout = |steps: usize| {
        let path = "1 ".repeat(steps);
        format!(
            "TURNOUT 1 0 0 0 0 HO 2 0.0 0.0 0.0 \"\"\n\tE 0.0 0.0 270.0\n\tP \"Normal\" {path}\n\
            \tS 0 0.0 0.0 0.0 6.0 0.0\n\tEND\n"
        )
    };
    let head = "VERSION 7 4.0\nSCALE HO\n";
    let pieces = |steps| read(&format!("{head}{}END\n", turnout(steps))).pieces;
    assert_eq!(pieces(10_000).len(), 1);
    assert_eq!(pieces(10_001), []);

    let file = format!("{head}{}{}", turnout(10_000).repeat(200), turnout(1));
    let refused = XtrackcadLayoutImporter.read(file.as_bytes());
    assert_eq!(refused, Err(ImportError::TooLarge));
}

#[test]
fn other_files_and_versions_are_refused() {
    for (file, expected) in [
        ("CONTENTS x", ImportError::OtherKind),
        ("VERSION", ImportError::OtherKind),
        (
            "# x\nVERSION 14 6.0",
            ImportError::OtherVersion("14".to_owned()),
        ),
        ("PK\u{3}\u{4}", ImportError::Damaged),
    ] {
        let refused = XtrackcadLayoutImporter.read(file.as_bytes());
        assert_eq!(refused, Err(expected), "{file}");
    }
}

proptest! {
    #[test]
    fn damage_never_ends_the_program(
        which in 0..5_usize,
        changes in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..8),
    ) {
        let files = [VERSION_7.as_bytes(), VERSION_10.as_bytes(), VERSION_12.as_bytes(), DRAWINGS, ARCHIVE];
        let mut file = files[which].to_vec();
        for (place, byte) in changes {
            let place = place.index(file.len());
            file[place] = byte;
        }
        let read = XtrackcadLayoutImporter.read(&file);
        prop_assert_eq!(XtrackcadLayoutImporter.read(&file), read);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Imports the synthetic parameter file of `tests/data` and matches the layouts with it.

use proptest::prelude::{ProptestConfig, any, proptest};
use spwk_spike_import_xtrackcad::{
    ArticleMatch, CatalogueImport, Colour, Finding, FindingReason, ImportError, Limits, Omission,
    RecordProblem, ScaleTable, TrackKind, VehicleKind, import_layout, import_library,
    match_articles,
};
use thiserror as _;
use zip as _;

const PARTS: &str = include_str!("data/parts.xtp");
const VERSION_7: &str = include_str!("data/version-7.xtc");
const VERSION_10: &str = include_str!("data/version-10.xtc");
const NEAR_MM: f64 = 0.01;

fn scales() -> ScaleTable {
    ScaleTable::parse("SCALE TEST, 100.0, 0.5")
}

fn parts() -> CatalogueImport {
    import_library(PARTS.as_bytes(), &scales(), &Limits::default()).unwrap()
}

#[test]
fn a_turnout_keeps_its_names_ends_and_paths() {
    let parts = parts();
    assert_eq!(parts.name, "Synthetic parts");
    let turnout = &parts.tracks[0];
    assert_eq!(turnout.label.brand, "Maker");
    assert_eq!(turnout.label.name, "Left turnout");
    assert_eq!(turnout.label.number.as_deref(), Some("T-1"));
    assert_eq!(turnout.label.heading, "Synthetic track");
    assert_eq!(turnout.label.scale.as_deref(), Some("TEST"));
    assert_eq!(turnout.kind, TrackKind::Turnout);
    assert_eq!(turnout.gauge_mm, Some(12.7));
    assert_eq!((turnout.ends.len(), turnout.paths.len(), turnout.outline.len()), (3, 2, 1));
}

#[test]
fn an_adjustable_piece_without_indentation_and_scale_is_read() {
    let parts = parts();
    let adjustable = &parts.tracks[1];
    assert_eq!((adjustable.label.scale.as_ref(), adjustable.gauge_mm), (None, None));
    let (shortest, longest) = adjustable.adjustable_mm.unwrap();
    assert!((shortest - 25.4).abs() < NEAR_MM && (longest - 101.6).abs() < NEAR_MM);
    assert_eq!((adjustable.ends.len(), adjustable.paths.len()), (2, 1));
}

#[test]
fn a_buffer_stop_keeps_its_track_from_its_only_end() {
    let parts = parts();
    let buffer = &parts.tracks[3];
    assert_eq!(buffer.kind, TrackKind::DeadEnd);
    let [path] = buffer.paths.as_slice() else {
        panic!("{:?}", buffer.paths);
    };
    assert_eq!((path.from_end, path.to_end), (0, None));
    assert!((path.segments[0].start().x_mm - 76.2).abs() < NEAR_MM);
    assert!(path.segments[0].end().x_mm.abs() < NEAR_MM);
}

#[test]
fn buildings_and_vehicles_keep_their_measures() {
    let parts = parts();
    let [shed, unnamed] = parts.structures.as_slice() else {
        panic!("{:?}", parts.structures);
    };
    assert_eq!((shed.outline.len(), shed.texts[0].text.as_str()), (1, "Shed"));
    let roof = shed.outline[0].style;
    assert_eq!((roof.colour, roof.is_filled), (Colour { red: 0, green: 0, blue: 255 }, true));
    assert!((shed.texts[0].style.height_mm - 2.1167).abs() < NEAR_MM);
    let heights: Vec<_> =
        shed.pier_heights.iter().map(|height| (height.name.as_str(), height.height_mm)).collect();
    assert_eq!(heights, [("1", 12.7), ("2", 25.4)]);
    assert_eq!((unnamed.label.brand.as_str(), unnamed.label.number.as_ref()), ("", None));
    assert_eq!(unnamed.label.name, "Only a name");
    let [wagon] = parts.vehicles.as_slice() else {
        panic!("{:?}", parts.vehicles);
    };
    let wagon = &wagon.model;
    assert_eq!((wagon.prototype.as_str(), wagon.name.as_str()), ("Box wagon", "Green"));
    assert_eq!((wagon.railway.as_str(), wagon.vehicle_number.as_str()), ("Railway", "12"));
    assert_eq!(wagon.kind, Some(VehicleKind::Freight));
    assert!((wagon.length_mm - 152.4).abs() < NEAR_MM);
    assert!((wagon.coupled_length_mm - 165.1).abs() < NEAR_MM);
    assert!((wagon.bogie_distance_mm.unwrap() - 101.6).abs() < NEAR_MM);
}

#[test]
fn what_is_left_out_is_a_finding() {
    let line = |text: &str| PARTS.lines().position(|line| line.starts_with(text)).unwrap() + 1;
    assert_eq!(
        parts().findings,
        [
            Finding {
                line: line("TURNOUT TEST \"Nameless"),
                reason: FindingReason::Damaged(RecordProblem::Quote),
            },
            Finding {
                line: line("CARPROTO"),
                reason: FindingReason::NotImported("CARPROTO".to_owned()),
            },
        ]
    );
}

#[test]
fn what_is_left_out_on_purpose_is_counted() {
    let omitted: Vec<_> = parts().omitted.iter().collect();
    assert_eq!(omitted, [(Omission::VehicleAppearance, 1), (Omission::DesignerInput, 1)]);
}

#[test]
fn articles_are_matched_by_name_and_shape() {
    let plan =
        |layout: &str| import_layout(layout.as_bytes(), &scales(), &Limits::default()).unwrap();
    let entries = parts().tracks;
    assert_eq!(
        match_articles(&plan(VERSION_10), &entries),
        [
            ArticleMatch::Free,
            ArticleMatch::Free,
            ArticleMatch::Found(0),
            ArticleMatch::Free,
            ArticleMatch::Free
        ]
    );
    assert_eq!(
        match_articles(&plan(VERSION_7), &entries),
        [ArticleMatch::OtherShape(2), ArticleMatch::Free]
    );
    assert_eq!(match_articles(&plan(VERSION_10), &[])[2], ArticleMatch::Missing);
    let other_scale = VERSION_10.replace("SCALE TEST", "SCALE Other");
    assert_eq!(match_articles(&plan(&other_scale), &entries)[2], ArticleMatch::Missing);
}

#[test]
fn other_files_and_large_ones_are_refused() {
    let import = |bytes: &[u8], limits| import_library(bytes, &scales(), &limits);
    let layout = import(VERSION_7.as_bytes(), Limits::default());
    assert!(matches!(layout, Err(ImportError::NotALibrary)));
    let limits = Limits { objects: 2, ..Limits::default() };
    let large = import(PARTS.as_bytes(), limits);
    assert!(matches!(large, Err(ImportError::LimitExceeded("objects"))));
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    #[test]
    fn damaged_files_never_panic(
        place in any::<proptest::sample::Index>(),
        noise in proptest::collection::vec(any::<u8>(), 0..40),
    ) {
        let mut bytes = PARTS.as_bytes().to_vec();
        let start = place.index(bytes.len());
        let end = (start + noise.len()).min(bytes.len());
        bytes.splice(start..end, noise);
        drop(import_library(&bytes, &scales(), &Limits::default()));
    }
}

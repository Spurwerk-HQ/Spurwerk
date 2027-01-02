// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use proptest::prelude::*;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::Measures;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::SkipReason;
use spwk_testkit::api::ImportSample;
use spwk_testkit::api::check_catalogue_importer;

use crate::api::XtrackcadImporter;

/// An invented file with a straight, a curve, a turnout, a house, a crossover without a scale, a
/// line that no version of the format has and a way with a gap.
const SAMPLE: &str = include_str!("../../../fuzz/corpus/xtrackcad/every-object.xtp");

/// An invented file with a scale of its own, every kind of curve, positions with several ways and
/// backward steps, and a name in Windows-1252.
const LINES: &[u8] = include_bytes!("../../../fuzz/corpus/xtrackcad/every-line.xtp");

fn read(file: &str) -> ImportedArticles {
    XtrackcadImporter.read(file.as_bytes(), "").unwrap()
}

fn article<'a>(read: &'a ImportedArticles, number: &str) -> &'a Article {
    let mut articles = read.set.articles();
    articles
        .find(|article| article.number().unwrap().number == number)
        .unwrap()
}

#[test]
fn keeps_the_contract_of_importers() {
    let samples = [
        ImportSample {
            file: SAMPLE.as_bytes(),
            articles: 3,
            skipped: &[Some(29), Some(33), Some(36)],
        },
        ImportSample {
            file: LINES,
            articles: 3,
            skipped: &[Some(6)],
        },
    ];
    check_catalogue_importer(&XtrackcadImporter, &samples).unwrap();
}

#[test]
fn the_preview_tells_everything_that_the_file_holds() {
    let read = read(SAMPLE);
    assert_eq!(read.set.source().collection, "Example track in N");
    assert_eq!(read.other_entries, 1);
    let skipped: Vec<_> = read
        .skipped
        .iter()
        .map(|entry| (entry.name.as_str(), entry.reason))
        .collect();
    assert_eq!(
        skipped,
        [
            ("Example Crossover X1", SkipReason::Scale),
            ("Example Future F1", SkipReason::Unreadable),
            ("Example Broken B1", SkipReason::Shape),
        ]
    );
}

#[test]
fn a_file_may_bring_its_own_scale_and_name_others() {
    let track = "TURNOUT Own \"Example\tS\tS1\"\n\tP \"Normal\" 1\n\tE 0 0 270\n\tE 4 0 90\n\
        \tS 0 0 0 0 4 0\n\tEND\n";
    let read = read(&format!("SCALE Own, 50, 0.5\nINCLUDE more.xtp\n{track}"));
    assert_eq!(read.set.source().collection, "XTrackCAD");
    let article = article(&read, "S1");
    assert!((article.track.gauge.millimetres() - 12.7).abs() < 1e-9);
    let [skipped] = read.skipped.as_slice() else {
        panic!("{:?}", read.skipped);
    };
    assert_eq!((skipped.line, &*skipped.name), (Some(2), "more.xtp"));
    assert_eq!(skipped.reason, SkipReason::OtherFile);
}

#[test]
fn every_kind_of_line_gives_its_track() {
    let read = XtrackcadImporter.read(LINES, "").unwrap();
    assert_eq!(read.other_entries, 2);
    let easement = article(&read, "J1");
    assert_eq!(easement.name("en"), Some("Übergangsbogen"));
    let routes = |number| article(&read, number).track.geometry.routes();
    let curves = |number| {
        routes(number)
            .map(|route| route.curves().len())
            .collect::<Vec<_>>()
    };
    assert_eq!(curves("J1"), [2]);
    assert_eq!(curves("W1"), [2]);
    assert_eq!(curves("D1"), [1; 4]);
}

#[test]
fn single_curves_have_measures() {
    let read = read(SAMPLE);
    let [straight, curve, turnout] = ["S4", "C10", "T1"].map(|number| article(&read, number));
    assert_eq!(straight.name("en"), Some("Straight 4\""));
    let Measures::Straight { length } = &straight.track.measures else {
        panic!("{straight:?}");
    };
    assert!((length.known().unwrap().inches() - 4.0).abs() < 1e-9);
    let Measures::Curve { radius, angle } = &curve.track.measures else {
        panic!("{curve:?}");
    };
    assert!((radius.known().unwrap().inches() - 10.0).abs() < 1e-9);
    assert!((angle.known().unwrap().degrees() - 30.0).abs() < 1e-9);
    assert_eq!(turnout.track.measures, Measures::Other);
}

#[test]
fn the_ways_of_a_turnout_lead_to_its_endpoints() {
    let read = read(SAMPLE);
    let geometry = &article(&read, "T1").track.geometry;
    let ends: Vec<_> = geometry
        .routes()
        .map(|route| (route.from().unwrap(), route.to().unwrap()))
        .collect();
    let [first, second, third] = [0, 1, 2].map(EndpointIndex);
    assert_eq!(ends, [(first, second), (first, third)]);
    for route in geometry.routes() {
        for (curve, end) in [
            (route.curves().first().unwrap().reversed(), route.from()),
            (*route.curves().last().unwrap(), route.to()),
        ] {
            let endpoint = geometry.endpoint(end.unwrap()).unwrap();
            let kink = (endpoint.direction - curve.end().direction).normalised();
            assert!(kink.degrees().abs() < 1e-3, "{kink:?}");
        }
    }
}

#[test]
fn articles_keep_their_ids_when_the_file_changes() {
    let before = read(SAMPLE);
    let after = read(&SAMPLE.replace("Sectional track", "Track"));
    let ids = |read: &ImportedArticles| -> Vec<ArticleId> {
        read.set.articles().map(|article| article.id).collect()
    };
    assert_eq!(ids(&before), ids(&after));
    assert_ne!(before.set.id(), after.set.id());
}

#[test]
fn articles_with_one_number_are_told_apart() {
    let twice = SAMPLE.replace("Curve\tC10", "Curve\tS4");
    let read = read(&twice);
    assert_eq!(read.set.articles().len(), 3);
}

proptest! {
    #[test]
    fn no_file_brings_the_importer_down(
        lines in prop::collection::vec("[EPSCX3]? ?(\"[a-z\t\"]{0,6}\")?( -?[0-9.]{1,3}){0,9}|END|TURNOUT N \".*", 0..40)
    ) {
        let file = format!("CONTENTS x\nTURNOUT N \"x\"\n{}", lines.join("\n"));
        prop_assert!(XtrackcadImporter.read(file.as_bytes(), "").is_ok());
    }
}

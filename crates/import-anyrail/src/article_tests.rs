// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::Arc;

use proptest::prelude::*;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::Origin;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Recognition;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::ImportedArticles;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::SkipReason;
use spwk_shared_kernel::api::LONGEST_TEXT;
use spwk_testkit::api::ImportSample;
use spwk_testkit::api::check_catalogue_importer;

use crate::api::AnyrailImporter;
use crate::api::AnyrailLayoutImporter;
use crate::schema::Name;
use crate::test_archive::Edition;
use crate::test_plan::LEFT;
use crate::test_plan::RIGHT;
use crate::test_plan::TestPlan;
use crate::test_plan::end;
use crate::test_plan::part;
use crate::test_plan::station;
use crate::test_plan::straight;
use crate::test_plan::straight_piece;

const FILE_NAME: &str = "station.any";

fn read(plan: &TestPlan) -> ImportedArticles {
    let file = Edition::LAST.file(&plan.object());
    AnyrailImporter.read(&file, FILE_NAME).unwrap()
}

fn article<'a>(read: &'a ImportedArticles, number: &str) -> &'a Article {
    let mut articles = read.set.articles();
    let found = articles.find(|article| article.number().unwrap().number == number);
    found.unwrap()
}

fn skipped(read: &ImportedArticles) -> Vec<(&str, SkipReason)> {
    let entries = read.skipped.iter();
    entries.map(|entry| (&*entry.name, entry.reason)).collect()
}

#[test]
fn the_importer_keeps_the_rules_of_its_port() {
    let file = Edition::LAST.file(&station().object());
    let samples = [ImportSample {
        file: &file,
        articles: 2,
        skipped: &[None],
    }];
    check_catalogue_importer(&AnyrailImporter, &samples).unwrap();
}

#[test]
fn the_name_of_the_file_is_shown_as_it_is_written() {
    let file = Edition::LAST.file(&station().object());
    let read = AnyrailImporter.read(&file, "stat\u{202e}ion.any").unwrap();
    assert_eq!(read.set.source().collection, FILE_NAME);
}

#[test]
fn every_article_comes_once_with_its_measures() {
    let read = read(&station());
    let straight = article(&read, "S-23");
    assert_eq!(straight.number().unwrap().brand, "TSTA");
    let Measures::Straight { length } = &straight.track.measures else {
        panic!("{straight:?}");
    };
    assert!((length.known().unwrap().millimetres() - 230.0).abs() < 1e-6);
    let turnout = &article(&read, "W-15").track;
    assert_eq!(turnout.measures, Measures::Other);
    assert_eq!(turnout.geometry.endpoints().len(), 3);
    // Both ways of a turnout begin at its first end, which lies at the origin.
    let toe = turnout.geometry.endpoints()[0];
    assert!(toe.position.length() < 1e-9 && (toe.direction.degrees().abs() - 180.0).abs() < 1e-9);
    for way in turnout.geometry.routes() {
        assert!(
            [way.from(), way.to()]
                .iter()
                .flatten()
                .any(|end| end.0 == 0)
        );
    }
}

#[test]
fn flexible_track_and_buildings_are_no_articles() {
    let read = read(&station());
    assert_eq!(skipped(&read), [("TSTA F-90", SkipReason::Flexible)]);
    assert_eq!(read.other_entries, 1);
}

#[test]
fn the_articles_name_the_file_as_their_source() {
    let read = read(&station());
    let source = read.set.source();
    assert_eq!((&*source.tool, &*source.collection), ("AnyRail", FILE_NAME));
    let straight = article(&read, "S-23");
    assert_eq!(straight.origin, Origin::ThirdParty(source.clone()));
}

#[test]
fn a_piece_that_lies_elsewhere_and_turned_is_the_same_article() {
    let mut plan = station();
    let ends = vec![
        end(50.0, 80.0, 0.0, 0.0),
        end(50.0, 103.0, 0.0, LEFT + LEFT),
    ];
    let fields = vec![
        (
            Name::Straights,
            vec![straight([50.0, 80.0], [50.0, 103.0])].into(),
        ),
        (Name::Ends, ends.into()),
    ];
    plan.parts.push(part("S-23", fields));
    let read = read(&plan);
    assert_eq!(read.set.articles().len(), 2);
    assert_eq!(read.skipped.len(), 1);
}

#[test]
fn an_article_with_several_shapes_is_left_out() {
    let mut plan = station();
    let ends = vec![end(0.0, 80.0, 0.0, LEFT), end(11.0, 80.0, 0.0, RIGHT)];
    let fields = vec![
        (
            Name::Straights,
            vec![straight([0.0, 80.0], [11.0, 80.0])].into(),
        ),
        (Name::Ends, ends.into()),
    ];
    plan.parts.push(part("S-23", fields));
    // A third piece agrees with the first one, which changes nothing.
    plan.parts.push(straight_piece(10.0, 90.0, [0.0, 0.0]).0);
    let read = read(&plan);
    let expected = [
        ("TSTA F-90", SkipReason::Flexible),
        ("TSTA S-23", SkipReason::OtherShapes),
    ];
    assert_eq!(skipped(&read), expected);
    assert_eq!(read.set.articles().len(), 1);
}

#[test]
fn a_piece_without_a_number_is_no_article() {
    let mut plan = station();
    let nameless = plan.parts[0].with(Name::Article, "");
    plan.parts.push(nameless);
    let read = read(&plan);
    assert_eq!(skipped(&read)[0], ("TSTA", SkipReason::Unreadable));
    assert_eq!(read.set.articles().len(), 2);
}

#[test]
fn a_piece_whose_number_is_too_long_is_no_article() {
    let mut plan = station();
    for longer in [0, 1] {
        let number = "9".repeat(LONGEST_TEXT + longer);
        plan.parts.push(plan.parts[0].with(Name::Article, &*number));
    }
    let read = read(&plan);
    assert_eq!(read.set.articles().len(), 3);
    let reasons = read.skipped.iter().map(|entry| entry.reason);
    assert_eq!(
        reasons
            .filter(|reason| *reason == SkipReason::LongText)
            .count(),
        1
    );
}

#[test]
fn a_plan_without_scale_gives_no_articles() {
    let edition = Edition {
        library: 4,
        step: 0,
        ..Edition::LAST
    };
    let read = AnyrailImporter.read(&edition.file(&station().object()), FILE_NAME);
    let read = read.unwrap();
    assert_eq!(read.set.articles().len(), 0);
    let expected = [
        ("TSTA F-90", SkipReason::Flexible),
        ("TSTA S-23", SkipReason::Scale),
        ("TSTA W-15", SkipReason::Scale),
    ];
    assert_eq!(skipped(&read), expected);
}

#[test]
fn the_layout_of_the_same_plan_finds_its_articles() {
    let file = Edition::LAST.file(&station().object());
    let articles = AnyrailImporter.read(&file, FILE_NAME).unwrap();
    let catalogue = Catalogue::of(vec![Arc::new(articles.set)]);
    let layout = AnyrailLayoutImporter.read(&file).unwrap();
    let import = LayoutImport::new(&layout, &catalogue, Suggestions::Unconfirmed).unwrap();
    let recognised = import.groups().iter().filter_map(|group| {
        matches!(group.recognition, Recognition::Article(_)).then_some(group.count)
    });
    assert_eq!(recognised.sum::<usize>(), 3);
}

proptest! {
    #[test]
    fn a_changed_byte_never_breaks_the_import(place in any::<prop::sample::Index>(), byte: u8) {
        let mut file = Edition::LAST.file(&station().object());
        let place = place.index(file.len());
        file[place] = byte;
        if let Ok(read) = AnyrailImporter.read(&file, FILE_NAME) {
            for article in read.set.articles() {
                prop_assert!(article.track.gauge.millimetres() > 0.0);
            }
        }
    }
}

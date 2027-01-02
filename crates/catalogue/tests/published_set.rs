// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A data set of our own data and what keeps it from being used or published.

use std::sync::Arc;

use spwk_catalogue::api::GeometryFault;
use spwk_catalogue::api::MeasureField;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::PublishedParts;
use spwk_catalogue::api::PublishedSet;
use spwk_catalogue::api::SetFault;
use spwk_catalogue::api::Value;
use spwk_shared_kernel::api::Length;
use spwk_testkit::api::sample_published_parts;

fn changed(change: impl FnOnce(&mut PublishedParts)) -> Result<PublishedSet, SetFault> {
    let mut parts = sample_published_parts();
    change(&mut parts);
    PublishedSet::new(parts)
}

#[test]
fn a_whole_data_set_has_no_faults() {
    let set = changed(|_| {}).unwrap();
    assert!(set.faults().is_empty(), "{:?}", set.faults());
    assert_eq!(set.articles().len(), 12);
}

#[test]
fn entries_that_contradict_each_other_are_refused() {
    let repeated = changed(|parts| parts.sources.push(Arc::clone(&parts.sources[0])));
    let expected = SetFault::RepeatedSource("instructions".to_owned());
    assert_eq!(repeated, Err(expected));

    let same_number = changed(|parts| {
        parts.articles[1].numbers = parts.articles[0].numbers.clone();
    });
    let expected = SetFault::RepeatedNumber {
        brand: "Example".to_owned(),
        number: "G230".to_owned(),
    };
    assert_eq!(same_number, Err(expected));

    let same_id = changed(|parts| parts.articles[1].id = parts.articles[0].id);
    assert!(matches!(same_id, Err(SetFault::RepeatedId(_))));

    let no_system = changed(|parts| parts.systems.clear());
    let expected = SetFault::MissingSystem("Example G230".to_owned());
    assert_eq!(no_system, Err(expected));

    let no_source = changed(|parts| parts.sources.truncate(1));
    assert!(matches!(no_source, Err(SetFault::MissingSource { .. })));
}

#[test]
fn a_former_number_may_belong_to_another_article() {
    let reused = changed(|parts| {
        let mut number = parts.articles[0].numbers[0].clone();
        number.status = NumberStatus::Former;
        parts.articles[1].numbers.push(number);
    });
    assert!(reused.is_ok());
}

#[test]
fn every_gap_and_contradiction_is_named_with_its_article() {
    let set = changed(|parts| {
        parts.articles[0].names.remove("de");
        parts.articles[0].track.measures = Measures::Straight {
            length: Value::plain(Length::from_millimetres(231.0)),
        };
        parts.articles[1].track.measures = Measures::Straight {
            length: Value::Unknown,
        };
    });
    let article = "Example G230".to_owned();
    let faults = set.unwrap().faults();
    assert_eq!(
        faults[..3],
        [
            SetFault::MissingName {
                entry: article.clone(),
                language: "de"
            },
            SetFault::MissingEvidence(article.clone()),
            SetFault::Geometry {
                article,
                fault: GeometryFault::NotDerived
            },
        ]
    );
    assert_eq!(faults.len(), 4, "{faults:?}");
    let text = faults[3].to_string();
    assert!(text.starts_with("Example R360: the geometry"), "{text}");
}

#[test]
fn a_contradiction_names_the_measure() {
    let fault = GeometryFault::Contradiction(MeasureField::InnerRadius);
    assert_eq!(
        fault.to_string(),
        "the geometry contradicts the inner radius"
    );
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Layouts whose numbers are of any size.

use proptest::prelude::*;
use proptest::sample::Index;
use spwk_catalogue::api::Catalogue;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::LayoutImporter;

use crate::api::XtrackcadLayoutImporter;

const LAYOUTS: [&str; 7] = [
    include_str!("../../../fuzz/corpus/xtrackcad-layout/version-2.xtc"),
    include_str!("../../../fuzz/corpus/xtrackcad-layout/version-7.xtc"),
    include_str!("../../../fuzz/corpus/xtrackcad-layout/version-8.xtc"),
    include_str!("../../../fuzz/corpus/xtrackcad-layout/version-10.xtc"),
    include_str!("../../../fuzz/corpus/xtrackcad-layout/version-12.xtc"),
    include_str!("../../../fuzz/corpus/xtrackcad-layout/version-13.xtc"),
    include_str!("../../../fuzz/corpus/xtrackcad-layout/drawings.xtc"),
];

/// The farthest place in inches.
const FAR: f64 = 400_000.0;

/// Mostly numbers that a place, an angle or an index can have, and some of any size.
fn number() -> impl Strategy<Value = String> {
    prop_oneof![
        4 => (-FAR..=FAR).prop_map(|number| number.to_string()),
        4 => (-100.0..100.0).prop_map(|number: f64| number.to_string()),
        2 => (-4..20_i32).prop_map(|number| number.to_string()),
        1 => (-1e-6..1e-6).prop_map(|number: f64| number.to_string()),
        1 => (prop::num::f64::NORMAL | prop::num::f64::ZERO).prop_map(|number| number.to_string()),
    ]
}

/// The layout with some of its numbers replaced.
fn with_numbers(layout: &str, changes: &[(Index, String)]) -> String {
    let mut words: Vec<&str> = layout.split_inclusive([' ', '\n']).collect();
    let is_number = |word: &str| word.trim_end().parse::<f64>().is_ok();
    let places = words.iter().enumerate().filter(|(_, word)| is_number(word));
    let places: Vec<usize> = places.map(|(place, _)| place).collect();
    let replaced: Vec<(usize, String)> = changes
        .iter()
        .map(|(index, number)| {
            let place = places[index.index(places.len())];
            let end = if words[place].ends_with('\n') {
                '\n'
            } else {
                ' '
            };
            (place, format!("{number}{end}"))
        })
        .collect();
    for (place, word) in &replaced {
        words[*place] = word;
    }
    words.concat()
}

proptest! {
    #[test]
    fn numbers_of_any_size_make_a_project(
        layout in prop::sample::select(LAYOUTS.to_vec()),
        changes in prop::collection::vec((any::<Index>(), number()), 1..12),
    ) {
        let file = with_numbers(layout, &changes);
        let Ok(layout) = XtrackcadLayoutImporter.read(file.as_bytes()) else {
            return Ok(());
        };
        let again = XtrackcadLayoutImporter.read(file.as_bytes());
        prop_assert_eq!(again.as_ref(), Ok(&layout));
        for suggestions in [Suggestions::Unconfirmed, Suggestions::Confirmed] {
            let import = LayoutImport::new(&layout, &Catalogue::default(), suggestions);
            prop_assert!(import.is_ok(), "{import:?}");
        }
    }
}

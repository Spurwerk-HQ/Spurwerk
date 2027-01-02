// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Plans whose numbers are of any size.

use proptest::prelude::*;
use spwk_catalogue::api::Catalogue;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::LayoutImporter;

use crate::api::AnyrailImporter;
use crate::api::AnyrailLayoutImporter;
use crate::schema::Name;
use crate::schema::drawing;
use crate::test_archive::Edition;
use crate::test_archive::Put;
use crate::test_archive::TestObject;
use crate::test_plan::LINE;
use crate::test_plan::TestPlan;
use crate::test_plan::colour;
use crate::test_plan::curve;
use crate::test_plan::end;
use crate::test_plan::flexible;
use crate::test_plan::free_line;
use crate::test_plan::joint;
use crate::test_plan::part;
use crate::test_plan::step;
use crate::test_plan::straight;
use crate::test_plan::text;

/// The farthest place in centimetres.
const FAR: f64 = 1e6;

/// A track between two ends: a straight, a curve or flexible track, or no way at all.
#[derive(Clone, Copy, Debug)]
enum Kind {
    Straight,
    Curve,
    Flexible,
    Ends,
}

/// Mostly numbers that a place can have, and some of any size.
fn number() -> impl Strategy<Value = f64> {
    prop_oneof![
        4 => -FAR..=FAR,
        4 => -100.0..100.0,
        1 => Just(FAR),
        1 => Just(-FAR),
        1 => prop::num::f64::NORMAL | prop::num::f64::ZERO,
    ]
}

fn track() -> impl Strategy<Value = (TestObject, [TestObject; 2])> {
    let kind = prop::sample::select(vec![
        Kind::Straight,
        Kind::Curve,
        Kind::Flexible,
        Kind::Ends,
    ]);
    (kind, prop::array::uniform12(number())).prop_map(|(kind, numbers)| {
        let [x1, y1, z1, d1, x2, y2, z2, d2, a, b, c, d] = numbers;
        let ends = [end(x1, y1, z1, d1), end(x2, y2, z2, d2)];
        let [from, to] = &ends;
        let (name, line, length) = match kind {
            Kind::Flexible => {
                let controls = [[x1, y1], [a, b], [c, d], [x2, y2]];
                return (flexible([from, to], controls), ends);
            }
            Kind::Straight => (Name::Straights, straight([x1, y1], [x2, y2]), a),
            Kind::Curve => (Name::Curves, curve([x1, y1], d1, a, b), b),
            Kind::Ends => (Name::Straights, straight([a, b], [c, d]), a),
        };
        let fields = vec![
            (Name::Steps, vec![step([from, to], &line, length)].into()),
            (name, vec![line].into()),
            (Name::Ends, Put::from(vec![from, to])),
        ];
        (part("T-1", fields), ends)
    })
}

#[test]
fn a_text_and_an_arc_without_a_sensible_direction_are_left_out() {
    let layout = |direction: f64| {
        let words = text("Depot").with(Name::Direction, direction);
        let arc = curve([0.0, 0.0], direction, 10.0, 1.0);
        let mut line = colour(LINE, [0, 0, 0]);
        line.extend([(Name::IsVisible, 1.into()), (Name::LineWidth, 0.1.into())]);
        let arc = line
            .into_iter()
            .fold(arc, |arc, (name, put)| arc.with(name, put));
        let plan = TestPlan {
            parts: vec![part("B-1", vec![(Name::Arcs, vec![arc].into())])],
            texts: vec![words],
            ..TestPlan::default()
        };
        AnyrailLayoutImporter
            .read(&Edition::LAST.file(&plan.object()))
            .unwrap()
    };
    assert_eq!(layout(1e306).drawings.len(), 2);
    assert_eq!(layout(1e307).drawings.len(), 0);
}

proptest! {
    #[test]
    fn numbers_of_any_size_make_a_project(
        tracks in prop::collection::vec(track(), 1..4),
        corners in prop::collection::vec([number(), number()], 0..4),
    ) {
        let pairs = tracks.iter().zip(tracks.iter().skip(1));
        let joints = pairs.map(|((one, [_, from]), (other, [to, _]))| {
            joint([one, other], [from, to], false)
        });
        let plan = TestPlan {
            joints: joints.collect(),
            lines: vec![free_line(&drawing::MULTI_LINE, &corners)],
            parts: tracks.into_iter().map(|(track, _)| track).collect(),
            ..TestPlan::default()
        };
        let file = Edition::LAST.file(&plan.object());
        let layout = AnyrailLayoutImporter.read(&file).unwrap();
        prop_assert_eq!(&AnyrailLayoutImporter.read(&file).unwrap(), &layout);
        let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
        prop_assert!(import.is_ok(), "{import:?}");
        let articles = AnyrailImporter.read(&file, "");
        prop_assert_eq!(&AnyrailImporter.read(&file, ""), &articles);
        let articles = articles.unwrap().set;
        let known = Catalogue::of(vec![articles.into()]);
        let import = LayoutImport::new(&layout, &known, Suggestions::Unconfirmed);
        prop_assert!(import.is_ok(), "{import:?}");
    }
}

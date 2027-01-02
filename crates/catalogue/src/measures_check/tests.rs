// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests of the check of geometry against measures.

use proptest::prelude::*;
use spwk_shared_kernel::api::Scale;

use super::*;
use crate::test_measures;
use crate::test_measures::degrees;
use crate::test_measures::mm;

fn article(measures: Measures, geometry: &Measures, origin: GeometryOrigin) -> TrackArticle {
    TrackArticle {
        scale: Scale::new(87.0).unwrap(),
        gauge: Length::from_millimetres(16.5),
        systems: Vec::new(),
        measures,
        geometry: geometry.geometry().unwrap(),
        geometry_origin: origin,
    }
}

const fn stated() -> GeometryOrigin {
    GeometryOrigin::Stated(None)
}

fn refused(field: MeasureField) -> Result<(), GeometryFault> {
    Err(GeometryFault::Contradiction(field))
}

#[test]
fn geometry_of_the_measures_agrees_with_them() {
    for measures in test_measures::all() {
        for origin in [GeometryOrigin::Derived, stated()] {
            let article = article(measures.clone(), &measures, origin);
            assert_eq!(article.check(), Ok(()), "{measures:?}");
        }
    }
}

#[test]
fn derived_geometry_is_the_computed_one() {
    let straight = |length| Measures::Straight { length: mm(length) };
    let other = article(straight(200.0), &straight(200.05), GeometryOrigin::Derived);
    assert_eq!(other.check(), Err(GeometryFault::NotDerived));
    let open = Measures::Straight {
        length: Value::Unknown,
    };
    let open = article(open, &straight(200.0), GeometryOrigin::Derived);
    let fault = GeometryFault::NotDerivable(MeasuresError::Open);
    assert_eq!(open.check(), Err(fault));
}

#[test]
fn stated_geometry_keeps_within_the_tolerances() {
    let curve = |radius, angle| Measures::Curve { radius, angle };
    let drawn = curve(mm(360.4), degrees(30.0));
    let check = |radius, angle| article(curve(radius, angle), &drawn, stated()).check();
    assert_eq!(
        check(mm(360.0), degrees(30.0)),
        refused(MeasureField::Radius)
    );
    assert_eq!(
        check(mm(360.4), degrees(29.8)),
        refused(MeasureField::Angle)
    );
    assert_eq!(check(Value::Unknown, degrees(30.0)), Ok(()));
    let loose = Value::Known {
        value: Length::from_millimetres(360.0),
        tolerance: Some(Length::from_millimetres(0.5)),
        evidence: None,
    };
    assert_eq!(check(loose, degrees(30.0)), Ok(()));
}

#[test]
fn the_side_counts() {
    let (left, right) = (
        test_measures::turnout(Side::Left),
        test_measures::turnout(Side::Right),
    );
    let turnout = article(left, &right, stated());
    assert_eq!(turnout.check(), refused(MeasureField::Side));
    let left = test_measures::crossing(Side::Left);
    let crossing = article(left, &test_measures::crossing(Side::Right), stated());
    assert_eq!(crossing.check(), refused(MeasureField::Side));
}

#[test]
fn the_ways_have_to_fit_the_kind() {
    let turnout = test_measures::turnout(Side::Left);
    for measures in test_measures::all() {
        let article = article(
            measures.clone(),
            &Measures::Straight { length: mm(900.0) },
            stated(),
        );
        let is_plain = matches!(
            measures,
            Measures::Straight { .. } | Measures::Curve { .. } | Measures::Flex { .. }
        );
        let is_table = matches!(
            measures,
            Measures::Turntable { .. } | Measures::TransferTable { .. }
        );
        if !is_plain && !is_table {
            assert_eq!(article.check(), Err(GeometryFault::Kind), "{measures:?}");
        }
    }
    let straight = Measures::Straight { length: mm(200.0) };
    let straight = article(straight, &turnout, stated());
    assert_eq!(straight.check(), Err(GeometryFault::Kind));
}

#[test]
fn a_table_is_measured_at_its_exits() {
    let table = Measures::Turntable {
        diameter: mm(300.0),
        division: degrees(15.0),
    };
    let table = article(table, &test_measures::turntable(), stated());
    assert_eq!(table.check(), refused(MeasureField::Division));
    let transfer = |spacing, tracks| Measures::TransferTable {
        length: mm(300.0),
        spacing: mm(spacing),
        tracks: Value::plain(tracks),
    };
    let check = |measures| article(measures, &test_measures::transfer_table(), stated()).check();
    assert_eq!(check(transfer(61.0, 4)), refused(MeasureField::Spacing));
    assert_eq!(check(transfer(60.0, 5)), refused(MeasureField::Tracks));
}

proptest! {
    #[test]
    fn a_contradiction_names_its_measure(difference in 0.2..20.0) {
        let changed = |length, lead, radius| Measures::Turnout {
            length: mm(length),
            lead: mm(lead),
            radius: mm(radius),
            angle: degrees(20.0),
            side: Side::Left,
        };
        let drawn = test_measures::turnout(Side::Left);
        let cases = [
            (changed(200.0 + difference, 10.0, 500.0), MeasureField::Length),
            (changed(200.0, 10.0 + difference, 500.0), MeasureField::Lead),
            (changed(200.0, 10.0, 500.0 - difference), MeasureField::Radius),
        ];
        for (measures, field) in cases {
            prop_assert_eq!(article(measures, &drawn, stated()).check(), refused(field));
        }
    }
}

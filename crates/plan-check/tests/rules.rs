// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The built-in checks against the contract of their port and small layouts.

#![expect(
    clippy::unwrap_used,
    reason = "a helper that fails has to fail its test"
)]

use glam::DVec2;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_plan_check::api::CheckRule;
use spwk_plan_check::api::Finding;
use spwk_plan_check::api::LooseEnds;
use spwk_plan_check::api::MinimumRadius;
use spwk_plan_check::api::PlanCheck;
use spwk_plan_check::api::Severity;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::check_check_rule;

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

fn straight(from: f64, to: f64) -> Curve {
    Curve::between(DVec2::new(from, 0.0), DVec2::new(to, 0.0)).unwrap()
}

fn arc(start: Pose, radius: f64, degrees: f64) -> Curve {
    let angle = Angle::from_degrees(degrees);
    Curve::arc(start, mm(radius), Side::Left, angle).unwrap()
}

fn at(x: f64, y: f64, degrees: f64) -> Pose {
    Pose::new(DVec2::new(x, y), Angle::from_degrees(degrees))
}

/// A Project with a minimum radius and a gauge and with one piece for each of `curves`.
fn layout(minimum: Option<f64>, gauge: Option<f64>, curves: Vec<Curve>) -> Project {
    let mut editor = Editor::new(Project::default());
    let settings = ProjectSettings::default()
        .with_minimum_radius(minimum.map(mm))
        .and_then(|settings| settings.with_gauge(gauge.map(mm)))
        .unwrap();
    editor.execute(Command::ChangeSettings(settings)).unwrap();
    let layer = editor.project().track().layers().first().unwrap().id;
    for curve in curves {
        let curves = vec![curve];
        editor
            .execute(Command::PlaceFree { curves, layer })
            .unwrap();
    }
    editor.project().clone()
}

/// A closed circle of `radius` from two halves.
fn circle(radius: f64) -> Vec<Curve> {
    let half = arc(at(0.0, 0.0, 0.0), radius, 180.0);
    vec![arc(half.end(), radius, 180.0), half]
}

fn find(rule: &dyn CheckRule, project: &Project) -> Vec<Finding> {
    let mut findings = Vec::new();
    rule.check(project, &mut findings);
    findings
}

#[test]
fn the_minimum_radius_keeps_the_contract() {
    let easement = |radius: f64| {
        let tight = Pose::new(DVec2::ZERO, Angle::ZERO);
        let curvature = spwk_geometry::api::Curvature::from_radius(mm(radius), Side::Right);
        let straight = spwk_geometry::api::Curvature::per_millimetre(0.0);
        Curve::clothoid(tight, mm(100.0), straight, curvature).unwrap()
    };
    let sound = [
        layout(None, None, circle(100.0)),
        layout(Some(360.0), None, circle(360.0)),
        layout(
            Some(360.0),
            None,
            vec![straight(0.0, 100.0), easement(360.0)],
        ),
    ];
    let faulty = [
        (layout(Some(360.0), None, circle(359.99)), 2),
        (layout(Some(360.0), None, vec![easement(359.0)]), 1),
    ];
    check_check_rule(&MinimumRadius, &sound, &faulty).unwrap();
}

#[test]
fn a_tight_curve_is_marked_where_it_is_tightest() {
    let quarter = arc(at(0.0, 0.0, 0.0), 300.0, 90.0);
    let findings = find(&MinimumRadius, &layout(Some(360.0), None, vec![quarter]));
    let [finding] = findings.as_slice() else {
        panic!("{findings:?}");
    };
    let middle = 300.0 * std::f64::consts::FRAC_1_SQRT_2;
    let place = DVec2::new(middle, 300.0 - middle);
    assert!(finding.place.distance(place) < 1e-9, "{}", finding.place);
    assert_eq!(finding.severity, Severity::Error);
    assert_eq!(finding.lengths[1], ("minimum", mm(360.0)));
}

#[test]
fn loose_ends_keep_the_contract() {
    let sound = [Project::default(), layout(None, None, circle(360.0))];
    let line = |gap: f64| vec![straight(0.0, 100.0), straight(100.0 + gap, 200.0)];
    let faulty = [
        (layout(None, None, line(0.0)), 2),
        (layout(None, None, line(5.0)), 3),
        (layout(None, None, line(5.1)), 4),
        (layout(None, Some(45.0), line(22.5)), 3),
        (layout(None, Some(45.0), line(22.6)), 4),
    ];
    check_check_rule(&LooseEnds, &sound, &faulty).unwrap();
}

#[test]
fn a_gap_is_a_warning_between_both_pieces() {
    let curves = vec![straight(0.0, 100.0), straight(103.0, 200.0)];
    let project = layout(None, None, curves);
    let check = PlanCheck::new(vec![Box::new(LooseEnds), Box::new(MinimumRadius)]);
    let findings = check.findings(&project);
    let severities: Vec<_> = findings.iter().map(|finding| finding.severity).collect();
    let expected = [Severity::Warning, Severity::Note, Severity::Note];
    assert_eq!(severities, expected);
    let gap = &findings[0];
    let pieces: Vec<ObjectId> = project.track().pieces().map(|piece| piece.id).collect();
    assert_eq!((gap.piece, gap.other), (pieces[0], Some(pieces[1])));
    assert_eq!(gap.lengths, [("gap", mm(3.0))]);
    assert!(gap.place.distance(DVec2::new(101.5, 0.0)) < 1e-9);
}

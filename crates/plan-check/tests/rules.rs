// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The built-in checks against the contract of their port and small layouts.

#![expect(
    clippy::unwrap_used,
    reason = "a helper that fails has to fail its test"
)]

use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::Measures;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_geometry::api::Side;
use spwk_plan_check::api::CheckRule;
use spwk_plan_check::api::Finding;
use spwk_plan_check::api::LooseEnds;
use spwk_plan_check::api::MinimumRadius;
use spwk_plan_check::api::Overlaps;
use spwk_plan_check::api::PlanCheck;
use spwk_plan_check::api::Report;
use spwk_plan_check::api::Severity;
use spwk_plan_check::api::StrandedTrack;
use spwk_project::api::Command;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_testkit::api::check_check_rule;
use spwk_testkit::api::sample_track_articles;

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
    let mut report = Report::new(&|| false);
    rule.check(project, &mut report);
    report.into_findings()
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
    let findings = check.findings(&project, &|| false).unwrap();
    let severities: Vec<_> = findings.iter().map(|finding| finding.severity).collect();
    let expected = [Severity::Warning, Severity::Note, Severity::Note];
    assert_eq!(severities, expected);
    let gap = &findings[0];
    let pieces: Vec<ObjectId> = project.track().pieces().map(|piece| piece.id).collect();
    assert_eq!((gap.piece, gap.other), (pieces[0], Some(pieces[1])));
    assert_eq!(gap.lengths, [("gap", mm(3.0))]);
    assert!(gap.place.distance(DVec2::new(101.5, 0.0)) < 1e-9);
}

/// Straights from one point to another.
fn lines(ends: &[[f64; 4]]) -> Vec<Curve> {
    let line = |[x, y, to_x, to_y]: &[f64; 4]| {
        Curve::between(DVec2::new(*x, *y), DVec2::new(*to_x, *to_y)).unwrap()
    };
    ends.iter().map(line).collect()
}

#[test]
fn overlaps_keep_the_contract() {
    let gauge = Some(16.0);
    let sound = [
        Project::default(),
        layout(None, gauge, circle(360.0)),
        // Track beside track, just out of reach.
        layout(
            None,
            gauge,
            lines(&[[0.0, 0.0, 200.0, 0.0], [0.0, 8.0, 200.0, 8.0]]),
        ),
        // Pieces that follow each other, with a short one between them and with a gap.
        layout(
            None,
            gauge,
            lines(&[
                [0.0, 0.0, 100.0, 0.0],
                [100.0, 0.0, 104.0, 0.0],
                [104.0, 0.0, 200.0, 0.0],
                [203.0, 0.0, 300.0, 0.0],
            ]),
        ),
    ];
    let base = [0.0, 0.0, 200.0, 0.0];
    let faulty = [
        [100.0, -50.0, 100.0, 50.0],
        // Nearly along the other track, under it, and only its end on it.
        [0.0, -20.0, 200.0, 20.0],
        [20.0, 0.0, 180.0, 0.0],
        [100.0, 0.0, 100.0, 90.0],
        // Too close beside it.
        [0.0, 7.9, 200.0, 7.9],
        // Behind its end, but too far over it.
        [170.0, 0.0, 300.0, 0.0],
        base,
    ];
    let faulty = faulty.map(|other| (layout(None, gauge, lines(&[base, other])), 1));
    check_check_rule(&Overlaps, &sound, &faulty).unwrap();
}

#[test]
fn a_loop_that_crosses_the_track_it_comes_from_is_found_at_the_crossing() {
    let straight = Curve::between(DVec2::ZERO, DVec2::new(1000.0, 0.0)).unwrap();
    let back = arc(straight.end(), 200.0, 270.0);
    let down = Curve::straight(back.end(), mm(400.0)).unwrap();
    let project = layout(None, None, vec![straight, back, down]);
    let findings = find(&Overlaps, &project);
    let [finding] = findings.as_slice() else {
        panic!("{findings:?}");
    };
    let crossing = DVec2::new(800.0, 0.0);
    assert!(finding.place.distance(crossing) < 1e-6, "{}", finding.place);
    assert_eq!(finding.severity, Severity::Warning);
}

#[test]
fn track_over_track_of_another_layer_is_only_noted() {
    let mut editor = Editor::new(layout(None, None, lines(&[[0.0, 0.0, 200.0, 0.0]])));
    editor
        .execute(Command::AddLayer("Upper".to_owned()))
        .unwrap();
    let layer = editor.project().track().layers().last().unwrap().id;
    let curves = lines(&[[100.0, -50.0, 100.0, 50.0]]);
    editor
        .execute(Command::PlaceFree { curves, layer })
        .unwrap();
    let findings = find(&Overlaps, editor.project());
    let severities: Vec<_> = findings.iter().map(|finding| finding.severity).collect();
    assert_eq!(severities, [Severity::Note]);
}

#[test]
fn track_of_any_length_is_compared_with_what_lies_on_it() {
    let long = [0.0, 0.0, 9e6, 0.0];
    for other in [
        [4_000_003.0, 4.0, 4_000_103.0, 4.0],
        [4_500_001.0, -4e6, 4_500_004.0, 5e6],
    ] {
        let project = layout(None, Some(16.0), lines(&[long, other]));
        let findings = find(&Overlaps, &project);
        assert_eq!(findings.len(), 1, "{other:?}");
    }
}

#[test]
fn stranded_track_keeps_the_contract() {
    let line = [[0.0, 0.0, 100.0, 0.0], [100.0, 0.0, 200.0, 0.0]];
    let apart = [[0.0, 50.0, 90.0, 50.0], [0.0, 90.0, 90.0, 90.0]];
    let sound = [
        Project::default(),
        layout(None, None, circle(360.0)),
        layout(None, None, lines(&line)),
    ];
    let twins = [[0.0, 0.0, 100.0, 0.0], [0.0, 50.0, 100.0, 50.0]];
    let faulty = [
        (layout(None, None, lines(&[line, apart].concat())), 2),
        (layout(None, None, lines(&twins)), 1),
    ];
    check_check_rule(&StrandedTrack, &sound, &faulty).unwrap();

    let findings = find(&StrandedTrack, &faulty[0].0);
    let lengths = findings.iter().map(|finding| finding.lengths.clone());
    let lengths: Vec<_> = lengths.flatten().collect();
    assert_eq!(lengths, [("length", mm(90.0)); 2]);
    let first = faulty[1].0.track().pieces().next().unwrap().id;
    assert_ne!(find(&StrandedTrack, &faulty[1].0)[0].piece, first);
}

#[test]
fn a_heap_of_track_has_a_finding_for_each_end() {
    let project = layout(None, None, vec![straight(0.0, 100.0); 50]);
    let findings = find(&LooseEnds, &project);
    assert!(findings.len() <= 100, "{}", findings.len());
    let is_gap = |finding: &Finding| finding.other.is_some();
    assert!(findings.iter().all(is_gap));
}

#[test]
fn an_end_belongs_to_the_nearest_one() {
    let project = layout(
        None,
        None,
        vec![
            straight(0.0, 100.0),
            straight(104.0, 200.0),
            straight(101.0, 300.0),
        ],
    );
    let findings = find(&LooseEnds, &project);
    let gaps = findings
        .iter()
        .filter_map(|finding| Some(finding.lengths.first()?.1));
    assert_eq!(gaps.collect::<Vec<_>>(), [mm(1.0), mm(3.0)]);
}

#[test]
fn a_run_ends_between_two_places_of_a_track() {
    let project = layout(
        None,
        None,
        lines(&[[0.0, 0.0, 200.0, 0.0], [0.0, 2.0, 200.0, 2.0]]),
    );
    let asked = std::cell::Cell::new(0);
    let is_outdated = || asked.replace(asked.get() + 1) > 2;
    let mut report = Report::new(&is_outdated);
    Overlaps.check(&project, &mut report);
    assert_eq!(report.into_findings(), []);
}

#[test]
fn an_outdated_run_finds_nothing() {
    let project = layout(None, None, circle(100.0));
    let check = PlanCheck::new(vec![Box::new(Overlaps), Box::new(LooseEnds)]);
    assert_eq!(check.findings(&project, &|| true), None);
    assert_eq!(check.findings(&project, &|| false), Some(Vec::new()));
}

#[test]
fn free_exits_of_a_turntable_are_no_loose_ends() {
    let mut editor = Editor::new(layout(None, None, Vec::new()));
    let layer = editor.project().track().layers()[0].id;
    let is_table = |article: &Article| matches!(article.track.measures, Measures::Turntable { .. });
    let table = sample_track_articles().into_iter().find(is_table).unwrap();
    let place = Command::PlaceArticle {
        article: Arc::new(table),
        placement: Placement::IDENTITY,
        layer,
    };
    editor.execute(place).unwrap();
    assert_eq!(find(&LooseEnds, editor.project()), []);
}

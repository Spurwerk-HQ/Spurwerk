// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The limits of plans, each kept and passed by one.

use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::SkipReason;
use spwk_shared_kernel::api::Length;
use spwk_track::api::DrawingShape;

use crate::api::AnyrailImporter;
use crate::api::AnyrailLayoutImporter;
use crate::schema::Name;
use crate::schema::basics::ELEMENT;
use crate::schema::figure;
use crate::schema::plan;
use crate::schema::track;
use crate::test_archive::Edition;
use crate::test_archive::Put;
use crate::test_archive::TestObject;
use crate::test_plan::LEFT;
use crate::test_plan::LINE;
use crate::test_plan::RIGHT;
use crate::test_plan::TestPlan;
use crate::test_plan::colour;
use crate::test_plan::end;
use crate::test_plan::part;
use crate::test_plan::point;
use crate::test_plan::straight;

fn plan_of(parts: Vec<TestObject>, lines: Vec<TestObject>) -> TestPlan {
    TestPlan {
        parts,
        lines,
        ..TestPlan::default()
    }
}

fn read(parts: Vec<TestObject>, lines: Vec<TestObject>) -> ImportedLayout {
    let file = Edition::LAST.file(&plan_of(parts, lines).object());
    AnyrailLayoutImporter.read(&file).unwrap()
}

/// A straight of 20 cm with an end on either side and these steps.
struct Track {
    line: TestObject,
    gap: TestObject,
    ends: [TestObject; 2],
    steps: Vec<TestObject>,
}

impl Track {
    fn new() -> Self {
        let gap = [(Name::Start, 0.0), (Name::End, 20.0)];
        let gap = gap.map(|(name, x)| (name, point(x, 0.0).into()));
        Self {
            line: straight([0.0, 0.0], [20.0, 0.0]),
            gap: TestObject::new(&track::GAP, gap),
            ends: [end(0.0, 0.0, 0.0, LEFT), end(20.0, 0.0, 0.0, RIGHT)],
            steps: Vec::new(),
        }
    }

    /// Adds a step between the ends, which runs so often along the line or the gap.
    fn step(&mut self, is_gap: bool, times: usize) {
        let track = if is_gap { &self.gap } else { &self.line };
        let segment = [
            (Name::Track, track.into()),
            (Name::From, 0.0.into()),
            (Name::To, 20.0.into()),
        ];
        let segment = TestObject::new(&track::TRACK_SEGMENT, segment);
        let segments = Put::from(vec![segment; times]);
        let route = TestObject::new(&plan::PLAN, [(Name::Segments, segments.clone())]);
        let [from, to] = &self.ends;
        let fields = [
            (Name::From, from.into()),
            (Name::To, to.into()),
            (Name::Segments, segments),
            (Name::Route, route.into()),
        ];
        self.steps.push(TestObject::new(&track::STEP, fields));
    }

    /// The number of curves of each way.
    fn ways(self) -> Vec<usize> {
        let fields = vec![
            (Name::Straights, vec![self.line].into()),
            (Name::Gaps, vec![self.gap].into()),
            (Name::Ends, self.ends.to_vec().into()),
            (Name::Steps, self.steps.into()),
        ];
        let layout = read(vec![part("X-1", fields)], Vec::new());
        assert_eq!(layout.problems, []);
        let ImportedShape::Ways(geometry) = &layout.pieces[0].shape else {
            panic!("{:?}", layout.problems);
        };
        geometry.routes().map(|way| way.curves().len()).collect()
    }
}

#[test]
fn gaps_between_the_ends_of_one_way_join_nothing() {
    for ways in 1..=2 {
        let mut track = Track::new();
        for _way in 0..ways {
            track.step(false, 1);
        }
        for _gap in 0..14 {
            track.step(true, 1);
        }
        // What the steps tell makes no sense, so the way is looked for along the lines.
        assert_eq!(track.ways(), [1], "{ways}");
    }
}

#[test]
fn the_ways_of_a_part_have_a_limit_of_curves() {
    let mut track = Track::new();
    track.step(false, 9_999);
    track.step(false, 1);
    assert_eq!(track.ways(), [9_999, 1]);

    let mut track = Track::new();
    track.step(false, 9_999);
    track.step(false, 1);
    track.step(false, 1);
    assert_eq!(track.ways(), [1]);
}

#[test]
fn a_part_has_a_limit_of_lines_and_of_steps() {
    let pieces = |lines: usize| {
        let track = Track::new();
        let fields = vec![
            (Name::Straights, vec![track.line; lines].into()),
            (Name::Ends, track.ends.to_vec().into()),
        ];
        read(vec![part("X-1", fields)], Vec::new()).pieces.len()
    };
    assert_eq!(pieces(1_000), 1);
    assert_eq!(pieces(1_001), 0);

    let mut track = Track::new();
    for _step in 0..1_001 {
        track.step(false, 1);
    }
    assert_eq!(track.ways().len(), 1_000);
}

#[test]
fn a_part_has_a_limit_of_ends() {
    let pieces = |count: usize| {
        let mut track = Track::new();
        track.step(false, 1);
        let [left, right] = &track.ends;
        let more = (2..count).map(|_| end(20.0, 0.0, 0.0, RIGHT));
        let ends: Vec<_> = [left.clone(), right.clone()]
            .into_iter()
            .chain(more)
            .collect();
        let fields = vec![
            (Name::Straights, vec![track.line.clone()].into()),
            (Name::Ends, ends.into()),
        ];
        read(vec![part("X-1", fields)], Vec::new()).pieces.len()
    };
    assert_eq!(pieces(360), 1);
    assert_eq!(pieces(361), 0);
}

#[test]
fn the_search_for_ways_ends_for_the_whole_plan() {
    // Lines upon each other, each a little longer than the one before.
    let tangled = || {
        let lines = (0_u32..100).map(|line| straight([0.0, 0.0], [20.0 + f64::from(line), 0.0]));
        let ends = (0_u32..100).map(|at| end(20.0 + f64::from(at), 0.0, 0.0, RIGHT));
        let fields = vec![
            (Name::Straights, lines.collect::<Vec<_>>().into()),
            (Name::Ends, ends.collect::<Vec<_>>().into()),
        ];
        part("X-1", fields)
    };
    let layout = read(vec![tangled(), tangled()], Vec::new());
    let kinds: Vec<_> = layout.problems.iter().map(|one| &one.kind).collect();
    assert_eq!(kinds, [&LayoutProblemKind::BrokenWays; 2]);
}

#[test]
fn the_figures_of_a_plan_have_a_limit_of_corners() {
    // A square with an entry for each corner counts five.
    let corners = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
    let corners = corners.map(|[x, y]| point(x, y));
    let mut square = colour(LINE, [0, 0, 0]);
    square.push((Name::Points, corners.to_vec().into()));
    let square = TestObject::new(&figure::POLYGON, square);
    let drawings = |figures: usize| {
        let half =
            |figures: usize| part("B-1", vec![(Name::Polygons, vec![&square; figures].into())]);
        let layout = read(vec![half(100_000), half(figures - 100_000)], Vec::new());
        let left_out = layout.left_out.get(&LeftOut::Drawings).copied();
        let figures = layout.drawings.iter().map(|one| {
            let DrawingShape::Group(group) = &one.drawing.shape else {
                panic!("{:?}", one.drawing.shape);
            };
            group.figures.len()
        });
        (figures.sum::<usize>(), left_out)
    };
    assert_eq!(drawings(200_000), (200_000, None));
    assert_eq!(drawings(200_001), (200_000, Some(1)));
}

#[test]
fn a_plan_has_a_limit_of_layers() {
    let name = "x".repeat(10_002);
    let read = |count: usize| {
        let layer = TestObject::new(&ELEMENT, [(Name::Text, name.as_str().into())]);
        let elements = TestObject::new(&ELEMENT, []);
        let layer = Put::List(vec![layer.into(), elements.into()]);
        let layers = Put::List(vec![layer; count]);
        let plan = TestObject::new(&plan::PLAN, [(Name::Layers, layers)]);
        let read = AnyrailLayoutImporter.read(&Edition::LAST.file(&plan));
        read.map(|layout| layout.layers.iter().map(|layer| layer.name.len()).collect())
    };
    assert_eq!(read(1_000), Ok(vec![10_001; 1_000]));
    assert_eq!(read(1_001), Err(ImportError::TooLarge));
}

#[test]
fn a_gauge_beyond_every_track_is_not_taken_over() {
    let gauge = |centimetres: f64| {
        let mut track = Track::new();
        track.line = track.line.with(Name::Gauge, centimetres);
        let fields = vec![
            (Name::Straights, vec![track.line].into()),
            (Name::Ends, track.ends.to_vec().into()),
        ];
        let plan = plan_of(vec![part("X-1", fields)], Vec::new());
        let file = Edition::LAST.file(&plan.object());
        let layout = AnyrailLayoutImporter.read(&file).unwrap();
        let articles = AnyrailImporter.read(&file, "").unwrap();
        let skipped = articles.skipped.first().map(|entry| entry.reason);
        (layout.gauge.map(Length::millimetres), skipped)
    };
    assert_eq!(gauge(200.0), (Some(2_000.0), None));
    for beyond in [200.1, 1e308, 0.0] {
        assert_eq!(gauge(beyond), (None, Some(SkipReason::Scale)), "{beyond}");
    }
}

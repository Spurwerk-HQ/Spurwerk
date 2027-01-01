// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! An invented plan with invented articles. Places are centimetres with y downwards, angles are
//! radians counter-clockwise from upwards.

use std::f64::consts::FRAC_PI_2;
use std::f64::consts::PI;

use crate::schema::ClassLayout;
use crate::schema::Name;
use crate::schema::basics::ELEMENT;
use crate::schema::basics::POINT;
use crate::schema::basics::RGB;
use crate::schema::drawing;
use crate::schema::figure;
use crate::schema::object;
use crate::schema::part::PART;
use crate::schema::plan;
use crate::schema::track;
use crate::test_archive::Put;
use crate::test_archive::TestObject;

/// The library of the invented articles.
pub(crate) const LIBRARY: &str = "TSTA";
/// The direction to the left and to the right.
pub(crate) const LEFT: f64 = FRAC_PI_2;
pub(crate) const RIGHT: f64 = 3.0 * FRAC_PI_2;
/// The branch of the turnout: its radius in centimetres and its angle.
pub(crate) const RADIUS: f64 = 87.0;
pub(crate) const BRANCH: f64 = PI / 12.0;
/// The numbers of the parts of [`station`] on its first layer.
pub(crate) const STRAIGHT: usize = 0;
pub(crate) const TURNOUT: usize = 1;
pub(crate) const HIDDEN: usize = 2;
pub(crate) const FLEX: usize = 3;

fn point_of(class: &'static ClassLayout, x: f64, y: f64) -> TestObject {
    TestObject::new(class, [(Name::X, x.into()), (Name::Y, y.into())])
}

pub(crate) fn point(x: f64, y: f64) -> TestObject {
    point_of(&POINT, x, y)
}

pub(crate) fn end(x: f64, y: f64, height: f64, direction: f64) -> TestObject {
    let fields = [
        (Name::Position, point(x, y).with(Name::Z, height).into()),
        (Name::Direction, direction.into()),
    ];
    TestObject::new(&track::END, fields)
}

fn line(class: &'static ClassLayout, fields: Vec<(Name, Put)>) -> TestObject {
    let usual = [(Name::Gauge, 1.65.into()), (Name::Scale, "H0".into())];
    TestObject::new(class, fields.into_iter().chain(usual))
}

pub(crate) fn straight(from: [f64; 2], to: [f64; 2]) -> TestObject {
    let [from, to] = [from, to].map(|[x, y]| Put::from(point(x, y)));
    line(&track::STRAIGHT, vec![(Name::Start, from), (Name::End, to)])
}

pub(crate) fn curve(from: [f64; 2], direction: f64, radius: f64, sweep: f64) -> TestObject {
    let [x, y] = from;
    let fields = vec![
        (Name::Start, point(x, y).into()),
        (Name::Direction, direction.into()),
        (Name::Radius, radius.into()),
        (Name::Sweep, sweep.into()),
    ];
    line(&track::CURVE, fields)
}

/// A way along the whole of `line`, whose length in the numbers of the file is `length`.
pub(crate) fn step(ends: [&TestObject; 2], line: &TestObject, length: f64) -> TestObject {
    let [from, to] = ends;
    let segment = [
        (Name::Track, line.into()),
        (Name::From, 0.0.into()),
        (Name::To, length.into()),
    ];
    let segments = Put::from(vec![TestObject::new(&track::TRACK_SEGMENT, segment)]);
    // Later versions keep the segments in a route.
    let route = TestObject::new(&plan::PLAN, [(Name::Segments, segments.clone())]);
    let fields = [
        (Name::From, from.into()),
        (Name::To, to.into()),
        (Name::Segments, segments),
        (Name::Route, route.into()),
    ];
    TestObject::new(&track::STEP, fields)
}

pub(crate) fn part(article: &str, fields: Vec<(Name, Put)>) -> TestObject {
    let usual = [
        (Name::Library, LIBRARY.into()),
        (Name::Article, article.into()),
        (Name::IsVisible, 1.into()),
    ];
    TestObject::new(&PART, usual.into_iter().chain(fields))
}

/// A straight piece of 23 cm to the right.
pub(crate) fn straight_piece(x: f64, y: f64, heights: [f64; 2]) -> (TestObject, [TestObject; 2]) {
    const LENGTH: f64 = 23.0;
    let [start, finish] = heights;
    let line = straight([x, y], [x + LENGTH, y]);
    let ends = [end(x, y, start, LEFT), end(x + LENGTH, y, finish, RIGHT)];
    let [from, to] = &ends;
    let step = step([from, to], &line, LENGTH);
    let fields = vec![
        (Name::Straights, vec![line].into()),
        (Name::Ends, vec![from, to].into()),
        (Name::Steps, vec![step].into()),
    ];
    (part("S-23", fields), ends)
}

/// A turnout to the left from its tip on: the ends are the tip, the straight one and the branch.
pub(crate) fn turnout(x: f64, y: f64) -> (TestObject, [TestObject; 3]) {
    let through = straight([x, y], [x + 23.0, y]);
    let branch = curve([x, y], RIGHT, RADIUS, BRANCH);
    let [far_x, far_y] = [x + RADIUS * BRANCH.sin(), y - RADIUS * (1.0 - BRANCH.cos())];
    let ends = [
        end(x, y, 0.0, LEFT),
        end(x + 23.0, y, 0.0, RIGHT),
        end(far_x, far_y, 0.0, RIGHT + BRANCH),
    ];
    let [tip, straight, side] = &ends;
    let steps = vec![
        step([tip, straight], &through, 23.0),
        step([tip, side], &branch, BRANCH),
    ];
    let fields = vec![
        (Name::Straights, vec![through].into()),
        (Name::Curves, vec![branch].into()),
        (Name::Ends, vec![tip, straight, side].into()),
        (Name::Steps, steps.into()),
    ];
    (part("W-15", fields), ends)
}

/// Flexible track between two points, bent by the two control points between them.
pub(crate) fn flexible(ends: [&TestObject; 2], controls: [[f64; 2]; 4]) -> TestObject {
    let [start, finish] = ends;
    let points = controls.map(|[x, y]| point(x, y));
    let [_, first, second, _] = &points;
    let flex = vec![
        (Name::Start, start.into()),
        (Name::End, finish.into()),
        (
            Name::ControlPoints,
            points.iter().collect::<Vec<_>>().into(),
        ),
        (Name::FirstControl, first.into()),
        (Name::SecondControl, second.into()),
    ];
    let ends = Put::from(vec![start, finish]);
    let fields = vec![
        (Name::Flex, line(&track::FLEX, flex).into()),
        (Name::Ends, ends),
    ];
    part("F-90", fields)
}

pub(crate) fn joint(
    parts: [&TestObject; 2],
    ends: [&TestObject; 2],
    is_insulated: bool,
) -> TestObject {
    let [start_part, end_part] = parts;
    let [start, end] = ends;
    let fields = [
        (Name::StartPart, start_part.into()),
        (Name::EndPart, end_part.into()),
        (Name::Start, start.into()),
        (Name::End, end.into()),
        (Name::Insulated, i32::from(is_insulated).into()),
    ];
    TestObject::new(&track::CONNECTION, fields)
}

pub(crate) fn colour(name: [Name; 4], [red, green, blue]: [i32; 3]) -> Vec<(Name, Put)> {
    let parts = [
        (Name::Red, red.into()),
        (Name::Green, green.into()),
        (Name::Blue, blue.into()),
        (Name::Alpha, 255.into()),
    ];
    let [whole, own_red, own_green, own_blue] = name;
    vec![
        (whole, TestObject::new(&RGB, parts).into()),
        (own_red, red.into()),
        (own_green, green.into()),
        (own_blue, blue.into()),
    ]
}

pub(crate) const LINE: [Name; 4] = [Name::LineColour, Name::Red, Name::Green, Name::Blue];
pub(crate) const AREA: [Name; 4] = [Name::Fill, Name::FillRed, Name::FillGreen, Name::FillBlue];

/// The red area of a shed with its thin blue outline.
pub(crate) fn shed_walls() -> TestObject {
    let mut fields = vec![
        (Name::Start, point(100.0, 20.0).into()),
        (Name::End, point(120.0, 30.0).into()),
        (Name::IsFilled, 1.into()),
        (Name::LineWidth, 0.1.into()),
        (Name::Alpha, 255.into()),
        (Name::FillAlpha, 255.into()),
    ];
    fields.extend(colour(LINE, [0, 0, 200]));
    fields.extend(colour(AREA, [200, 0, 0]));
    TestObject::new(&figure::RECTANGLE, fields)
}

/// A shed of a red area with a thin blue outline.
pub(crate) fn shed() -> TestObject {
    // The first versions of parts draw with lines alone.
    let ridge = straight([100.0, 25.0], [120.0, 25.0]);
    let fields = vec![
        (Name::Rectangles, vec![shed_walls()].into()),
        (Name::DrawnStraights, vec![ridge].into()),
    ];
    part("B-7", fields)
}

/// A line on a layer, as `class` stores it.
pub(crate) fn free_line(class: &'static ClassLayout, corners: &[[f64; 2]]) -> TestObject {
    let points: Vec<_> = corners.iter().map(|[x, y]| point(*x, *y)).collect();
    let mut fields = vec![
        (Name::Points, points.into()),
        (Name::LineWidth, 0.5.into()),
        (Name::Alpha, 255.into()),
        (Name::Order, 2.0.into()),
    ];
    fields.extend(colour(LINE, [0, 120, 0]));
    TestObject::new(class, fields)
}

pub(crate) fn text(words: &str) -> TestObject {
    let mut fields = vec![
        (Name::X, 40.0.into()),
        (Name::Y, 80.0.into()),
        (Name::TextSize, 24.into()),
        (Name::Texts, vec![words].into()),
        (Name::Text, words.into()),
        (Name::Direction, RIGHT.into()),
        (Name::Order, 3.0.into()),
    ];
    fields.extend(colour(LINE, [10, 20, 30]));
    TestObject::new(&object::TEXT, fields)
}

pub(crate) fn ruler() -> TestObject {
    let mut fields = vec![
        (Name::Start, point(10.0, 90.0).into()),
        (Name::End, point(110.0, 90.0).into()),
        (Name::Order, 4.0.into()),
    ];
    fields.extend(colour(LINE, [0, 0, 0]));
    TestObject::new(&object::RULER, fields)
}

/// What an invented plan is made of.
#[derive(Clone, Debug, Default)]
pub(crate) struct TestPlan {
    pub(crate) parts: Vec<TestObject>,
    pub(crate) joints: Vec<TestObject>,
    pub(crate) lines: Vec<TestObject>,
    pub(crate) old_lines: Vec<TestObject>,
    pub(crate) texts: Vec<TestObject>,
    pub(crate) rulers: Vec<TestObject>,
}

impl TestPlan {
    /// The plan as an object of the file, with everything on one layer named "Track" and an empty
    /// one that is locked and not shown.
    pub(crate) fn object(&self) -> TestObject {
        let held = [&self.parts, &self.lines, &self.texts, &self.rulers];
        let elements: Vec<_> = held.into_iter().flatten().collect();
        let held = [
            (Name::Elements, elements.into()),
            (Name::Parts, self.parts.clone().into()),
            (Name::FreeLines, self.old_lines.clone().into()),
            (Name::Texts, self.texts.clone().into()),
            (Name::Rulers, self.rulers.clone().into()),
        ];
        let elements = TestObject::new(&ELEMENT, held);
        let layer = |name: &str, is_visible: i32, is_locked: i32| {
            let fields = [
                (Name::Text, name.into()),
                (Name::IsVisible, is_visible.into()),
                (Name::Locked, is_locked.into()),
            ];
            Put::from(TestObject::new(&ELEMENT, fields))
        };
        let empty = Put::from(TestObject::new(&ELEMENT, []));
        let layers = vec![
            Put::List(vec![layer("Track", 1, 0), elements.into()]),
            Put::List(vec![layer("Tunnel", 0, 1), empty]),
        ];
        // Without layers, lines and rulers stand behind their order.
        let lines = self.old_lines.iter().map(|line| {
            let order = Put::List(vec![2.0.into(), 1.into()]);
            Put::List(vec![order, line.into()])
        });
        let rulers = self.rulers.iter();
        let rulers = rulers.map(|ruler| Put::List(vec![4.0.into(), ruler.into()]));
        let fields = [
            (Name::Layers, Put::List(layers)),
            (Name::Connections, self.joints.clone().into()),
            (Name::Parts, self.parts.clone().into()),
            (Name::Texts, self.texts.clone().into()),
            (Name::FreeLines, Put::List(lines.collect())),
            (Name::Rulers, Put::List(rulers.collect())),
        ];
        TestObject::new(&plan::PLAN, fields)
    }
}

/// A straight piece, a turnout behind it, a hidden straight piece behind an insulated joint and
/// flexible track at the branch; a shed, a line, a text and a ruler beside them.
pub(crate) fn station() -> TestPlan {
    let (straight, [_, straight_end]) = straight_piece(10.0, 50.0, [1.0, 0.0]);
    let (turnout, [tip, through, branch]) = turnout(33.0, 50.0);
    let (hidden, [hidden_start, _]) = straight_piece(56.0, 50.0, [0.0, 0.0]);
    let hidden = hidden.with(Name::BuildStyle, 1).with(Name::IsVisible, 0);
    let [x, y] = [
        33.0 + RADIUS * BRANCH.sin(),
        50.0 - RADIUS * (1.0 - BRANCH.cos()),
    ];
    let slope = BRANCH.tan();
    let bend = [
        [x, y],
        [x + 10.0, y - 10.0 * slope],
        [x + 20.0, y - 12.0],
        [x + 30.0, y - 12.0],
    ];
    let flex_start = end(x, y, 0.0, LEFT + BRANCH);
    let flex_end = end(x + 30.0, y - 12.0, 0.0, RIGHT);
    let flex = flexible([&flex_start, &flex_end], bend);
    let joints = vec![
        joint([&straight, &turnout], [&straight_end, &tip], false),
        joint([&turnout, &hidden], [&through, &hidden_start], true),
        joint([&turnout, &flex], [&branch, &flex_start], false),
    ];
    let corners = [[10.0, 10.0], [60.0, 10.0], [60.0, 40.0]];
    TestPlan {
        parts: vec![straight, turnout, hidden, flex, shed()],
        joints,
        lines: vec![free_line(&drawing::MULTI_LINE, &corners)],
        old_lines: vec![free_line(&drawing::FREE_LINE, &corners)],
        texts: vec![text("Depot")],
        rulers: vec![ruler()],
    }
}

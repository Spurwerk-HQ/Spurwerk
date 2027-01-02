// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use glam::DVec2;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::NominalSize;
use spwk_geometry::api::Pose;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_shared_kernel::api::Length;
use spwk_testkit::api::LayoutSample;
use spwk_testkit::api::check_layout_importer;
use spwk_track::api::Colour;
use spwk_track::api::Cover;
use spwk_track::api::DrawingShape;
use spwk_track::api::Insulation;

use crate::api::AnyrailLayoutImporter;
use crate::schema::Name;
use crate::schema::drawing;
use crate::schema::object;
use crate::test_archive::Edition;
use crate::test_archive::Put;
use crate::test_archive::TestObject;
use crate::test_plan::BRANCH;
use crate::test_plan::FLEX;
use crate::test_plan::HIDDEN;
use crate::test_plan::LEFT;
use crate::test_plan::RADIUS;
use crate::test_plan::RIGHT;
use crate::test_plan::STRAIGHT;
use crate::test_plan::TURNOUT;
use crate::test_plan::TestPlan;
use crate::test_plan::end;
use crate::test_plan::free_line;
use crate::test_plan::joint;
use crate::test_plan::part;
use crate::test_plan::station;
use crate::test_plan::straight;
use crate::test_plan::straight_piece;
use crate::test_plan::text;

fn read(plan: &TestPlan) -> ImportedLayout {
    let file = Edition::LAST.file(&plan.object());
    AnyrailLayoutImporter.read(&file).unwrap()
}

#[track_caller]
fn assert_at(end: Pose, x: f64, y: f64, degrees: f64) {
    let gap = end.position.distance(DVec2::new(x, y));
    let kink = (end.direction.degrees() - degrees).rem_euclid(360.0);
    assert!(gap < 0.01 && kink.min(360.0 - kink) < 0.01, "{end:?}");
}

fn problems(layout: &ImportedLayout) -> Vec<LayoutProblemKind> {
    let problems = layout.problems.iter();
    problems.map(|problem| problem.kind.clone()).collect()
}

#[test]
fn the_importer_keeps_the_rules_of_its_port() {
    let mut torn = station();
    torn.joints[0] = torn.joints[0].with(Name::Start, end(0.0, 0.0, 0.0, LEFT));
    let [whole, torn] = [station(), torn].map(|plan| Edition::LAST.file(&plan.object()));
    let sample = |file, joints, problems| LayoutSample {
        file,
        pieces: 4,
        joints,
        drawings: 4,
        problems,
    };
    let samples = [sample(&whole, 3, &[]), sample(&torn, 2, &[2])];
    check_layout_importer(&AnyrailLayoutImporter, &samples).unwrap();
}

#[test]
fn pieces_lie_where_the_plan_has_them() {
    let layout = read(&station());
    assert_eq!(layout.places, Places::Objects);
    assert_eq!(problems(&layout), []);
    let ends: Vec<_> = layout.pieces.iter().map(|one| one.shape.ends()).collect();
    assert_at(ends[STRAIGHT][0], 100.0, -500.0, 180.0);
    assert_at(ends[STRAIGHT][1], 330.0, -500.0, 0.0);
    assert_at(ends[TURNOUT][1], 560.0, -500.0, 0.0);
    let [x, y] = [
        330.0 + 10.0 * RADIUS * BRANCH.sin(),
        -500.0 + 10.0 * RADIUS * (1.0 - BRANCH.cos()),
    ];
    assert_at(ends[TURNOUT][2], x, y, 15.0);
    assert_at(ends[FLEX][0], x, y, 195.0);
    assert_at(ends[FLEX][1], x + 300.0, y + 120.0, 0.0);
}

#[test]
fn pieces_keep_their_ways() {
    let layout = read(&station());
    let ways = |piece: usize| {
        let ImportedShape::Ways(geometry) = &layout.pieces[piece].shape else {
            panic!("{:?}", layout.pieces[piece]);
        };
        let positions = geometry.positions().iter();
        let positions = positions.map(|position| {
            let routes = position.routes.iter();
            let lengths = routes.map(|route| route.length().millimetres().round());
            (position.name.clone(), lengths.collect::<Vec<_>>())
        });
        positions.collect::<Vec<_>>()
    };
    assert_eq!(ways(STRAIGHT), [(String::new(), vec![230.0])]);
    let branch = (10.0 * RADIUS * BRANCH).round();
    let turnout = [
        ("1".to_owned(), vec![230.0]),
        ("2".to_owned(), vec![branch]),
    ];
    assert_eq!(ways(TURNOUT), turnout);
}

#[test]
fn a_piece_keeps_its_article_height_and_cover() {
    let layout = read(&station());
    let labels = layout.pieces.iter().map(|piece| {
        let label = piece.label.as_ref().unwrap();
        (&*label.tool, &*label.brand, &*label.number)
    });
    let labels: Vec<_> = labels.collect();
    let expected = ["S-23", "W-15", "S-23", "F-90"].map(|number| ("AnyRail", "TSTA", number));
    assert_eq!(labels, expected);
    let height = layout.pieces[STRAIGHT].heights.get(&0);
    assert_eq!(height, Some(&Length::from_millimetres(10.0)));
    let covers: Vec<_> = layout.pieces.iter().map(|piece| piece.bed.cover).collect();
    let hidden = covers.iter().map(|cover| *cover == Cover::Hidden);
    assert_eq!(hidden.collect::<Vec<_>>(), [false, false, true, false]);
    assert_eq!(HIDDEN, 2);
    assert_eq!(layout.gauge, Some(Length::from_millimetres(16.5)));
    let scale = NominalSize::all().find(|size| size.name() == "H0");
    assert_eq!(layout.scale, scale.and_then(NominalSize::scale));
}

#[test]
fn a_level_plan_has_no_heights() {
    let mut plan = station();
    plan.parts.truncate(1);
    plan.joints.clear();
    plan.parts[0] = straight_piece(10.0, 50.0, [0.0, 0.0]).0;
    assert!(read(&plan).pieces[0].heights.is_empty());
}

#[test]
fn every_joint_is_kept_in_the_project() {
    let layout = read(&station());
    let insulated = layout.joints.iter();
    let insulated = insulated.map(|joint| joint.insulation == Insulation::Both);
    assert_eq!(insulated.collect::<Vec<_>>(), [false, true, false]);
    let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
    let import = import.unwrap();
    assert_eq!(import.project().track().connections().count(), 3);
}

#[test]
fn a_gap_at_a_joint_is_told_and_the_joint_kept() {
    let mut plan = station();
    let (away, [start, _]) = straight_piece(56.5, 50.0, [0.0, 0.0]);
    plan.joints[1] = plan.joints[1]
        .with(Name::End, start)
        .with(Name::EndPart, &away);
    plan.parts[HIDDEN] = away;
    let layout = read(&plan);
    assert_eq!(layout.joints.len(), 3);
    let told = problems(&layout);
    let [LayoutProblemKind::Gap(gap)] = told.as_slice() else {
        panic!("{told:?}");
    };
    assert!((gap.millimetres() - 5.0).abs() < 0.01, "{gap:?}");
}

#[test]
fn a_joint_with_a_building_is_none() {
    let mut plan = station();
    let [track, building] = [&plan.parts[HIDDEN], &plan.parts[4]];
    let [here, there] = [end(79.0, 50.0, 0.0, RIGHT), end(79.0, 50.0, 0.0, LEFT)];
    let joint = joint([track, building], [&here, &there], false);
    plan.joints.push(joint);
    let layout = read(&plan);
    assert_eq!((layout.joints.len(), problems(&layout)), (3, vec![]));
}

#[test]
fn a_buffer_stop_on_the_end_of_another_piece_is_a_drawing() {
    let mut plan = station();
    let ends = [end(10.0, 50.0, 0.0, LEFT), end(10.0, 50.0, 0.0, RIGHT)];
    let fields = vec![
        (
            Name::Straights,
            vec![straight([10.0, 50.0], [10.0, 50.0])].into(),
        ),
        (Name::Ends, ends.to_vec().into()),
        (
            Name::Rectangles,
            plan.parts[4].field(Name::Rectangles).unwrap().clone(),
        ),
    ];
    plan.parts.push(part("P-1", fields));
    let layout = read(&plan);
    assert_eq!((layout.pieces.len(), layout.drawings.len()), (4, 5));
    assert_eq!(problems(&layout), []);
}

#[test]
fn layers_keep_their_names_and_states() {
    let layout = read(&station());
    let layers = layout.layers.iter();
    let layers = layers.map(|layer| (&*layer.name, layer.is_visible, layer.is_locked));
    let expected = [("Track", true, false), ("Tunnel", false, true)];
    assert_eq!(layers.collect::<Vec<_>>(), expected);
}

#[test]
fn drawings_keep_their_place_and_colour() {
    let layout = read(&station());
    let shapes: Vec<_> = layout.drawings.iter().map(|one| &one.drawing).collect();
    let [shed, line, depot, ruler] = shapes.as_slice() else {
        panic!("{shapes:?}");
    };
    let DrawingShape::Group(shed) = &shed.shape else {
        panic!("{shed:?}");
    };
    assert_eq!(shed.imported_as.as_ref().unwrap().number, "B-7");
    let colours: Vec<_> = shed.figures.iter().map(|one| one.look.colour).collect();
    let [red, blue] = [[200, 0, 0], [0, 0, 200]].map(|parts| Some(Colour(parts)));
    assert_eq!(colours, [red, blue]);
    let DrawingShape::Rectangle(walls) = &shed.figures[0].shape else {
        panic!("{shed:?}");
    };
    assert_at(walls.centre, 1100.0, -250.0, 0.0);
    let DrawingShape::Path(path) = &line.shape else {
        panic!("{line:?}");
    };
    assert_at(path.curves().last().unwrap().end(), 600.0, -400.0, 270.0);
    let DrawingShape::Text(label) = &depot.shape else {
        panic!("{depot:?}");
    };
    assert_eq!(label.text, "Depot");
    assert!((label.start.direction.degrees().rem_euclid(360.0)).abs() < 0.01);
    let DrawingShape::Dimension(ruler) = &ruler.shape else {
        panic!("{ruler:?}");
    };
    let ends = [DVec2::new(100.0, -900.0), DVec2::new(1100.0, -900.0)];
    assert_eq!(ruler.ends, ends);
}

#[test]
fn a_group_is_one_drawing_and_leaves_its_track_free() {
    let mut plan = station();
    let track = straight_piece(10.0, 70.0, [0.0, 0.0]).0;
    let line = free_line(&drawing::MULTI_LINE, &[[0.0, 0.0], [5.0, 5.0]]);
    let inner = TestObject::new(&object::GROUP, [(Name::Elements, vec![line].into())]);
    let members = vec![track, inner, text("Goods")];
    let fields = [
        (Name::Text, Put::from("Yard")),
        (Name::Elements, members.into()),
    ];
    plan.lines.push(TestObject::new(&object::GROUP, fields));
    let layout = read(&plan);
    assert_eq!((layout.pieces.len(), layout.drawings.len()), (5, 5));
    let groups = layout.drawings.iter().filter_map(|one| {
        let DrawingShape::Group(group) = &one.drawing.shape else {
            return None;
        };
        let title = group.imported_as.as_ref()?;
        Some((&*title.name, group.figures.len()))
    });
    assert_eq!(groups.collect::<Vec<_>>(), [("", 2), ("Yard", 2)]);
}

#[test]
fn what_has_no_place_is_counted() {
    let layout = read(&station());
    assert_eq!(layout.left_out.get(&LeftOut::TextLook), Some(&1));
    assert_eq!(layout.left_out.get(&LeftOut::Room), Some(&1));
    let mut plan = station();
    let glass = plan.lines[0].with(Name::Alpha, 100);
    plan.lines.push(glass);
    plan.lines.push(TestObject::new(&object::WORK_AREA, []));
    let layout = read(&plan);
    assert_eq!(layout.left_out.get(&LeftOut::Transparency), Some(&1));
    assert_eq!(layout.left_out.get(&LeftOut::View), Some(&1));
}

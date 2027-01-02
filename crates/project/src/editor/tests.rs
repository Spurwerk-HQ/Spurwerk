// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use proptest::prelude::*;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::FARTHEST;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::Piece;
use spwk_track::api::TrackPlan;

use super::*;
use crate::edit_summary::EditKind;

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

fn article(origin: Origin) -> Arc<spwk_catalogue::api::Article> {
    let measures = Measures::Straight {
        length: Value::plain(mm(100.0)),
    };
    Arc::new(spwk_catalogue::api::Article {
        id: ArticleId::from_random([3; 16]),
        numbers: vec![ArticleNumber {
            brand: "Example".to_owned(),
            number: "G100".to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::new(),
        origin,
        track: TrackArticle {
            scale: Scale::new(87.0).unwrap(),
            gauge: mm(16.5),
            geometry: measures.geometry().unwrap(),
            measures,
        },
    })
}

fn place(x: f64) -> Command {
    Command::PlaceArticle {
        article: article(Origin::Own),
        placement: Placement::new(DVec2::new(x, 0.0), Angle::ZERO),
        layer: ObjectId::FIRST,
    }
}

fn third_party(version: &str) -> Origin {
    Origin::ThirdParty(ThirdPartySource {
        tool: "XTrackCAD".to_owned(),
        collection: "Example H0".to_owned(),
        licence: None,
        version: version.to_owned(),
    })
}

#[test]
fn the_history_names_its_next_steps() {
    let mut editor = Editor::unsaved(Project::default());
    editor.execute(place(0.0)).unwrap();
    editor.execute(place(500.0)).unwrap();
    let pieces: BTreeSet<_> = editor
        .project()
        .track()
        .pieces()
        .map(|one| one.id)
        .collect();
    let remove = Command::Remove(pieces);
    editor.execute(remove).unwrap();
    let summary = |kind, pieces| Some(EditSummary { kind, pieces });
    assert_eq!(editor.next_undo(), summary(EditKind::Remove, 2));
    editor.undo().unwrap();
    assert_eq!(editor.next_undo(), summary(EditKind::Place, 1));
    assert_eq!(editor.next_redo(), summary(EditKind::Remove, 2));
}

#[test]
fn a_change_undone_is_no_change() {
    let mut editor = Editor::opened(Project::default());
    editor.execute(place(0.0)).unwrap();
    assert!(editor.is_changed());
    editor.undo().unwrap();
    assert!(!editor.is_changed());
    editor.redo().unwrap();
    editor.mark_saved(editor.state());
    editor.undo().unwrap();
    assert!(editor.is_changed());
    editor.execute(place(500.0)).unwrap();
    assert!(editor.is_changed());
    assert_eq!(editor.next_redo(), None);
}

#[test]
fn a_command_without_an_effect_is_no_step() {
    let mut editor = Editor::unsaved(Project::default());
    let same = Command::ChangeSettings(ProjectSettings::default());
    editor.execute(same).unwrap();
    assert!(!editor.is_changed());
    assert_eq!(editor.next_undo(), None);
}

#[test]
fn an_id_is_never_given_again() {
    let mut editor = Editor::unsaved(Project::default());
    let first: Vec<_> = editor.execute(place(0.0)).unwrap().new_pieces().collect();
    editor.undo().unwrap();
    let second: Vec<_> = editor.execute(place(0.0)).unwrap().new_pieces().collect();
    assert!(first < second);
}

#[test]
fn third_party_data_is_only_referred_to_and_resolved_in_its_version() {
    let mut editor = Editor::unsaved(Project::default());
    let known = article(third_party("one"));
    let command = Command::PlaceArticle {
        article: Arc::clone(&known),
        placement: Placement::IDENTITY,
        layer: ObjectId::FIRST,
    };
    editor.execute(command).unwrap();
    let project = editor.project();
    let uses: Vec<_> = project.used_articles().cloned().collect();
    assert!(matches!(&uses[..], [ArticleUse::Referenced(_)]));

    let bare = Piece {
        geometry: None,
        ..Piece::clone(project.track().pieces().next().unwrap())
    };
    let layers = project.track().layers().to_vec();
    let track = TrackPlan::from_parts(layers, [bare], []).unwrap();
    let read = Project::from_parts(ProjectSettings::default(), uses, track).unwrap();
    let mut catalogue = Catalogue::default();
    catalogue.insert(spwk_catalogue::api::Article::clone(&article(third_party(
        "two",
    ))));
    assert_eq!(read.resolved(&catalogue), read);
    catalogue.insert(spwk_catalogue::api::Article::clone(&known));
    assert_eq!(&read.resolved(&catalogue), project);
}

fn any_command() -> impl Strategy<Value = Command> {
    let id = || (1_u64..8).prop_map(|number| ObjectId::new(number).unwrap());
    let ids = || prop::collection::btree_set(id(), 1..3);
    let end = || {
        (id(), 0_usize..2).prop_map(|(piece, index)| spwk_track::api::EndpointRef {
            piece,
            index: spwk_catalogue::api::EndpointIndex(index),
        })
    };
    prop_oneof![
        4 => (0..5).prop_map(|index| place(f64::from(index) * 100.0)),
        1 => ids().prop_map(Command::Remove),
        2 => (ids(), -2..3).prop_map(|(pieces, step)| Command::Move {
            pieces,
            movement: Placement::new(DVec2::new(f64::from(step) * 100.0, 0.0), Angle::ZERO),
        }),
        1 => end().prop_map(Command::Disconnect),
        1 => (ids(), any::<bool>()).prop_map(|(pieces, is_locked)| Command::SetLocked {
            pieces,
            is_locked,
        }),
        1 => Just(Command::AddLayer("Upper level".to_owned())),
        1 => id().prop_map(Command::RemoveLayer),
        1 => (ids(), id()).prop_map(|(pieces, layer)| Command::MoveToLayer { pieces, layer }),
    ]
}

/// Every connection leads from an endpoint that exists to another one and back.
fn is_sound(project: &Project) -> bool {
    let track = project.track();
    track.connections().all(|connection| {
        let [first, second] = connection.ends();
        track.connected(first) == Some(second)
            && track.connected(second) == Some(first)
            && track.endpoint(first).is_some()
            && track.endpoint(second).is_some()
    })
}

proptest! {
    #[test]
    fn undoing_everything_and_doing_it_again_returns_to_the_same_state(
        commands in prop::collection::vec(any_command(), 1..30),
    ) {
        let mut editor = Editor::unsaved(Project::default());
        let mut states = vec![editor.project().track().clone()];
        for command in commands {
            let before = editor.state();
            if editor.execute(command).is_ok() && editor.state() != before {
                states.push(editor.project().track().clone());
            }
            prop_assert!(is_sound(editor.project()));
        }
        for state in states.iter().rev().skip(1) {
            editor.undo().unwrap();
            prop_assert_eq!(editor.project().track(), state);
        }
        prop_assert!(editor.undo().is_none());
        for state in states.iter().skip(1) {
            editor.redo().unwrap();
            prop_assert_eq!(editor.project().track(), state);
        }
        prop_assert!(editor.redo().is_none());
    }
}

#[test]
fn a_locked_piece_is_not_removed() {
    let mut editor = Editor::unsaved(Project::default());
    let pieces: BTreeSet<_> = editor.execute(place(0.0)).unwrap().new_pieces().collect();
    let lock = Command::SetLocked {
        pieces: pieces.clone(),
        is_locked: true,
    };
    editor.execute(lock).unwrap();
    let refused = editor.execute(Command::Remove(pieces));
    assert_eq!(refused, Err(CommandError::Track(Refusal::Locked)));
}

/// What a file can hold: parts that a plan takes again.
fn can_be_read_again(project: &Project) -> bool {
    let track = project.track();
    let pieces = track.pieces().map(|piece| Piece::clone(piece));
    let layers = track.layers().to_vec();
    TrackPlan::from_parts(layers, pieces, track.connections()).as_ref() == Ok(track)
}

#[test]
fn nothing_leaves_the_reach_of_a_plan() {
    let far = FARTHEST.millimetres();
    let curve = |from, to| Curve::between(DVec2::new(from, 0.0), DVec2::new(to, 0.0)).unwrap();
    let free = |curve| Command::PlaceFree {
        curves: vec![curve],
        layer: ObjectId::FIRST,
    };
    let mut editor = Editor::unsaved(Project::default());
    editor.execute(place(far - 200.0)).unwrap();
    editor.execute(free(curve(far - 100.0, far))).unwrap();
    let before = editor.project().clone();
    let ids: BTreeSet<_> = before.track().pieces().map(|piece| piece.id).collect();
    let out = |pieces| Command::Move {
        pieces,
        movement: Placement::new(DVec2::new(far, 0.0), Angle::ZERO),
    };
    let moved = Placement::new(DVec2::X, Angle::ZERO);
    let beyond = curve(far - 100.0, far).placed(moved);
    for command in [place(far + 1.0), free(beyond), out(ids)] {
        let name = format!("{command:?}");
        let refusal = editor.execute(command);
        assert_eq!(refusal, Err(Refusal::OutOfRange.into()), "{name}");
        assert_eq!(*editor.project(), before, "{name}");
    }
    assert!(can_be_read_again(editor.project()));
}

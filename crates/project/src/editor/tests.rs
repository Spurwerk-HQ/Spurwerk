// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use proptest::prelude::*;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::EndpointIndex;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::TrackGeometry;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Curve;
use spwk_geometry::api::FARTHEST;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Pose;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::LONGEST_TEXT;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;
use spwk_track::api::BedChange;
use spwk_track::api::Cover;
use spwk_track::api::DrawingObject;
use spwk_track::api::EndpointRef;
use spwk_track::api::Group;
use spwk_track::api::Note;
use spwk_track::api::Object;
use spwk_track::api::Piece;
use spwk_track::api::Purpose;
use spwk_track::api::Source;
use spwk_track::api::Stock;
use spwk_track::api::Tolerance;
use spwk_track::api::TrackPlan;

use super::*;
use crate::article_update::ArticleUpdate;
use crate::copied::Copied;
use crate::copied::CopyError;
use crate::edit_summary::EditKind;

fn mm(value: f64) -> Length {
    Length::from_millimetres(value)
}

fn article(origin: Origin) -> Arc<Article> {
    article_of(100.0, origin)
}

/// A straight of this length in millimetres.
fn article_of(length: f64, origin: Origin) -> Arc<Article> {
    let measures = Measures::Straight {
        length: Value::plain(mm(length)),
    };
    Arc::new(Article {
        id: ArticleId::from_random([3; 16]),
        numbers: vec![ArticleNumber {
            brand: "Example".to_owned(),
            number: "G100".to_owned(),
            status: NumberStatus::Current,
        }],
        names: BTreeMap::new(),
        origin,
        replaced_by: None,
        sources: Vec::new(),
        track: TrackArticle::derived(Scale::new(87.0).unwrap(), mm(16.5), measures).unwrap(),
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
    let mut editor = Editor::new(Project::default());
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
fn track_is_copied_into_another_project_with_its_articles() {
    let source = |version| {
        let mut editor = Editor::new(Project::default());
        let place = Command::PlaceArticle {
            article: article(third_party(version)),
            placement: Placement::IDENTITY,
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
        editor
    };
    let first = source("a");
    let origin = third_party("a");
    let Origin::ThirdParty(data) = origin.clone() else {
        panic!("the article is third-party data");
    };
    let set = ImportedSet::new(data, [Article::clone(&article(origin))]);
    let catalogue = Catalogue::of(vec![Arc::new(set)]);
    let pieces = [first.project().track().last_id()].into();
    let unknown = first.project().copy(&pieces, &Catalogue::default());
    assert!(matches!(unknown, Err(CopyError::UnknownArticles(ids)) if ids.len() == 1));
    let copied = first.project().copy(&pieces, &catalogue).unwrap();
    let paste = Command::Paste {
        copied,
        movement: Placement::new(DVec2::new(0.0, 50.0), Angle::ZERO),
        layer: ObjectId::FIRST,
    };

    let mut other = Editor::new(Project::default());
    other.execute(paste.clone()).unwrap();
    assert_eq!(other.project().used_articles().count(), 1);
    let refused = source("b").execute(paste);
    assert_eq!(refused, Err(CommandError::OtherVersion));
}

#[test]
fn a_change_undone_is_no_change() {
    let mut editor = Editor::new(Project::default());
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
    let mut editor = Editor::new(Project::default());
    let same = Command::ChangeSettings(ProjectSettings::default());
    editor.execute(same).unwrap();
    assert!(!editor.is_changed());
    assert_eq!(editor.next_undo(), None);
}

#[test]
fn an_id_is_never_given_again() {
    let mut editor = Editor::new(Project::default());
    let first: Vec<_> = editor.execute(place(0.0)).unwrap().new_objects().collect();
    editor.undo().unwrap();
    let second: Vec<_> = editor.execute(place(0.0)).unwrap().new_objects().collect();
    assert!(first < second);
}

#[test]
fn third_party_data_is_only_referred_to_and_resolved_in_its_version() {
    let mut editor = Editor::new(Project::default());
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
    let imported = |article: &Arc<Article>| {
        let Origin::ThirdParty(source) = &article.origin else {
            panic!("{article:?}");
        };
        let article = Article::clone(article);
        Arc::new(ImportedSet::new(source.clone(), [article]))
    };
    let other = imported(&article(third_party("two")));
    let catalogue = Catalogue::of(vec![Arc::clone(&other)]);
    assert_eq!(read.resolved(&catalogue), read);
    assert_eq!(read.missing_sources().len(), 1);
    let catalogue = Catalogue::of(vec![imported(&known), other]);
    assert_eq!(&read.resolved(&catalogue), project);

    // An edit that was made before the import is undone with the shape.
    let mut editor = Editor::new(read);
    let piece = editor.project().track().last_id();
    editor
        .execute(Command::Remove(BTreeSet::from([piece])))
        .unwrap();
    editor.mark_saved(editor.state());
    editor.resolve(&catalogue);
    assert!(!editor.is_changed());
    editor.undo().unwrap();
    assert_eq!(editor.project(), project);
    assert_eq!(editor.project().missing_sources().len(), 0);
}

#[test]
fn an_article_is_placed_only_in_the_version_that_the_project_uses() {
    let [first, second] = ["1", "2"].map(|version| article(third_party(version)));
    let set = |article: &Arc<Article>| {
        let Origin::ThirdParty(source) = &article.origin else {
            panic!("the article is imported")
        };
        let article = Article::clone(article);
        Arc::new(ImportedSet::new(source.clone(), [article]))
    };
    let mut editor = Editor::new(Project::default());
    let both = Catalogue::of(vec![set(&first), set(&second)]);
    let to_place = editor.project().version_to_place(&second, &both);
    assert_eq!(to_place, Some(Arc::clone(&second)));

    let place = |article: &Arc<_>, x| Command::PlaceArticle {
        article: Arc::clone(article),
        placement: Placement::new(DVec2::new(x, 0.0), Angle::ZERO),
        layer: ObjectId::FIRST,
    };
    editor.execute(place(&first, 0.0)).unwrap();
    let refused = editor.execute(place(&second, 500.0));
    assert_eq!(refused, Err(CommandError::OtherVersion));
    assert_eq!(editor.project().track().pieces().count(), 1);

    let to_place = |catalogue| editor.project().version_to_place(&second, catalogue);
    assert_eq!(to_place(&both), Some(Arc::clone(&first)));
    assert_eq!(to_place(&Catalogue::of(vec![set(&second)])), None);
}

fn imported(articles: &[&Arc<Article>]) -> Catalogue {
    let sets = articles.iter().map(|article| {
        let Origin::ThirdParty(source) = &article.origin else {
            panic!("the article is imported")
        };
        Arc::new(ImportedSet::new(source.clone(), [Article::clone(article)]))
    });
    Catalogue::of(sets.collect())
}

/// Two joined pieces of `article`, which is 100 mm long.
fn two_of(article: &Arc<Article>) -> Editor {
    let mut editor = Editor::new(Project::default());
    for x in [0.0, 100.0] {
        let place = Command::PlaceArticle {
            article: Arc::clone(article),
            placement: Placement::new(DVec2::new(x, 0.0), Angle::ZERO),
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
    }
    editor
}

fn lengths(editor: &Editor) -> Vec<Option<f64>> {
    let pieces = editor.project().track().pieces();
    let lengths = pieces.map(|piece| Some(piece.geometry.as_ref()?.length().millimetres()));
    lengths.collect()
}

#[test]
fn placed_articles_take_another_version_only_on_request_and_as_one_step() {
    let old = article(third_party("1"));
    let new = article_of(90.0, third_party("2"));
    let catalogue = imported(&[&old, &new]);
    let mut editor = two_of(&old);
    editor.resolve(&catalogue);
    assert_eq!(lengths(&editor), [Some(100.0); 2]);
    let before = editor.project().clone();
    let updates = before.article_updates(&catalogue);
    let update = ArticleUpdate {
        used: Some(old),
        offered: Arc::clone(&new),
    };
    assert_eq!(updates, [update]);
    assert_eq!(before.joints_lost_to([&new]).len(), 1);

    let command = Command::UpdateArticles(vec![new]);
    editor.execute(command.clone()).unwrap();
    assert_eq!(lengths(&editor), [Some(90.0); 2]);
    assert_eq!(editor.project().track().connections().count(), 0);
    assert_eq!(editor.project().article_updates(&catalogue), []);
    let after = editor.project().clone();
    editor.execute(command).unwrap();
    editor.undo().unwrap();
    assert_eq!(editor.project(), &before);
    editor.redo().unwrap();
    assert_eq!(editor.project(), &after);
}

#[test]
fn a_project_keeps_its_own_copy_until_it_is_updated() {
    let old = article(Origin::Own);
    let mut editor = two_of(&old);
    assert_eq!(editor.project().article_updates(&Catalogue::default()), []);
    let new = article_of(100.0, third_party("1"));
    let catalogue = imported(&[&new]);
    assert_eq!(editor.project().article_updates(&catalogue).len(), 1);
    let state = editor.state();
    editor.execute(Command::UpdateArticles(vec![new])).unwrap();
    assert_ne!(editor.state(), state);
    assert_eq!(editor.project().track().connections().count(), 1);
}

#[test]
fn the_history_gets_the_shapes_of_the_versions_of_its_time() {
    let old = article(third_party("1"));
    let new = article_of(90.0, third_party("2"));
    let saved = two_of(&old).project().clone();
    let pieces = saved.track().pieces();
    let bare = pieces.map(|piece| Piece {
        geometry: None,
        ..Piece::clone(piece)
    });
    let layers = saved.track().layers().to_vec();
    let track = TrackPlan::from_parts(layers, bare, saved.track().connections());
    let uses: Vec<_> = saved.used_articles().cloned().collect();
    let settings = ProjectSettings::default();
    let read = Project::from_parts(settings, uses, track.unwrap()).unwrap();

    let mut editor = Editor::new(read);
    let update = Command::UpdateArticles(vec![Arc::clone(&new)]);
    editor.execute(update).unwrap();
    assert_eq!(lengths(&editor), [Some(90.0); 2]);
    editor.resolve(&imported(&[&old, &new]));
    editor.undo().unwrap();
    assert_eq!(lengths(&editor), [Some(100.0); 2]);
    editor.redo().unwrap();
    assert_eq!(lengths(&editor), [Some(90.0); 2]);
}

fn any_command() -> impl Strategy<Value = Command> {
    let id = || (1_u64..8).prop_map(|number| ObjectId::new(number).unwrap());
    let ids = || prop::collection::btree_set(id(), 1..3);
    let end = || {
        (id(), 0_usize..2).prop_map(|(piece, index)| EndpointRef {
            piece,
            index: EndpointIndex(index),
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
        let mut editor = Editor::new(Project::default());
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
    let mut editor = Editor::new(Project::default());
    let pieces: BTreeSet<_> = editor.execute(place(0.0)).unwrap().new_objects().collect();
    let lock = Command::SetLocked {
        pieces: pieces.clone(),
        is_locked: true,
    };
    editor.execute(lock).unwrap();
    let refused = editor.execute(Command::Remove(pieces));
    assert_eq!(refused, Err(CommandError::Track(Refusal::Locked)));
}

#[test]
fn heights_and_hidden_track_are_set_and_undone() {
    let mut editor = Editor::new(Project::default());
    let pieces: BTreeSet<_> = editor.execute(place(0.0)).unwrap().new_objects().collect();
    let piece = *pieces.first().unwrap();
    let index = EndpointIndex(0);
    let height = Command::SetHeight(EndpointRef { piece, index }, Some(mm(40.0)));
    editor.execute(height).unwrap();
    let hide = Command::ChangeBed {
        pieces,
        change: BedChange::Cover(Cover::Hidden),
    };
    editor.execute(hide).unwrap();
    let laid = editor.project().track().piece(piece).unwrap();
    assert_eq!(laid.heights.get(&index), Some(&mm(40.0)));
    assert_eq!(laid.bed.cover, Cover::Hidden);

    let summary = |kind, pieces| Some(EditSummary { kind, pieces });
    assert_eq!(editor.next_undo(), summary(EditKind::ChangeBed, 1));
    editor.undo().unwrap();
    assert_eq!(editor.next_undo(), summary(EditKind::SetHeight, 0));
    editor.undo().unwrap();
    let laid = editor.project().track().piece(piece).unwrap();
    assert!(laid.heights.is_empty());
    assert_eq!(laid.bed.cover, Cover::Open);
}

#[test]
fn a_recovered_project_is_changed_until_it_is_saved() {
    let mut editor = Editor::recovered(Project::default());
    assert!(editor.is_changed());
    editor.execute(Command::AddLayer("a".to_owned())).unwrap();
    editor.undo();
    assert!(editor.is_changed());
    editor.mark_saved(editor.state());
    assert!(!editor.is_changed());
}

#[test]
fn a_drawing_object_is_added_changed_and_undone() {
    let mut editor = Editor::new(Project::default());
    let line = |length: f64| DrawingShape::Line([DVec2::ZERO, DVec2::new(length, 0.0)]);
    let layer = ObjectId::FIRST;
    let command = Command::Annotate {
        shape: line(100.0),
        layer,
    };
    let object = editor.execute(command).unwrap().new_objects().next();
    let object = object.unwrap();
    let shape = line(200.0);
    editor.execute(Command::Redraw { object, shape }).unwrap();
    let kinds = |editor: &Editor| editor.next_undo().map(|summary| summary.kind);
    let purpose = Purpose::TableEdge;
    let command = Command::SetPurpose { object, purpose };
    editor.execute(command).unwrap();
    assert_eq!(kinds(&editor), Some(EditKind::SetPurpose));
    editor.undo();
    assert_eq!(kinds(&editor), Some(EditKind::Redraw));
    editor.undo();
    assert_eq!(kinds(&editor), Some(EditKind::Annotate));
    let drawing = editor.project().track().drawing(object).unwrap();
    assert_eq!(drawing.shape, line(100.0));
}

#[test]
fn a_group_becomes_its_figures_and_comes_back() {
    let mut editor = Editor::new(Project::default());
    let line = |y: f64| DrawingShape::Line([DVec2::new(0.0, y), DVec2::new(10.0, y)]);
    let shape = DrawingShape::Group(Group {
        figures: vec![line(0.0).into(), line(5.0).into()],
        imported_as: None,
    });
    let layer = ObjectId::FIRST;
    let command = Command::Annotate { shape, layer };
    let group = editor.execute(command).unwrap().new_objects().next();
    let ungroup = Command::Ungroup(group.into_iter().collect());
    let figures = editor.execute(ungroup).unwrap().new_objects().count();
    assert_eq!(figures, 2);
    let undone = editor.next_undo().unwrap().kind;
    assert_eq!(undone, EditKind::Ungroup);
    editor.undo();
    assert_eq!(editor.project().track().drawings().count(), 1);
}

/// A Project with one note, and the ID of that note.
fn with_note() -> (Editor, ObjectId) {
    let mut editor = Editor::new(Project::default());
    let note = Note {
        at: DVec2::ZERO,
        text: "Signal".to_owned(),
        link: None,
        files: Vec::new(),
    };
    let shape = DrawingShape::Note(note);
    let layer = ObjectId::FIRST;
    let outcome = editor.execute(Command::Annotate { shape, layer }).unwrap();
    let note = outcome.new_objects().next().unwrap();
    (editor, note)
}

fn file(content: &[u8]) -> Attachment {
    Attachment::new(content, "").unwrap()
}

#[test]
fn the_same_file_is_held_once_and_returns_with_its_note() {
    let (mut editor, note) = with_note();
    let attach = |content| Command::Attach {
        note,
        attachment: file(content),
    };
    editor.execute(attach(b"plan")).unwrap();
    editor.execute(attach(b"plan")).unwrap();
    editor.execute(attach(b"list")).unwrap();
    let count = |editor: &Editor| editor.project().used_attachments().count();
    assert_eq!(editor.project().track().files().count(), 3);
    assert_eq!(count(&editor), 2);
    assert_eq!(editor.next_undo().unwrap().kind, EditKind::Attach);

    editor.execute(Command::Remove([note].into())).unwrap();
    assert_eq!(count(&editor), 0);
    editor.undo();
    assert_eq!(count(&editor), 2);
    editor.undo();
    assert_eq!(count(&editor), 1);
}

#[test]
fn copies_of_a_note_take_its_files_along() {
    let (mut editor, note) = with_note();
    let attachment = file(b"plan");
    editor
        .execute(Command::Attach { note, attachment })
        .unwrap();
    let copied = editor.project().copy(&[note].into(), &Catalogue::default());
    let mut other = Editor::new(Project::default());
    let paste = Command::Paste {
        copied: copied.unwrap(),
        movement: Placement::default(),
        layer: ObjectId::FIRST,
    };
    other.execute(paste).unwrap();
    let files: Vec<_> = other.project().used_attachments().cloned().collect();
    assert_eq!(files, [file(b"plan")]);
}

#[test]
fn a_project_takes_no_more_files_than_its_own_file_can_hold() {
    let (editor, note) = with_note();
    let copied = editor.project().copy(&[note].into(), &Catalogue::default());
    let paste = |count: usize| Command::Paste {
        copied: Copied {
            attachments: (0..count)
                .map(|number| file(number.to_string().as_bytes()))
                .collect(),
            ..copied.clone().unwrap()
        },
        movement: Placement::default(),
        layer: ObjectId::FIRST,
    };
    let mut other = Editor::new(Project::default());
    let refused = other.execute(paste(Project::MOST_ATTACHMENTS + 1));
    assert_eq!(refused, Err(CommandError::TooManyFiles));
    assert_eq!(other.project(), &Project::default());
    assert!(other.execute(paste(Project::MOST_ATTACHMENTS)).is_ok());
}
#[test]
fn only_a_note_takes_files_and_only_known_ones() {
    let (mut editor, note) = with_note();
    let drawing = editor.project().track().drawing(note).unwrap();
    let DrawingShape::Note(mut changed) = drawing.shape.clone() else {
        panic!("{drawing:?}");
    };
    changed.files.push(NoteFile::new(file(b"plan").hash()));
    let shape = DrawingShape::Note(changed);
    let object = note;
    let refused = editor.execute(Command::Redraw { object, shape });
    assert_eq!(refused, Err(CommandError::UnknownFile));

    editor.execute(place(0.0)).unwrap();
    let attach = Command::Attach {
        note: editor.project().last_id(),
        attachment: file(b"plan"),
    };
    let refused = editor.execute(attach);
    assert_eq!(refused, Err(Refusal::UnknownPiece.into()));
}

#[test]
fn ends_meet_within_the_tolerance_of_the_settings() {
    let mut editor = Editor::new(Project::default());
    let curves = [(0.0, 100.0), (102.0, 200.0)]
        .map(|(from, to)| Curve::between(DVec2::new(from, 0.0), DVec2::new(to, 0.0)).unwrap());
    let place = Command::PlaceFree {
        curves: curves.to_vec(),
        layer: ObjectId::FIRST,
    };
    editor.execute(place).unwrap();
    let ends: Vec<_> = editor.project().track().open_endpoints().collect();
    let end = |x: f64| {
        let at = |(_, pose): &&(_, Pose)| pose.position.distance(DVec2::new(x, 0.0)) < 1e-6;
        ends.iter().find(at).unwrap().0
    };
    let connect = Command::Connect(end(100.0), end(102.0));
    let refused = editor.execute(connect.clone());
    assert_eq!(refused, Err(CommandError::Track(Refusal::Apart)));

    let settings = editor.project().settings().clone();
    let tolerance = Tolerance {
        gap: mm(2.5),
        ..settings.tolerance()
    };
    let settings = settings.with_tolerance(tolerance).unwrap();
    editor.execute(Command::ChangeSettings(settings)).unwrap();
    editor.execute(connect).unwrap();
    assert_eq!(editor.project().track().connections().count(), 1);
}

#[test]
fn a_circle_of_sectional_curves_closes() {
    const PIECES: u8 = 24;
    let measures = Measures::Curve {
        radius: Value::plain(mm(437.5)),
        angle: Value::plain(Angle::from_degrees(360.0 / f64::from(PIECES))),
    };
    let curve = TrackArticle::derived(Scale::new(87.0).unwrap(), mm(16.5), measures);
    let curve = Arc::new(Article {
        track: curve.unwrap(),
        ..Article::clone(&article(Origin::Own))
    });
    let mut editor = Editor::new(Project::default());
    let mut placement = Placement::IDENTITY;
    for _ in 0..PIECES {
        let place = Command::PlaceArticle {
            article: Arc::clone(&curve),
            placement,
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
        let track = editor.project().track();
        let end = EndpointRef {
            piece: track.last_id(),
            index: EndpointIndex(1),
        };
        let end = track.endpoint(end).unwrap();
        placement = Placement::new(end.position, end.direction);
    }
    let track = editor.project().track();
    assert_eq!(track.connections().count(), usize::from(PIECES));
    assert_eq!(track.open_endpoints().count(), 0);
}

#[test]
fn a_refit_is_one_step_that_takes_the_articles_along() {
    let mut editor = Editor::new(Project::default());
    editor.execute(place(0.0)).unwrap();
    let before = editor.project().clone();
    let mut short = Article::clone(&article_of(60.0, Origin::Own));
    short.id = ArticleId::from_random([4; 16]);
    let stock = Stock::new([Arc::new(short)]);
    let pieces: BTreeSet<_> = before.track().pieces().map(|piece| piece.id).collect();
    let offers = before.track().lengthenings(&pieces, &stock, mm(120.0));
    let offer = offers.unwrap().swap_remove(1);
    assert_eq!(offer.length, mm(120.0));
    editor.execute(Command::Refit(offer.refit)).unwrap();
    assert_eq!(editor.project().track().pieces().count(), 2);
    let summary = editor.next_undo().unwrap();
    assert_eq!(summary.kind, EditKind::Refit);
    editor.undo().unwrap();
    assert_eq!(editor.project().track(), before.track());
}

/// What a file can hold: parts that a plan takes again.
fn can_be_read_again(project: &Project) -> bool {
    let track = project.track();
    let pieces = track.pieces().map(|piece| Piece::clone(piece));
    let layers = track.layers().to_vec();
    let read = TrackPlan::from_parts(layers, pieces, track.connections());
    let drawings = track
        .drawings()
        .map(|drawing| DrawingObject::clone(drawing));
    read.and_then(|plan| plan.with_drawings(drawings)).as_ref() == Ok(track)
}

#[test]
fn a_full_plan_only_lets_track_go() {
    let layer = ObjectId::FIRST;
    let line = |index: u32| {
        let [from, to] = [index, index + 1].map(|x| DVec2::new(x.into(), 0.0));
        Curve::between(from, to).unwrap()
    };
    let mut editor = Editor::new(Project::default());
    editor.execute(place(0.0)).unwrap();
    let way = (0..).map(line).take(TrackGeometry::MOST_CURVES).collect();
    let shape = TrackGeometry::new(Vec::new(), [(String::new(), vec![way])]).unwrap();
    let track = editor.project().track();
    let mut piece = Piece::clone(track.pieces().next().unwrap());
    piece.source = Source::Free;
    piece.geometry = Some(Arc::new(shape));
    let count = TrackPlan::MOST_CURVES / TrackGeometry::MOST_CURVES;
    let pieces = (2..).take(count).map(|id| Piece {
        id: ObjectId::new(id).unwrap(),
        ..piece.clone()
    });
    let track = TrackPlan::from_parts(track.layers().to_vec(), pieces, []).unwrap();
    let project = Project::from_parts(ProjectSettings::default(), [], track).unwrap();

    let mut editor = Editor::new(project.clone());
    let more = || Command::PlaceFree {
        curves: vec![line(0)],
        layer,
    };
    assert_eq!(editor.execute(more()), Err(Refusal::Full.into()));
    assert_eq!(*editor.project(), project);
    let first = project.track().pieces().next().unwrap().id;
    editor.execute(Command::Remove([first].into())).unwrap();
    editor.execute(more()).unwrap();
}

#[test]
fn a_layer_has_a_name_that_a_file_can_hold() {
    let mut editor = Editor::new(Project::default());
    let longest = "ä".repeat(LONGEST_TEXT);
    let before = editor.project().clone();
    for name in [format!("{longest}ä"), "a\u{202e}b".to_owned()] {
        let refusal = editor.execute(Command::AddLayer(name));
        assert_eq!(refusal, Err(Refusal::OutOfRange.into()));
        assert_eq!(*editor.project(), before);
    }
    editor.execute(Command::AddLayer(longest)).unwrap();
}

#[test]
fn nothing_leaves_the_reach_of_a_plan() {
    let far = FARTHEST.millimetres();
    let out = Placement::new(DVec2::new(far, 0.0), Angle::ZERO);
    let layer = ObjectId::FIRST;
    let line = |from, to| DrawingShape::Line([DVec2::new(from, 0.0), DVec2::new(to, 0.0)]);
    let mut editor = Editor::new(Project::default());
    editor.execute(place(far - 200.0)).unwrap();
    let shape = line(far - 10.0, far);
    editor.execute(Command::Annotate { shape, layer }).unwrap();
    let before = editor.project().clone();
    let ids: Vec<_> = before.track().objects().map(Object::id).collect();
    let curve = Curve::between(DVec2::new(far - 100.0, 0.0), DVec2::new(far, 0.0)).unwrap();
    let moved = |piece| Command::Move {
        pieces: [piece].into(),
        movement: out,
    };
    let turned = Placement::turning(DVec2::new(-far, 0.0), Angle::HALF_TURN);
    let refused = [
        place(far + 1.0),
        moved(ids[0]),
        moved(ids[1]),
        Command::Arrange(vec![([ids[0]].into(), out)]),
        Command::Mirror {
            pieces: [ids[1]].into(),
            movement: out.mirrored(),
            counterparts: BTreeMap::new(),
        },
        Command::Move {
            pieces: [ids[0], ids[1]].into(),
            movement: turned,
        },
        Command::Annotate {
            shape: line(far - 10.0, far + 1.0),
            layer,
        },
    ];
    for command in refused {
        let name = format!("{command:?}");
        let refusal = editor.execute(command);
        assert_eq!(refusal, Err(Refusal::OutOfRange.into()), "{name}");
        assert_eq!(*editor.project(), before, "{name}");
    }
    let curves = vec![curve];
    editor
        .execute(Command::PlaceFree { curves, layer })
        .unwrap();
    assert!(can_be_read_again(editor.project()));
}

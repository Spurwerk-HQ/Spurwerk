// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Importing articles and Projects that use them.

use glam::DVec2;
use spwk_catalogue::api::CatalogueCommand;
use spwk_catalogue::api::CatalogueEdit;
use spwk_catalogue::api::CatalogueHistory;
use spwk_catalogue::api::PublishedSet;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::Angle;
use spwk_store_catalogue::api::write_published;
use spwk_testkit::api::sample_published_parts;
use spwk_ui::api::ImportFailure;
use spwk_ui::api::ImportPreview;
use spwk_ui::api::KnownImport;
use spwk_ui::api::MissingCollection;
use spwk_ui::api::UnreadSets;

use super::*;

const ANYRAIL_PLAN: &[u8] = include_bytes!("../../../../../fuzz/corpus/anyrail/station.any");

/// An invented parameter file with one straight.
const FILE: &str = "CONTENTS Example track\nTURNOUT N \"Example\tStraight\tS4\"\n\
    \tP \"Normal\" 1\n\tE 0 0 270\n\tE 4 0 90\n\tS 0 0 0 0 4 0\n\tEND\n";

/// A computer with its own Catalogue.
struct Computer {
    catalogue: TestFolder,
    /// The data sets that come with the program.
    shipped: TestFolder,
}

impl Computer {
    fn new() -> Self {
        Self {
            catalogue: TestFolder::new(),
            shipped: TestFolder::new(),
        }
    }

    fn run(&self, test: impl FnOnce(&mut ModelThread)) {
        let folders = Folders {
            catalogue: Some(self.catalogue.location("")),
            shipped: Some(self.shipped.location("")),
            ..Folders::default()
        };
        with_folders(folders, test);
    }
}

fn preview(desk: &mut ModelThread, file: &FileLocation) -> Arc<ImportPreview> {
    ask(desk, ProjectRequest::PreviewImport(file.clone()));
    match desk.take_message() {
        Some(ProjectMessage::Preview(preview)) => preview,
        other => panic!("{other:?}"),
    }
}

fn import(desk: &mut ModelThread, file: &FileLocation) -> ProjectState {
    let set = Arc::clone(&preview(desk, file).set);
    let state = ask(
        desk,
        ProjectRequest::ChangeCatalogue(CatalogueCommand::Import(Arc::clone(&set))),
    );
    assert_eq!(desk.take_message(), Some(ProjectMessage::Imported(set)));
    state
}

fn write(folder: &TestFolder, content: &str) -> FileLocation {
    let file = folder.location("Example.xtp");
    fs::write(file.as_path(), content).unwrap();
    file
}

/// Saves a Project with one piece of the only article of the Catalogue.
pub(super) fn save_with_piece(desk: &mut ModelThread, file: &FileLocation) -> ProjectState {
    let state = settled(desk);
    let place = Command::PlaceArticle {
        article: Arc::clone(state.catalogue.articles().next().unwrap()),
        placement: Placement::new(DVec2::ZERO, Angle::ZERO),
        layer: state.project.track().layers()[0].id,
    };
    ask(desk, ProjectRequest::Edit(place));
    ask(desk, ProjectRequest::SaveAs(file.clone()))
}

fn shapeless(state: &ProjectState) -> usize {
    let pieces = state.project.track().pieces();
    pieces.filter(|piece| piece.geometry.is_none()).count()
}

#[test]
fn an_import_is_shown_before_it_changes_anything() {
    let (folder, computer) = (TestFolder::new(), Computer::new());
    let file = write(&folder, FILE);
    computer.run(|desk| {
        let shown = preview(desk, &file);
        assert_eq!(shown.set.articles().len(), 1);
        assert_eq!(shown.known, KnownImport::None);
        assert_eq!(desk.state().catalogue.articles().count(), 0);
        let state = import(desk, &file);
        assert_eq!(state.catalogue.articles().count(), 1);
        assert_eq!(state.changes, Changes::None);
        assert_eq!(preview(desk, &file).known, KnownImport::SameVersion);
        let other = write(&folder, &FILE.replace("Straight", "Track"));
        assert_eq!(preview(desk, &other).known, KnownImport::OtherVersion);
    });
    computer.run(|desk| {
        let state = settled(desk);
        let id = state.catalogue.imports()[0].id();
        let remove = CatalogueCommand::RemoveImport(id);
        let state = ask(desk, ProjectRequest::ChangeCatalogue(remove));
        assert_eq!(state.catalogue.articles().count(), 0);
        assert_eq!(desk.take_message(), None);
    });
}

#[test]
fn a_removed_data_set_comes_back_with_its_track() {
    let (folder, computer) = (TestFolder::new(), Computer::new());
    let project = folder.location("Layout.spwk");
    computer.run(|desk| {
        let state = import(desk, &write(&folder, FILE));
        save_with_piece(desk, &project);
        let remove = CatalogueCommand::RemoveImport(state.catalogue.imports()[0].id());
        let removal = Some(CatalogueEdit::Removal);
        for (request, undo, redo, count) in [
            (ProjectRequest::ChangeCatalogue(remove), removal, None, 0),
            (
                ProjectRequest::UndoCatalogue,
                Some(CatalogueEdit::Import),
                removal,
                1,
            ),
            (ProjectRequest::RedoCatalogue, removal, None, 0),
            (
                ProjectRequest::UndoCatalogue,
                Some(CatalogueEdit::Import),
                removal,
                1,
            ),
        ] {
            let state = ask(desk, request);
            assert_eq!(state.catalogue_history, CatalogueHistory { undo, redo });
            assert_eq!(state.catalogue.articles().count(), count);
            assert_eq!(desk.take_message(), None);
        }
        assert_eq!(
            shapeless(&ask(desk, ProjectRequest::Open(project.clone()))),
            0
        );
    });
    computer.run(|desk| {
        let state = settled(desk);
        assert_eq!(state.catalogue.articles().count(), 1);
        assert_eq!(state.catalogue_history, CatalogueHistory::default());
    });
}

#[test]
fn a_project_finds_its_articles_after_the_file_has_changed() {
    let (folder, computer) = (TestFolder::new(), Computer::new());
    let project = folder.location("Layout.spwk");
    computer.run(|desk| {
        import(desk, &write(&folder, FILE));
        let saved = save_with_piece(desk, &project);
        import(desk, &write(&folder, &FILE.replace(" 4 0", " 5 0")));
        let state = ask(desk, ProjectRequest::Open(project.clone()));
        assert_eq!(state.project, saved.project);
        assert_eq!(desk.take_message(), None);
    });
}

#[test]
fn a_project_on_another_computer_tells_what_to_import() {
    let folder = TestFolder::new();
    let project = folder.location("Layout.spwk");
    let file = write(&folder, FILE);
    let mut saved = None;
    Computer::new().run(|desk| {
        import(desk, &file);
        saved = Some(save_with_piece(desk, &project).project);
    });
    let saved = saved.unwrap();
    Computer::new().run(|desk| {
        let state = ask(desk, ProjectRequest::Open(project.clone()));
        assert_eq!(shapeless(&state), 1);
        let source = state.project.missing_sources()[0].clone();
        let known = KnownImport::None;
        let notice = ProjectNotice::MissingArticles(vec![MissingCollection { source, known }]);
        assert_eq!(desk.take_message(), Some(notice.into()));
        let state = import(desk, &file);
        assert_eq!(
            (state.project, state.changes),
            (Arc::clone(&saved), Changes::None)
        );
    });
}

#[test]
fn the_ending_of_a_file_chooses_its_importer() {
    let (folder, computer) = (TestFolder::new(), Computer::new());
    let plan = folder.location("Station.ANY");
    fs::write(plan.as_path(), ANYRAIL_PLAN).unwrap();
    let parameters = write(&folder, FILE);
    computer.run(|desk| {
        for (file, tool, articles) in [(&plan, "AnyRail", 2), (&parameters, "XTrackCAD", 1)] {
            let set = Arc::clone(&preview(desk, file).set);
            assert_eq!(set.source().tool, tool);
            assert_eq!(set.articles().len(), articles);
        }
    });
}

#[test]
fn files_that_cannot_be_imported_are_told() {
    let (folder, computer) = (TestFolder::new(), Computer::new());
    let wrong = write(&folder, "something else");
    computer.run(|desk| {
        for (file, failure) in [
            (wrong, ImportFailure::OtherKind),
            (folder.location("Missing.xtp"), ImportFailure::Missing),
            (folder.location("Example.txt"), ImportFailure::OtherKind),
        ] {
            let name = file.name();
            ask(desk, ProjectRequest::PreviewImport(file));
            let notice = ProjectNotice::NotImported(name, failure);
            assert_eq!(desk.take_message(), Some(notice.into()));
        }
    });
}

#[test]
fn a_catalogue_that_cannot_be_used_is_told() {
    let (folder, computer) = (TestFolder::new(), Computer::new());
    for place in [&computer.catalogue, &computer.shipped] {
        fs::write(place.location("x.json").as_path(), "{").unwrap();
    }
    computer.run(|desk| {
        settled(desk);
        let notice = ProjectNotice::CatalogueUnread(UnreadSets {
            imported: 1,
            shipped: 1,
        });
        assert_eq!(desk.take_message(), Some(notice.into()));
    });
    let file = write(&folder, FILE);
    with_desk(|desk| {
        let set = Arc::clone(&preview(desk, &file).set);
        ask(
            desk,
            ProjectRequest::ChangeCatalogue(CatalogueCommand::Import(set)),
        );
        let notice = ProjectNotice::CatalogueNotSaved(SaveProblem::NoFolder);
        assert_eq!(desk.take_message(), Some(notice.into()));
    });
}

#[test]
fn the_articles_that_come_with_the_program_can_be_placed() {
    let (folder, computer) = (TestFolder::new(), Computer::new());
    let set = PublishedSet::new(sample_published_parts()).unwrap();
    let file = computer.shipped.location("example.json");
    fs::write(file.as_path(), write_published(&set).unwrap()).unwrap();
    computer.run(|desk| {
        let state = save_with_piece(desk, &folder.location("Layout.spwk"));
        assert_eq!(desk.take_message(), None);
        assert_eq!(state.catalogue.articles().count(), set.articles().len());
        assert_eq!(state.project.track().pieces().count(), 1);
    });
}

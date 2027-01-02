// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Importing articles and what became of them.

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::ArticleNumber;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::CatalogueEdit;
use spwk_catalogue::api::CatalogueHistory;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::NumberStatus;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::TrackArticle;
use spwk_catalogue::api::Value;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin as ComponentOrigin;
use spwk_ports_interchange::api::CatalogueImporterDescriptor;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::SkipReason;
use spwk_ports_interchange::api::SkippedEntry;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::Scale;

use super::*;
use crate::catalogue_desk::ImportFailure;
use crate::catalogue_desk::ImportPreview;
use crate::catalogue_desk::KnownImport;
use crate::catalogue_desk::MissingCollection;
use crate::catalogue_desk::UnreadSets;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;
use crate::project_desk::SaveProblem;

const fn importer(
    id: &'static str,
    name: &'static str,
    files: &'static [FileType],
) -> CatalogueImporterDescriptor {
    CatalogueImporterDescriptor {
        component: ComponentDescriptor {
            id: ComponentId::new(id),
            name: MessageId::new(name),
            description: MessageId::new("import-xtrackcad-description"),
            extension_point: ExtensionPoint::Importer,
            origin: ComponentOrigin::BuiltIn,
        },
        files,
    }
}

const fn file_type(name: &'static str, extension: &'static str) -> FileType {
    FileType {
        name: MessageId::new(name),
        extension,
        media_type: "application/octet-stream",
    }
}

pub(super) const IMPORTERS: [CatalogueImporterDescriptor; 2] = [
    importer(
        "import-xtrackcad",
        "import-xtrackcad-name",
        &[
            file_type("file-type-xtp", "xtp"),
            file_type("file-type-cus", "cus"),
        ],
    ),
    importer(
        "import-anyrail",
        "import-anyrail-name",
        &[file_type("file-type-any", "any")],
    ),
];

fn source(collection: &str, version: &str) -> ThirdPartySource {
    ThirdPartySource {
        tool: "XTrackCAD".to_owned(),
        collection: collection.to_owned(),
        licence: None,
        version: version.to_owned(),
    }
}

pub(super) fn set(collection: &str, version: &str) -> Arc<ImportedSet> {
    let source = source(collection, version);
    let straight = |number: &str, length| {
        let length = Value::plain(Length::from_millimetres(length));
        let measures = Measures::Straight { length };
        Article {
            id: ArticleId::imported(&[number]),
            numbers: vec![ArticleNumber {
                brand: "Example".to_owned(),
                number: number.to_owned(),
                status: NumberStatus::Current,
            }],
            names: [("und".to_owned(), format!("Straight {number}"))].into(),
            origin: Origin::ThirdParty(source.clone()),
            replaced_by: None,
            sources: Vec::new(),
            track: TrackArticle::derived(
                Scale::new(87.0).unwrap(),
                Length::from_millimetres(16.5),
                measures,
            )
            .unwrap(),
        }
    };
    let articles = [straight("S2", 200.0), straight("S1", 100.0)];
    Arc::new(ImportedSet::new(source.clone(), articles))
}

fn preview(skipped: usize) -> Arc<ImportPreview> {
    let entry = |line| SkippedEntry {
        name: format!("Crossover {line}"),
        line: Some(line),
        reason: SkipReason::Shape,
    };
    Arc::new(ImportPreview {
        set: set("Example track", "a"),
        skipped: (0..skipped).map(|place| entry(10 + place)).collect(),
        other_entries: 2,
        known: KnownImport::OtherVersion,
    })
}

/// A Catalogue with these data sets, the latest last.
pub(super) fn having(sets: &[Arc<ImportedSet>]) -> ProjectState {
    ProjectState {
        catalogue: Arc::new(Catalogue::of(sets.to_vec())),
        ..ProjectState::default()
    }
}

fn open(project: ProjectState, language: &str, size: Vec2) -> Window {
    Start {
        project,
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open()
}

impl Window {
    fn show_data_sets(&mut self) {
        let (menu, command) = (self.text("menu-file"), self.text("command-data-sets"));
        self.go_to_item(&menu, &command);
        self.press(Modifiers::NONE, Key::Enter);
        assert!(self.has_dialog());
    }

    pub(super) fn tell(&mut self, message: impl Into<ProjectMessage>) {
        let message = message.into();
        self.files
            .change(|content| content.messages.push_back(message));
        self.harness.run();
    }

    pub(super) fn shows(&self, text: &str) -> bool {
        self.harness.query_all_by_label_contains(text).count() > 0
    }

    pub(super) fn enter_on(&mut self, id: &'static str) {
        let label = self.text(id);
        self.tab_to(&label);
        self.press(Modifiers::NONE, Key::Enter);
    }
}

#[test]
fn the_keyboard_alone_imports_after_a_preview() {
    let mut window = open(ProjectState::default(), "en-GB", smallest(1.0));
    window.show_data_sets();
    assert!(window.shows("Nothing is imported yet"));
    let file = FileLocation::new("/xtrkcad/example.xtp".into());
    window
        .files
        .change(|content| content.answer = FileAnswer::Chosen(file));
    window.enter_on("data-sets-import");
    window.files.change(|content| {
        let question = content.questions.last().unwrap();
        let is_open = matches!(
            &question.purpose,
            FilePurpose::Open(kind) if kind.extensions == ["xtp", "cus", "any"]
        );
        assert!(is_open, "{question:?}");
    });
    window.harness.run();
    let read = "read articles in example.xtp";
    assert_eq!(window.files.requests(), [read]);

    window.tell(ProjectMessage::Preview(preview(1)));
    for text in [
        "Example track holds 2 articles",
        "Another version",
        "1 entry is left out",
        "2 entries are no track",
        "Track has gaps (line 10)",
        "Straight S1",
        "Straight, 100\u{a0}mm",
    ] {
        assert!(window.shows(text), "{text}");
    }
    window.tab_to("Import 2 articles");
    window.press(Modifiers::NONE, Key::Enter);
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), [read, "import Example track"]);
    window.files.change(|content| {
        let done = ProjectMessage::Imported(set("Example track", "a"));
        content.messages.push_back(done);
    });
    window.harness.run_steps(3);
    window.harness.get_by_value("Example track is imported.");
}

#[test]
fn a_file_without_track_cannot_be_imported() {
    let mut window = open(ProjectState::default(), "en-GB", smallest(1.0));
    window.tell(ProjectMessage::Preview(Arc::new(ImportPreview {
        set: Arc::new(ImportedSet::new(source("Houses", "a"), [])),
        skipped: Vec::new(),
        other_entries: 1,
        known: KnownImport::None,
    })));
    assert!(window.shows("Houses holds no article"));
    assert!(!window.shows("Import 0"));
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), Vec::<String>::new());
}

#[test]
fn a_data_set_goes_and_comes_back() {
    let sets = [
        set("B track", "a"),
        set("A track", "a"),
        set("A track", "b"),
    ];
    let mut window = open(having(&sets), "en-GB", smallest(1.0));
    window.show_data_sets();
    assert!(window.shows("Earlier version"));
    window.tab_to("A track");
    window.press(Modifiers::NONE, Key::ArrowDown);
    assert!(!window.shows("Undo") && !window.shows("Redo"));
    window.enter_on("data-set-remove");
    let removed = format!("remove {}", sets[1].id());
    assert_eq!(window.files.requests(), std::slice::from_ref(&removed));

    assert!(window.has_dialog());
    window.files.change(|content| {
        content.state.catalogue_history = CatalogueHistory {
            undo: Some(CatalogueEdit::Removal),
            redo: Some(CatalogueEdit::Import),
        };
    });
    window.harness.run();
    for label in ["Undo removal", "Redo import"] {
        window.tab_to(label);
        window.press(Modifiers::NONE, Key::Enter);
        assert!(window.has_dialog());
    }
    let [undo, redo] = ["undo", "redo"].map(|step| format!("{step} in the Catalogue"));
    assert_eq!(window.files.requests(), [removed, undo, redo]);
}

#[test]
fn missing_articles_are_named_with_a_way_to_import_them() {
    let mut window = open(ProjectState::default(), "en-GB", smallest(1.0));
    let missing = |name, known| MissingCollection {
        source: source(name, "a"),
        known,
    };
    window.tell(ProjectNotice::MissingArticles(vec![
        missing("Example track", KnownImport::None),
        missing("Old track", KnownImport::OtherVersion),
    ]));
    assert!(window.shows("Example track (XTrackCAD)"));
    assert!(window.shows("Old track (XTrackCAD), imported in another version"));
    window.enter_on("data-sets-import");
    window
        .files
        .change(|content| assert_eq!(content.questions.len(), 1));
}

#[test]
fn every_problem_is_told_in_both_languages_and_fits() {
    for language in LANGUAGES {
        for notice in [
            ProjectNotice::NotImported("x.xtp".to_owned(), ImportFailure::Missing),
            ProjectNotice::NotImported("x.xtp".to_owned(), ImportFailure::Denied),
            ProjectNotice::NotImported("x.xtp".to_owned(), ImportFailure::OtherKind),
            ProjectNotice::NotImported("x.xtp".to_owned(), ImportFailure::TooLarge),
            ProjectNotice::NotImported("x.xtp".to_owned(), ImportFailure::Unreadable),
            ProjectNotice::CatalogueNotSaved(SaveProblem::NoSpace),
            ProjectNotice::CatalogueNotSaved(SaveProblem::TooLarge),
            ProjectNotice::CatalogueNotSaved(SaveProblem::NotWritten),
            ProjectNotice::CatalogueUnread(UnreadSets {
                imported: 2,
                shipped: 1,
            }),
        ] {
            let mut window = open(ProjectState::default(), language, smallest(2.0));
            window.tell(notice);
            assert!(window.has_dialog());
            window.press(Modifiers::NONE, Key::Escape);
            assert!(!window.has_dialog());
        }
    }
}

#[cfg(windows)]
#[test]
fn the_dialogs_look_as_designed() {
    let sets = [
        set("B track", "a"),
        set("A track", "a"),
        set("A track", "b"),
    ];
    let mut project = having(&sets);
    project.catalogue_history.undo = Some(CatalogueEdit::Removal);
    let mut window = open(project, "en-GB", Vec2::new(900.0, 600.0));
    window.show_data_sets();
    draw_alone(|| window.harness.snapshot("data-sets"));
    window.press(Modifiers::NONE, Key::Escape);
    window.tell(ProjectMessage::Preview(preview(3)));
    draw_alone(|| window.harness.snapshot("import-preview"));
    window.press(Modifiers::NONE, Key::Escape);
    window.tell(ProjectNotice::MissingArticles(vec![MissingCollection {
        source: source("Example track", "a"),
        known: KnownImport::OtherVersion,
    }]));
    draw_alone(|| window.harness.snapshot("missing-articles"));
}

#[test]
fn the_import_can_be_decided_in_the_smallest_window() {
    for language in LANGUAGES {
        let mut window = open(ProjectState::default(), language, smallest(2.0));
        window.tell(ProjectMessage::Preview(preview(30)));
        let count = spwk_l10n::api::Number::whole(2_usize);
        let arguments = spwk_l10n::api::Arguments::new().number("count", count);
        let id = MessageId::new("import-action");
        let label = window.harness.state().translator.text_with(id, &arguments);
        window.tab_to(&label);
        window.press(Modifiers::NONE, Key::Enter);
        assert_eq!(window.files.requests(), ["import Example track"]);
    }
}

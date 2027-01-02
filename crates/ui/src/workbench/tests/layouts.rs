// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening layouts of other programs.

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::TrackGeometry;
use spwk_geometry::api::Curve;
use spwk_layout_import::api::LayoutImport;
use spwk_layout_import::api::Suggestions;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporterDescriptor;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::Length;
use spwk_track::api::DrawingShape;
use spwk_track::api::ImportedAs;
use spwk_track::api::Marker;
use spwk_track::api::Note;
use spwk_track::api::TrackBed;

use super::*;
use crate::browser::GuideTopic;
use crate::catalogue_desk::ImportFailure;
use crate::layout_preview::LayoutPreview;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;

const fn file(name: MessageId, extension: &'static str) -> FileType {
    FileType {
        name,
        extension,
        media_type: "text/plain",
    }
}

const FILES: &[FileType] = &[
    file(MessageId::new("file-type-xtc"), "xtc"),
    file(MessageId::new("file-type-xtce"), "xtce"),
];

pub(super) const IMPORTER: LayoutImporterDescriptor = LayoutImporterDescriptor {
    component: ComponentDescriptor {
        id: ComponentId::new("import-xtrackcad-layout"),
        name: MessageId::new("import-xtrackcad-layout-name"),
        description: MessageId::new("import-xtrackcad-layout-description"),
        extension_point: ExtensionPoint::Importer,
        origin: Origin::BuiltIn,
    },
    files: FILES,
};

/// A straight piece at this place of a row.
fn straight(line: u8, number: Option<&str>, catalogue: &Catalogue) -> ImportedPiece {
    let start = DVec2::new(0.0, f64::from(line) * 50.0);
    let curve = Curve::between(start, start + DVec2::new(100.0, 0.0)).unwrap();
    ImportedPiece {
        line: line.into(),
        label: number.map(|number| {
            let known = catalogue.with_number(number).next();
            let name = known.and_then(|article| article.name("en-GB"));
            Arc::new(ImportedAs {
                tool: "XTrackCAD".to_owned(),
                brand: "Example".to_owned(),
                number: number.to_owned(),
                name: name.unwrap_or("Straight track").to_owned(),
            })
        }),
        suggestion: None,
        scale: None,
        shape: ImportedShape::Ways(TrackGeometry::of_curve(curve)),
        layer: 0,
        heights: BTreeMap::new(),
        bed: TrackBed::default(),
    }
}

fn preview_layers() -> Vec<ImportedLayer> {
    vec![ImportedLayer {
        name: "Main".to_owned(),
        is_visible: true,
        is_locked: false,
        is_module: false,
        colour: None,
    }]
}

/// Two lines and a note.
fn drawings() -> Vec<ImportedDrawing> {
    let line = |y| DrawingShape::Line([DVec2::new(0.0, y), DVec2::new(50.0, y)]);
    let note = DrawingShape::Note(Note {
        at: DVec2::ZERO,
        text: "Wiring\nwiring.pdf".to_owned(),
        link: None,
        files: Vec::new(),
    });
    let drawings = [(10, line(300.0)), (11, line(310.0)), (12, note)];
    let drawings = drawings.map(|(line, shape)| ImportedDrawing {
        line,
        layer: 0,
        drawing: shape.into(),
    });
    drawings.into()
}

/// A layout with a piece of the only article of the Catalogue, free track, and one of everything
/// that the user has to know.
fn preview() -> Arc<LayoutPreview> {
    let catalogue = Catalogue::of(vec![imports::set("Example track", "a")]);
    let mut pieces = vec![
        straight(3, Some("S1"), &catalogue),
        straight(4, Some("S9"), &catalogue),
        straight(5, None, &catalogue),
        straight(6, None, &catalogue),
        straight(9, None, &catalogue),
    ];
    pieces[4].shape = ImportedShape::Ends(Vec::new());
    let problem = |line, kind| LayoutProblem {
        line: Some(line),
        kind,
    };
    let layout = ImportedLayout {
        title: "Harbour".to_owned(),
        layers: preview_layers(),
        pieces,
        problems: vec![
            problem(7, LayoutProblemKind::Damaged),
            problem(8, LayoutProblemKind::Gap(Length::from_millimetres(0.4))),
            problem(
                12,
                LayoutProblemKind::MissingDocument("wiring.pdf".to_owned()),
            ),
        ],
        drawings: drawings(),
        left_out: BTreeMap::from([(LeftOut::Heights, 12), (LeftOut::VehicleValues, 3)]),
        ..ImportedLayout::default()
    };
    Arc::new(LayoutPreview {
        name: "Harbour".to_owned(),
        import: LayoutImport::new(&layout, &catalogue, Suggestions::Unconfirmed).unwrap(),
        confirmed: None,
        vehicles: None,
    })
}

/// A layout whose importer suggests an article for its first piece, and whose second one lacks the
/// place of an end.
fn preview_with_suggestions() -> Arc<LayoutPreview> {
    let catalogue = Catalogue::of(vec![imports::set("Example track", "a")]);
    let mut first = straight(1, None, &catalogue);
    let label = |brand: &str, number: &str, name: &str| {
        Some(Arc::new(ImportedAs {
            tool: "WinTrack".to_owned(),
            brand: brand.to_owned(),
            number: number.to_owned(),
            name: name.to_owned(),
        }))
    };
    first.label = label("", "", "5118");
    first.suggestion = label("Example", "S1", "");
    let mut second = straight(2, None, &catalogue);
    second.label = label("", "", "943");
    let ends = second.shape.ends();
    second.shape = ImportedShape::SomeEnds {
        known: ends[..1].to_vec(),
        missing: 1,
    };
    let layout = ImportedLayout {
        places: Places::Objects,
        layers: preview_layers(),
        pieces: vec![first, second],
        problems: vec![LayoutProblem {
            line: None,
            kind: LayoutProblemKind::NoScale,
        }],
        drawings: vec![ImportedDrawing {
            line: 3,
            layer: 0,
            drawing: DrawingShape::Marker(Marker {
                at: DVec2::ZERO,
                imported_as: label("", "", "77").unwrap(),
            })
            .into(),
        }],
        ..ImportedLayout::default()
    };
    let import = |suggestions| LayoutImport::new(&layout, &catalogue, suggestions).unwrap();
    Arc::new(LayoutPreview {
        name: "Harbour".to_owned(),
        import: import(Suggestions::Unconfirmed),
        confirmed: Some(import(Suggestions::Confirmed)),
        vehicles: None,
    })
}

#[test]
fn suggested_articles_count_only_after_the_user_confirmed_them() {
    let mut window = open("en-GB", Vec2::new(900.0, 600.0));
    window.tell(ProjectMessage::Layout(preview_with_suggestions()));
    for text in [
        "None of it refers to an article",
        "For 1 piece its number suggests one",
        "5118, probably Example S1",
        "No scale or gauge",
        "Object 2",
        "The place of 1 end is unknown",
        "Markers for buildings and other objects",
    ] {
        assert!(window.shows(text), "{text}");
    }
    assert!(!window.shows("Article of the Catalogue"));
    window.enter_on("layout-open");
    window.tell(ProjectMessage::Layout(preview_with_suggestions()));
    window.click_on(Role::CheckBox, "Use the suggested articles");
    assert!(window.shows("Article of the Catalogue"));
    assert!(window.shows("1 piece refers to an article"));
    window.enter_on("layout-open");
    assert_eq!(
        window.files.requests(),
        [
            "open layout Harbour",
            "open layout Harbour with suggestions"
        ]
    );
}

#[cfg(windows)]
#[test]
fn suggested_articles_look_as_designed() {
    let mut window = open("en-GB", Vec2::new(900.0, 600.0));
    window.tell(ProjectMessage::Layout(preview_with_suggestions()));
    draw_alone(|| window.harness.snapshot("layout-suggestions"));
}

fn open(language: &str, size: Vec2) -> Window {
    Start {
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open()
}

#[test]
fn the_keyboard_alone_opens_a_layout_after_a_preview() {
    let mut window = open("en-GB", smallest(1.0));
    let file = FileLocation::new("/layouts/Harbour.xtce".into());
    window
        .files
        .change(|content| content.answer = FileAnswer::Chosen(file));
    let (menu, command) = (
        window.text("menu-file"),
        window.text("command-import-layout"),
    );
    window.go_to_item(&menu, &command);
    window.press(Modifiers::NONE, Key::Enter);
    window.files.change(|content| {
        let question = content.questions.last().unwrap();
        assert_eq!(question.purpose.kind().unwrap().extensions, ["xtc", "xtce"]);
    });
    window.harness.run();
    let read = "read layout Harbour.xtce";
    assert_eq!(window.files.requests(), [read]);

    window.tell(ProjectMessage::Layout(preview()));
    for text in [
        "Harbour holds 4 pieces of track",
        "1 piece refers to an article",
        "To have more articles recognised",
        "4 places in the file need your attention",
        "Line 7",
        "Not readable",
        "lie 0.4\u{a0}mm apart",
        "Line 9",
        "No track fits the ends",
        "S9 – Straight track",
        "the article is not in the Catalogue",
        "Track without a name",
        "S1 – Straight S1",
        "Its document wiring.pdf is not in the file",
        "Is taken over",
    ] {
        assert!(window.shows(text), "{text}");
    }
    window.press(Modifiers::NONE, Key::F1);
    let topic = help::guide(GuideTopic::ImportedLayouts, "en-GB");
    assert_eq!(*window.opened.borrow(), [topic]);
    window.enter_on("layout-open");
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), [read, "open layout Harbour"]);
}

#[test]
fn an_empty_layout_cannot_be_opened() {
    let mut window = open("en-GB", smallest(1.0));
    let layout = ImportedLayout::default();
    let import = LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed);
    window.tell(ProjectMessage::Layout(Arc::new(LayoutPreview {
        name: "Empty".to_owned(),
        import: import.unwrap(),
        confirmed: None,
        vehicles: None,
    })));
    assert!(window.shows("Empty holds nothing"));
    assert!(!window.shows("Open as Project"));
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
}

/// A layout of drawings alone.
pub(super) fn sketch() -> LayoutImport {
    let layout = ImportedLayout {
        layers: preview_layers(),
        drawings: drawings(),
        ..ImportedLayout::default()
    };
    LayoutImport::new(&layout, &Catalogue::default(), Suggestions::Unconfirmed).unwrap()
}

#[test]
fn a_layout_of_drawings_alone_can_be_opened() {
    let mut window = open("en-GB", smallest(1.0));
    window.tell(ProjectMessage::Layout(Arc::new(LayoutPreview {
        name: "Sketch".to_owned(),
        import: sketch(),
        confirmed: None,
        vehicles: None,
    })));
    assert!(window.shows("Sketch holds no track, but drawings or notes"));
    window.enter_on("layout-open");
    assert_eq!(window.files.requests(), ["open layout Sketch"]);
}

#[test]
fn a_layout_that_is_not_opened_is_explained() {
    for language in LANGUAGES {
        for (failure, id) in [
            (
                ImportFailure::OtherKind,
                MessageId::new("layout-foreign-file"),
            ),
            (
                ImportFailure::OtherVersion("9".to_owned()),
                MessageId::new("import-unread-version"),
            ),
            (ImportFailure::Damaged, MessageId::new("import-damaged")),
        ] {
            let mut window = open(language, smallest(2.0));
            let arguments = spwk_l10n::api::Arguments::new()
                .text("file", "x.xtc")
                .text("version", "9");
            let text = window.harness.state().translator.text_with(id, &arguments);
            window.tell(ProjectNotice::LayoutNotImported(
                "x.xtc".to_owned(),
                failure,
            ));
            assert!(window.shows(&text), "{text}");
            window.press(Modifiers::NONE, Key::Escape);
            assert!(!window.has_dialog());
        }
    }
}

#[test]
fn the_layout_can_be_opened_in_the_smallest_window() {
    for language in LANGUAGES {
        for preview in [preview(), preview_with_suggestions()] {
            let mut window = open(language, smallest(2.0));
            window.tell(ProjectMessage::Layout(preview));
            window.enter_on("layout-open");
            assert_eq!(window.files.requests(), ["open layout Harbour"]);
        }
    }
}

#[cfg(windows)]
#[test]
fn the_preview_looks_as_designed() {
    let mut window = open("en-GB", Vec2::new(900.0, 600.0));
    window.tell(ProjectMessage::Layout(preview()));
    draw_alone(|| window.harness.snapshot("layout-preview"));
}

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
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedShape;
use spwk_ports_interchange::api::LayoutImporterDescriptor;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_shared_kernel::api::Length;
use spwk_track::api::ImportedAs;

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
        scale: None,
        shape: ImportedShape::Ways(TrackGeometry::of_curve(curve)),
        layer: 0,
    }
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
        layers: vec![ImportedLayer {
            name: "Main".to_owned(),
            is_visible: true,
            is_locked: false,
            is_module: false,
            colour: None,
        }],
        pieces,
        problems: vec![
            problem(7, LayoutProblemKind::Damaged),
            problem(8, LayoutProblemKind::Gap(Length::from_millimetres(0.4))),
        ],
        left_out: BTreeMap::from([(LeftOut::Heights, 12), (LeftOut::Vehicles, 3)]),
        ..ImportedLayout::default()
    };
    Arc::new(LayoutPreview {
        name: "Harbour".to_owned(),
        import: LayoutImport::new(layout, &catalogue).unwrap(),
    })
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
        assert_eq!(question.kind.extensions, ["xtc", "xtce"]);
    });
    window.harness.run();
    let read = "read layout Harbour.xtce";
    assert_eq!(window.files.requests(), [read]);

    window.tell(ProjectMessage::Layout(preview()));
    for text in [
        "Harbour holds 4 pieces of track",
        "1 piece refers to an article",
        "To have more articles recognised",
        "3 places in the file need your attention",
        "Line 7",
        "Not readable",
        "lie 0.4\u{a0}mm apart",
        "Line 9",
        "No track fits the ends",
        "S9 – Straight track",
        "the article is not in the Catalogue",
        "Track without a name",
        "S1 – Straight S1",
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
fn a_layout_without_track_cannot_be_opened() {
    let mut window = open("en-GB", smallest(1.0));
    let import = LayoutImport::new(ImportedLayout::default(), &Catalogue::default());
    window.tell(ProjectMessage::Layout(Arc::new(LayoutPreview {
        name: "Empty".to_owned(),
        import: import.unwrap(),
    })));
    assert!(window.shows("Empty holds no track"));
    assert!(!window.shows("Open as Project"));
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
}

#[test]
fn a_layout_that_is_not_opened_is_explained() {
    for language in LANGUAGES {
        for (failure, id) in [
            (
                ImportFailure::OtherKind,
                MessageId::new("layout-other-kind"),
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
        let mut window = open(language, smallest(2.0));
        window.tell(ProjectMessage::Layout(preview()));
        window.enter_on("layout-open");
        assert_eq!(window.files.requests(), ["open layout Harbour"]);
    }
}

#[cfg(windows)]
#[test]
fn the_preview_looks_as_designed() {
    let mut window = open("en-GB", Vec2::new(900.0, 600.0));
    window.tell(ProjectMessage::Layout(preview()));
    window.harness.snapshot("layout-preview");
}

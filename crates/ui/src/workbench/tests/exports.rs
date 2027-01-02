// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writing the Project for other programs.

use std::collections::BTreeSet;
use std::sync::Arc;

use spwk_document::api::Date;
use spwk_document::api::Edition;
use spwk_geometry::api::Curve;
use spwk_geometry::api::Pose;
use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::DataPolicy;
use spwk_ports_interchange::api::DocumentExporterDescriptor;
use spwk_ports_interchange::api::ExportLoss;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::ExportedContent;
use spwk_ports_interchange::api::ExporterDescriptor;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::FindingPolicy;
use spwk_ports_interchange::api::Graphics;
use spwk_ports_interchange::api::PageCount;
use spwk_ports_interchange::api::is_formula;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingShape;
use spwk_track::api::Label;
use spwk_track::api::Note;

use super::*;
use crate::project_desk::ProjectAccess;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;
use crate::project_desk::SaveProblem;

const fn component(
    id: &'static str,
    name: &'static str,
    hint: &'static str,
) -> ComponentDescriptor {
    ComponentDescriptor {
        id: ComponentId::new(id),
        name: MessageId::new(name),
        description: MessageId::new(hint),
        extension_point: ExtensionPoint::Exporter,
        origin: Origin::BuiltIn,
    }
}

const fn file(name: &'static str, extension: &'static str) -> FileType {
    FileType {
        name: MessageId::new(name),
        extension,
        media_type: "text/plain",
    }
}

/// The words in the title of the Project that are formulas.
fn formulas_of_title(source: ExportSource<'_>) -> BTreeSet<String> {
    let title = source.project.settings().title();
    let formulas = title.split(' ').filter(|text| is_formula(text));
    formulas.map(str::to_owned).collect()
}

/// Three exporters for documents, two for parts lists and one for the track.
pub(super) fn exporters() -> Exporters {
    let list = |component, file| ExporterDescriptor {
        component,
        content: ExportedContent::PartsList,
        file,
        losses: &[],
        formulas: None,
    };
    Exporters {
        documents: vec![
            DocumentExporterDescriptor {
                component: component("pdf", "export-pdf-name", "export-pdf-description"),
                file: file("file-type-pdf", "pdf"),
                pages: PageCount::Any,
                graphics: Graphics::Vector,
                findings: FindingPolicy::Refuse,
                data: DataPolicy::Embed,
            },
            DocumentExporterDescriptor {
                component: component("svg", "export-svg-name", "export-svg-description"),
                file: file("file-type-svg", "svg"),
                pages: PageCount::One,
                graphics: Graphics::Vector,
                findings: FindingPolicy::Write,
                data: DataPolicy::Refuse,
            },
            DocumentExporterDescriptor {
                component: component("png", "export-png-name", "export-png-description"),
                file: file("file-type-png", "png"),
                pages: PageCount::One,
                graphics: Graphics::Pixels,
                findings: FindingPolicy::Write,
                data: DataPolicy::Refuse,
            },
        ],
        projects: vec![
            ExporterDescriptor {
                formulas: Some(formulas_of_title),
                ..list(
                    component("parts-csv", "export-csv-name", "export-csv-description"),
                    file("file-type-csv", "csv"),
                )
            },
            list(
                component("parts-json", "export-json-name", "export-json-description"),
                file("file-type-json", "json"),
            ),
            ExporterDescriptor {
                component: component("omrif", "export-omrif-name", "export-omrif-description"),
                content: ExportedContent::TrackPlan,
                file: file("file-type-omrif", "omrif"),
                losses: &[
                    ExportLoss::Articles,
                    ExportLoss::Settings,
                    ExportLoss::Drawings,
                    ExportLoss::Layers,
                ],
                formulas: None,
            },
        ],
    }
}

/// The day that documents name in tests.
#[expect(
    clippy::unnecessary_wraps,
    reason = "the clock of the program can fail"
)]
pub(super) const fn today() -> Option<Date> {
    Some(Date {
        year: 2026,
        month: 12,
        day: 24,
    })
}

/// `project` with a title.
fn titled(project: &ProjectState) -> ProjectState {
    with_title(project, "Harbour")
}

fn with_title(project: &ProjectState, title: &str) -> ProjectState {
    let mut editor = Editor::new((*project.project).clone());
    let settings = editor.project().settings().clone();
    let settings = settings.with_title(title.to_owned()).unwrap();
    editor.execute(Edit::ChangeSettings(settings)).unwrap();
    ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    }
}

/// A Project with one straight of `length` millimetres.
pub(super) fn long_track(length: f64) -> ProjectState {
    straights(&[(0.0, 0.0), (length, 0.0)])
}

/// Free track from each corner to the next one.
fn straights(corners: &[(f64, f64)]) -> ProjectState {
    let mut editor = Editor::new(Project::default());
    let ends = corners.iter().zip(corners.iter().skip(1));
    let curves = ends.map(|(from, to)| Curve::between((*from).into(), (*to).into()).unwrap());
    let place = Edit::PlaceFree {
        curves: curves.collect(),
        layer: ObjectId::FIRST,
    };
    editor.execute(place).unwrap();
    ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    }
}

impl Window {
    /// Chooses the option called `option` from the field called `field`, both by their messages.
    pub(super) fn pick(&mut self, field: &'static str, option: &'static str) {
        let (field, option) = (self.text(field), self.text(option));
        self.pick_text(&field, &option);
    }

    pub(super) fn pick_text(&mut self, field: &str, option: &str) {
        let field = self.harness.get_by_role_and_label(Role::ComboBox, field);
        field.focus();
        self.harness.run();
        self.press(Modifiers::NONE, Key::Enter);
        let option = self
            .harness
            .get_by_role_and_label(Role::ListBoxOption, option);
        option.click_accesskit();
        self.harness.run();
    }

    /// The names in the open list of the field with this message.
    pub(super) fn options(&mut self, field: &'static str) -> Vec<String> {
        let label = self.text(field);
        let field = self.harness.get_by_role_and_label(Role::ComboBox, &label);
        field.focus();
        self.harness.run();
        self.press(Modifiers::NONE, Key::Enter);
        let options = self.harness.query_all_by_role(Role::ListBoxOption);
        let names = options.filter_map(|option| option.accesskit_node().label());
        let names = names.collect();
        self.press(Modifiers::NONE, Key::Escape);
        names
    }

    pub(super) fn choose_file(&mut self) {
        let button = self.text("export-choose-file");
        let button = self
            .harness
            .get_by_role_and_label(Role::DefaultButton, &button);
        button.click_accesskit();
        self.harness.run_steps(3);
    }

    /// Answers the platform's dialog, which asks for a file of the type `extension`.
    pub(super) fn answer_with(&mut self, extension: &str, path: &str) {
        self.files.change(|content| {
            let [question] = content.questions.as_slice() else {
                panic!("{:?}", content.questions);
            };
            assert!(
                matches!(&question.purpose, FilePurpose::Save { kind, .. } if kind.extensions == [extension])
            );            content.answer = FileAnswer::Chosen(FileLocation::new(path.into()));
        });
        self.harness.run_steps(3);
    }

    /// The name and the description of the preview.
    pub(super) fn preview(&self) -> (String, String) {
        let role = Role::GraphicsDocument;
        let mut found = self.harness.query_all_by_role(role).filter_map(|node| {
            let node = node.accesskit_node();
            let name = node.label().filter(|name| name.starts_with("Preview"))?;
            Some((name, node.description().unwrap_or_default()))
        });
        found.next().unwrap()
    }
}

/// The window with the dialog over it.
fn open(language: &str) -> Window {
    open_with(titled(&ProjectState::default()), language, smallest(1.0))
}

pub(super) fn open_with(project: ProjectState, language: &str, size: Vec2) -> Window {
    let mut window = Start {
        project,
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open();
    let (menu, command) = (window.text("menu-file"), window.text("command-export"));
    window.go_to_item(&menu, &command);
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
    window
}

#[test]
fn the_chosen_exporter_writes_the_chosen_file() {
    let mut window = open("de-DE");
    window.pick("export-what", "export-parts-list");
    window.pick("export-format", "export-json-name");
    window.choose_file();
    window.answer_with("json", "/lists/Parts.json");
    let expected = ["parts-json into Parts.json in de-DE"];
    assert_eq!(window.files.requests(), expected);
    assert!(!window.has_dialog());
}

#[test]
fn a_pdf_uses_the_edition_selected_for_the_preview() {
    for language in LANGUAGES {
        let mut window = open(language);
        let label = window.text("export-edition");
        let choices = [
            "export-edition-dark",
            "export-edition-light",
            "export-edition-dark-contrast",
            "export-edition-light-contrast",
        ];
        let names = choices.map(|id| window.text(id));
        assert_eq!(window.value(Role::ComboBox, &label).as_ref(), names.first());
        assert_eq!(window.options("export-edition"), names);
        for id in choices.into_iter().skip(1) {
            window.pick("export-edition", id);
            assert_eq!(window.value(Role::ComboBox, &label), Some(window.text(id)));
        }
        window.choose_file();
        window.answer_with("pdf", "/plans/Harbour.pdf");
        window
            .files
            .change(|content| assert_eq!(content.edition, Some(Edition::LightContrast)));
    }
}

#[test]
fn a_list_as_pdf_can_hold_its_data() {
    let mut window = open("en-GB");
    let label = window.text("export-data");
    let plan = window
        .harness
        .query_by_role_and_label(Role::ComboBox, &label);
    assert!(plan.is_none(), "no format holds the data of a plan");
    window.pick("export-what", "export-parts-list");
    let offered = window.options("export-data");
    assert_eq!(
        offered,
        ["None", "CSV for spreadsheets", "JSON for programs"]
    );
    window.pick("export-data", "export-json-name");
    window.choose_file();
    window.answer_with("pdf", "/lists/Parts.pdf");
    let expected = ["pdf into Parts.pdf with the title 'Harbour' and the data of parts-json"];
    assert_eq!(window.files.requests(), expected);
}

#[test]
fn formulas_are_named_before_the_file_is_chosen() {
    let project = with_title(&ProjectState::default(), "=1+1 @A1 Harbour =2+2 =3+3 =4+4");
    let mut window = open_with(project, "en-GB", smallest(1.0));
    let warning = "5 entries look like formulas. A spreadsheet program could execute them, \
        so import their columns as text:";
    let shown = |window: &Window| {
        let texts = [warning, "=1+1", "=2+2", "=3+3", "=4+4", "and 2 more"];
        texts.map(|text| window.harness.query_by_value(text).is_some())
    };
    let (none, named) = ([false; 6], [true, true, true, true, false, true]);
    window.pick("export-what", "export-parts-list");
    assert_eq!(shown(&window), none, "a PDF without data");
    window.pick("export-data", "export-csv-name");
    assert_eq!(shown(&window), named, "a PDF with a list for spreadsheets");
    window.pick("export-format", "export-csv-name");
    assert_eq!(shown(&window), named, "a list for spreadsheets");
    window.choose_file();
    window.answer_with("csv", "/lists/Parts.csv");
    let expected = ["parts-csv into Parts.csv in en-GB"];
    assert_eq!(window.files.requests(), expected);

    let mut window = open("en-GB");
    window.pick("export-what", "export-parts-list");
    window.pick("export-format", "export-csv-name");
    assert_eq!(shown(&window), none, "a list without formulas");
}

#[test]
fn a_pdf_needs_a_title_that_the_project_keeps() {
    let mut window = open_with(long_track(200.0), "en-GB", smallest(1.0));
    window.choose_file();
    assert!(window.has_dialog());
    window
        .files
        .change(|content| assert_eq!(content.questions.len(), 0));
    assert_eq!(window.focused().as_deref(), Some("Title"));
    let field = window
        .harness
        .get_by_role_and_label(Role::TextInput, "Title");
    field.type_text("Harbour");
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    window.harness.run_steps(3);
    window.answer_with("pdf", "/plans/Harbour.pdf");
    let requests = window.files.requests();
    let [edit, export] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    assert!(
        edit.starts_with("Edit ChangeSettings") && edit.contains("Harbour"),
        "{edit}"
    );
    assert_eq!(export, "pdf into Harbour.pdf with the title 'Harbour'");
}

#[test]
fn a_picture_is_written_without_a_title() {
    let mut window = open_with(long_track(200.0), "en-GB", smallest(1.0));
    window.pick("export-format", "export-svg-name");
    window.choose_file();
    window.answer_with("svg", "/plans/Plan.svg");
    let expected = ["svg into Plan.svg with the title ''"];
    assert_eq!(window.files.requests(), expected);
}

#[test]
fn each_content_has_its_formats() {
    let mut window = open("en-GB");
    assert_eq!(window.options("export-format").len(), 4);
    window.pick("export-what", "export-parts-list");
    let names = ["export-pdf-name", "export-csv-name", "export-json-name"];
    let names = names.map(|name| window.text(name));
    assert_eq!(window.options("export-format"), names);
}

#[test]
fn a_scale_says_how_many_pages_it_needs() {
    let mut window = open_with(titled(&long_track(2000.0)), "en-GB", smallest(1.0));
    let on_one_page = |window: &mut Window| {
        let scales = window.options("export-scale").into_iter();
        scales
            .filter(|scale| !scale.contains("pages"))
            .collect::<Vec<_>>()
    };
    let upright = on_one_page(&mut window);
    let (first, label) = (upright.first().cloned(), window.text("export-scale"));
    assert_eq!(first.as_deref(), Some("1:15"));
    assert_eq!(window.value(Role::ComboBox, &label), first);
    window.pick("export-orientation", "export-landscape");
    assert!(on_one_page(&mut window).len() > upright.len());
    window.pick_text(&label, "1:5 on 3 pages");
    let (name, _) = window.preview();
    assert_eq!(name, "Preview of page 1 of 3");
}

#[test]
fn a_picture_is_offered_only_the_scales_of_one_page() {
    let mut window = open_with(titled(&long_track(2000.0)), "en-GB", smallest(1.0));
    window.pick("export-format", "export-svg-name");
    let scales = window.options("export-scale");
    assert_eq!(scales.first().map(String::as_str), Some("1:15"));
    assert!(
        scales.iter().all(|scale| !scale.contains("pages")),
        "{scales:?}"
    );
}
#[test]
fn the_size_of_a_picture_is_chosen_in_pixels() {
    let mut window = open_with(titled(&parts::mixed_track()), "en-GB", smallest(1.0));
    let label = window.text("export-picture-size");
    let field = window
        .harness
        .query_by_role_and_label(Role::ComboBox, &label);
    assert!(field.is_none(), "a PDF has no pixels");
    window.pick("export-format", "export-png-name");
    let sizes = window.options("export-picture-size");
    let expected = ["2,480 × 3,508", "1,240 × 1,754", "794 × 1,123"];
    assert_eq!(sizes, expected.map(|size| format!("{size} pixels")));
    window.pick_text(&label, &format!("{} pixels", expected[1]));
    window.choose_file();
    window.answer_with("png", "/plans/Plan.png");
    let expected = "png into Plan.png with the title 'Harbour', 1240 pixels wide";
    assert_eq!(window.files.requests(), [expected]);
}

#[test]
fn a_plan_larger_than_the_paper_is_not_written() {
    let corners = [(-6e6, -6e6), (0.0, 0.0), (6e6, 6e6)];
    let mut window = open_with(titled(&straights(&corners)), "en-GB", smallest(1.0));
    let text = window.text("export-no-fit");
    window.harness.get_by_value(&text);
    window.choose_file();
    assert!(window.has_dialog());
    window
        .files
        .change(|content| assert_eq!(content.questions.len(), 0));
}

#[test]
fn the_preview_says_what_the_plan_shows() {
    let window = open_with(titled(&parts::mixed_track()), "en-GB", smallest(1.0));
    let (name, description) = window.preview();
    assert_eq!(name, "Preview of page 1 of 1");
    let expected = "Track plan, 900\u{a0}mm by 300\u{a0}mm, with 6 pieces of track";
    assert_eq!(description, expected);
}

/// `project` with a text that runs upwards and `notes` notes.
fn annotated(project: &ProjectState, notes: u32) -> ProjectState {
    let mut editor = Editor::new((*project.project).clone());
    let text = DrawingShape::Text(Label {
        start: Pose::new((250.0, -80.0).into(), Angle::QUARTER_TURN),
        text_size: Length::from_millimetres(30.0),
        text: "Harbour".to_owned(),
    });
    let notes = (0..notes).map(|number| {
        DrawingShape::Note(Note {
            at: (f64::from(number), 100.0).into(),
            text: format!("Part {number}"),
            link: None,
            files: Vec::new(),
        })
    });
    for shape in std::iter::once(text).chain(notes) {
        let layer = ObjectId::FIRST;
        editor.execute(Edit::Annotate { shape, layer }).unwrap();
    }
    ProjectState {
        project: Arc::new(editor.project().clone()),
        ..ProjectState::default()
    }
}

#[test]
fn only_a_format_with_several_pages_has_the_notes() {
    let project = annotated(&titled(&parts::mixed_track()), 80);
    let mut window = open_with(project, "en-GB", smallest(1.0));
    let (name, description) = window.preview();
    assert!(
        name.starts_with("Preview of page 1 of ") && !name.ends_with("of 1"),
        "{name}"
    );
    assert!(
        description.ends_with("Texts on the plan: Harbour"),
        "{description}"
    );
    window.pick("export-format", "export-svg-name");
    assert_eq!(window.preview().0, "Preview of page 1 of 1");
}

#[test]
fn every_page_of_a_long_list_can_be_seen() {
    let mut window = open_with(titled(&parts::many_articles(80)), "en-GB", smallest(1.0));
    window.pick("export-what", "export-parts-list");
    assert_eq!(window.preview().0, "Preview of page 1 of 4");
    let field = window.text("export-shown-page");
    window.pick_text(&field, "2 of 4");
    assert_eq!(window.preview().0, "Preview of page 2 of 4");
    window.pick("export-orientation", "export-landscape");
    assert_eq!(window.preview().0, "Preview of page 2 of 7");
    window.pick_text(&field, "7 of 7");
    assert_eq!(window.preview().0, "Preview of page 7 of 7");
    window.pick("export-orientation", "export-portrait");
    assert_eq!(window.preview().0, "Preview of page 4 of 4");
}

#[test]
fn the_dialog_fits_the_smallest_window_at_every_scale() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let size = smallest(scale.factor());
            let mut window = open_with(ProjectState::default(), language, size);
            let case = format!("{language} at {} %", scale.percent());
            for _ in 0..9 {
                let surface = window.harness.ctx.content_rect();
                let dialog = window.harness.get_by_role(Role::Dialog).rect();
                assert!(
                    surface.expand(1.0).contains_rect(dialog),
                    "{case}: {dialog:?} in {surface:?}"
                );
                window.dialog_fits(&case);
                window.press(Modifiers::NONE, Key::Tab);
            }
        }
    }
}

#[test]
fn a_format_without_pages_has_a_hint_in_place_of_the_preview() {
    let mut window = open("en-GB");
    window.pick("export-what", "export-parts-list");
    window.pick("export-format", "export-csv-name");
    let text = window.text("export-no-preview");
    window.harness.get_by_value(&text);
}

#[test]
fn a_format_for_track_says_what_the_project_loses() {
    let project = annotated(&titled(&parts::mixed_track()), 1);
    let mut window = open_with(project, "en-GB", smallest(1.0));
    window.pick("export-format", "export-omrif-name");
    let language = window.text("export-language");
    let field = window
        .harness
        .query_by_role_and_label(Role::ComboBox, &language);
    assert!(field.is_none(), "the file holds no words of the program");
    for text in [
        "This file cannot hold everything. It lacks:",
        "The articles of 4 pieces; their maker and number remain as a name",
        "The name and the settings of the Project",
        "2 drawings, texts and notes",
    ] {
        window.harness.get_by_value(text);
    }
    let layers = window.harness.query_by_value("The division into 1 layers");
    assert!(layers.is_none(), "one layer says nothing");
    window.choose_file();
    window.answer_with("omrif", "/plans/Harbour.omrif");
    assert_eq!(
        window.files.requests(),
        ["omrif into Harbour.omrif in en-GB"]
    );
}

#[test]
fn escape_exports_nothing() {
    let mut window = open("en-GB");
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    assert_eq!(window.files.requests(), [""; 0]);
}

#[test]
fn only_a_complete_project_can_be_exported() {
    let read_only = ProjectState {
        access: ProjectAccess::ReadOnly(Vec::new()),
        ..ProjectState::default()
    };
    for (project, exporters, expected) in [
        (ProjectState::default(), exporters(), true),
        (ProjectState::default(), Exporters::default(), false),
        (read_only, exporters(), false),
    ] {
        let mut window = Start {
            project,
            exporters,
            ..Start::default()
        }
        .open();
        let (menu, command) = (window.text("menu-file"), window.text("command-export"));
        assert_eq!(window.is_item_enabled(&menu, &command), expected);
    }
}

/// The window after the exports into `files`.
fn after_exports(files: &[&str]) -> Window {
    let mut window = Start::default().open();
    window.files.change(|content| {
        let done = files.iter().map(|file| (*file).to_owned());
        content.messages.extend(done.map(ProjectMessage::Exported));
    });
    window.harness.run_steps(3);
    window
}

#[test]
fn every_finished_export_is_told_without_a_dialog() {
    let mut window = after_exports(&["Parts.csv", "Plan.pdf"]);
    assert!(!window.has_dialog());
    window.harness.get_by_value("Parts.csv is exported.");
    assert!(
        window
            .harness
            .query_by_value("Plan.pdf is exported.")
            .is_none()
    );
    window.harness.get_by_label("Close").click();
    window.harness.run_steps(3);
    window.harness.get_by_value("Plan.pdf is exported.");
}

#[test]
fn f6_reaches_the_toast_and_escape_closes_it() {
    let mut window = after_exports(&["Parts.csv"]);
    let mut seen = Vec::new();
    for _ in 0..4 {
        window.press(Modifiers::NONE, Key::F6);
        seen.extend(window.focused());
    }
    assert_eq!(seen, ["Objects", "Inspector", "Close", "Track plan"]);
    window.press(Modifiers::SHIFT, Key::F6);
    window.press(Modifiers::NONE, Key::Escape);
    let toast = window.harness.query_by_value("Parts.csv is exported.");
    assert!(toast.is_none());
}

#[test]
fn a_failed_export_says_why() {
    let mut window = Start::default().open();
    window.files.change(|content| {
        let file = "Parts.csv".to_owned();
        let message = ProjectNotice::NotExported(file, SaveProblem::Denied).into();
        content.messages.push_back(message);
    });
    window.harness.run_steps(3);
    let text = "Parts.csv or its folder is protected. \
        Export into another folder or under another name.";
    window.harness.get_by_value(text);
}

#[cfg(windows)]
#[test]
fn the_dialog_looks_as_designed() {
    let size = Vec2::new(1100.0, 720.0);
    let mut window = open_with(titled(&annotated(&parts::mixed_track(), 2)), "en-GB", size);
    draw_alone(|| window.harness.snapshot("export-dialog"));
    window.pick("export-what", "export-parts-list");
    draw_alone(|| window.harness.snapshot("export-dialog-parts"));
    window.pick("export-what", "export-track-plan");
    window.pick("export-format", "export-omrif-name");
    draw_alone(|| window.harness.snapshot("export-dialog-losses"));
}

#[cfg(windows)]
#[test]
fn the_warning_of_formulas_looks_as_designed() {
    let project = with_title(&ProjectState::default(), "=1+1 =HYPERLINK(1)");
    let mut window = open_with(project, "de-DE", smallest(1.0));
    window.pick("export-what", "export-parts-list");
    window.pick("export-format", "export-csv-name");
    draw_alone(|| window.harness.snapshot("export-dialog-formulas"));
}

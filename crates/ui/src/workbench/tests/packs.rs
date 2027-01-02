// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Installing and removing themes and languages.

mod theme_report;

use std::collections::BTreeMap;
use std::path::PathBuf;

use eframe::egui::FontId;
use spwk_l10n::api::LanguageFinding;
use spwk_l10n::api::MessagePlace;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FilePurpose;

use super::*;
use crate::language_fonts::LanguageFonts;
use crate::pack_desk::CheckedPack;
use crate::pack_desk::InstalledPack;
use crate::pack_desk::LanguageFont;
use crate::pack_desk::LoadedPacks;
use crate::pack_desk::PackAnswer;
use crate::pack_desk::PackDesk;
use crate::pack_desk::PackFinding;
use crate::pack_desk::PackKind;
use crate::pack_desk::PackRequest;
use crate::pack_desk::PackState;

/// A desk that notes what it is asked and answers what the test tells it.
#[derive(Clone, Debug, Default)]
pub(super) struct Packs(Rc<RefCell<Content>>);

#[derive(Debug, Default)]
struct Content {
    installed: Vec<InstalledPack>,
    /// What can be chosen after the packs were read; the bundled ones if the test says nothing.
    loaded: Option<LoadedPacks>,
    requests: Vec<PackRequest>,
    answer: Option<PackAnswer>,
}

#[derive(Debug)]
struct FakeDesk {
    packs: Packs,
    /// What the window borrows.
    shown: Vec<InstalledPack>,
}

impl Packs {
    pub(super) fn desk(&self) -> Box<dyn PackDesk> {
        Box::new(FakeDesk {
            packs: self.clone(),
            shown: Vec::new(),
        })
    }
}

impl PackDesk for FakeDesk {
    fn installed(&self) -> &[InstalledPack] {
        &self.shown
    }

    fn ask(&mut self, request: PackRequest) {
        let mut content = self.packs.0.borrow_mut();
        if matches!(
            request,
            PackRequest::Reload | PackRequest::Install | PackRequest::Remove(..)
        ) {
            let loaded = content
                .loaded
                .clone()
                .unwrap_or_else(|| bundled(Vec::new()));
            content.answer = Some(PackAnswer::Loaded(Box::new(loaded)));
            self.shown.clone_from(&content.installed);
        }
        content.requests.push(request);
    }

    fn take_answer(&mut self) -> Option<PackAnswer> {
        self.packs.0.borrow_mut().answer.take()
    }
}

/// What ships with the program, and these languages.
fn bundled(languages: Vec<Pack>) -> LoadedPacks {
    let dark = spwk_theme::api::default_theme().unwrap();
    let themes = spwk_theme::api::bundled_themes(&dark).unwrap();
    LoadedPacks {
        themes: (dark, themes),
        languages: Languages::with_user_packs(languages).unwrap(),
        fonts: Vec::new(),
    }
}

fn pack(kind: PackKind, id: &str, version: &str) -> InstalledPack {
    InstalledPack {
        kind,
        id: id.to_owned(),
        names: BTreeMap::from([("en-GB".to_owned(), format!("My {id}"))]),
        version: version.to_owned(),
        state: PackState::Used,
    }
}

/// Austrian German, which only says "Aus" for the command that ends the program.
fn austrian() -> Pack {
    let manifest = "tag = \"de-AT\"\nnative-name = \"Österreichisch\"\n\
                    english-name = \"Austrian\"\nfallback = [\"de-DE\"]\nversion = \"1\"\n\
                    licence = \"MIT\"\n[formats]\ndecimal-separator = \",\"\n\
                    group-separator = \" \"\ndate = \"dd.MM.yyyy\"\n";
    let catalogue = CatalogueFile {
        name: "a.ftl",
        text: "command-quit = Aus\n",
    };
    let source = PackSource {
        manifest,
        catalogue: &[catalogue],
    };
    Pack::parse(&source).unwrap()
}

fn open(start: Start, installed: Vec<InstalledPack>) -> Window {
    let mut window = start.open();
    window.packs.0.borrow_mut().installed = installed;
    window.list_packs();
    window
}

impl Window {
    fn list_packs(&mut self) {
        let (menu, command) = (self.text("menu-file"), self.text("command-packs"));
        self.go_to_item(&menu, &command);
        self.press(Modifiers::NONE, Key::Enter);
        self.harness.run_steps(3);
        assert!(self.has_dialog());
    }

    fn activate(&mut self, id: &'static str) {
        let label = self.text(id);
        self.tab_to(&label);
        self.press(Modifiers::NONE, Key::Enter);
        self.harness.run_steps(3);
    }

    fn pack_requests(&self) -> Vec<PackRequest> {
        self.packs.0.borrow().requests.clone()
    }

    /// Chooses the file of a pack, which the desk then describes as `checked`.
    fn choose_pack(&mut self, checked: CheckedPack) {
        let file = FileLocation::new(PathBuf::from("/packs/night.zip"));
        self.files
            .change(|content| content.answer = FileAnswer::Chosen(file));
        self.activate("packs-install");
        self.packs.0.borrow_mut().answer = Some(PackAnswer::Checked(checked));
        self.harness.run_steps(3);
    }

    fn reads(&self, text: &str) -> bool {
        self.harness.query_all_by_label_contains(text).count() > 0
    }
}

#[test]
fn the_keyboard_alone_installs_a_pack_after_both_versions_are_shown() {
    let old = pack(PackKind::Theme, "night", "1.0.0");
    let mut window = open(Start::default(), vec![old]);
    window.choose_pack(CheckedPack {
        pack: Some(pack(PackKind::Theme, "night", "1.1.0")),
        replaces: Some("1.0.0".to_owned()),
        findings: Vec::new(),
    });
    window.files.change(|content| {
        let question = content.questions.last().unwrap();
        let is_right = matches!(&question.purpose, FilePurpose::Open(kind)
            if kind.extensions == ["zip", "toml"]);
        assert!(is_right, "{question:?}");
    });
    assert!(window.reads("Version 1.1.0 takes the place of version 1.0.0"));
    window.activate("pack-replace");
    let requests = window.pack_requests();
    assert!(
        matches!(
            requests.as_slice(),
            [
                PackRequest::Reload,
                PackRequest::Check(_),
                PackRequest::Install
            ]
        ),
        "{requests:?}"
    );
    assert!(window.has_dialog(), "the list is there again");
}

#[test]
fn a_pack_with_errors_can_only_be_put_away() {
    let mut window = open(Start::default(), Vec::new());
    let cause = "one of its files is no text in UTF-8";
    window.choose_pack(CheckedPack {
        pack: None,
        replaces: None,
        findings: vec![PackFinding::Unreadable(cause.to_owned())],
    });
    assert!(window.reads(cause));
    for id in ["pack-install", "pack-replace"] {
        let label = window.text(id);
        assert!(window.harness.query_by_label(&label).is_none(), "{label}");
    }
}

#[test]
fn a_finding_names_its_file_and_line() {
    let mut window = open(Start::default(), Vec::new());
    let finding = LanguageFinding::UnknownVariable {
        name: "count".to_owned(),
        message: "pack-place".to_owned(),
        place: MessagePlace {
            file: "packs.ftl".to_owned(),
            line: 12,
        },
    };
    window.choose_pack(CheckedPack {
        pack: Some(pack(PackKind::Language, "fr-FR", "1")),
        replaces: None,
        findings: vec![PackFinding::Language(finding)],
    });
    assert!(window.reads("packs.ftl, line 12"));
    assert!(window.reads("The message pack-place uses count"));
}

#[test]
fn a_new_translation_is_shown_without_a_restart() {
    let start = Start {
        preferences: in_language("de-AT"),
        user_packs: vec![austrian()],
        ..Start::default()
    };
    let mut window = open(start, vec![pack(PackKind::Language, "de-AT", "1")]);
    // The desk no longer knows the language, so the window falls back to its neighbour.
    window.activate("packs-reload");
    assert_eq!(window.text("command-quit"), "Beenden");
    let language = window.harness.state().preferences.language.clone();
    assert_eq!(language.as_deref(), Some("de-DE"));

    window.packs.0.borrow_mut().loaded = Some(bundled(vec![austrian()]));
    window.activate("packs-reload");
    let languages = &window.harness.state().languages;
    let mut tags = languages.iter().map(spwk_l10n::api::Language::tag);
    assert!(tags.any(|tag| tag == "de-AT"));
    let last = window.files.requests().pop();
    assert_eq!(last.as_deref(), Some("3 languages"));
}

#[test]
fn removing_the_active_theme_asks_and_returns_to_a_bundled_one() {
    use spwk_ports_platform::api::ProfileChoice;
    let start = Start {
        preferences: Preferences {
            look: LookPreferences {
                theme_mode: ProfileChoice::DarkContrast,
                ..always("own")
            },
            ..Preferences::default()
        },
        user_themes: vec![personal_themes::user_theme("surface.window = \"#010203\"")],
        ..Start::default()
    };
    let mut window = start.open();
    let id = "own".to_owned();
    let loaded = bundled(Vec::new());
    window.packs.0.borrow_mut().installed = vec![pack(PackKind::Theme, &id, "1")];
    window.list_packs();
    window.packs.0.borrow_mut().loaded = Some(loaded);
    window.activate("packs-remove");
    assert!(window.reads("My own"));
    assert_eq!(window.pack_requests().len(), 1);
    window.activate("pack-remove");
    let removed = PackRequest::Remove(PackKind::Theme, id);
    assert_eq!(window.pack_requests().last(), Some(&removed));
    let look = &window.harness.state().preferences.look;
    assert_eq!(look.theme, None);
    assert_eq!(look.theme_mode, ProfileChoice::AsProfile);
}

#[test]
fn a_template_goes_into_a_new_folder() {
    let mut window = open(Start::default(), Vec::new());
    let folder = FileLocation::new(PathBuf::from("/packs/mine"));
    let place = folder.clone();
    window
        .files
        .change(|content| content.answer = FileAnswer::Chosen(place));
    window.activate("packs-theme-template");
    window.files.change(|content| {
        let question = content.questions.last().unwrap();
        let is_folder = matches!(question.purpose, FilePurpose::NewFolder { .. });
        assert!(is_folder, "{question:?}");
    });
    let asked = PackRequest::WriteTemplate(PackKind::Theme, folder);
    assert_eq!(window.pack_requests().last(), Some(&asked));
}

#[test]
fn a_failure_is_told_and_leads_back_to_the_list() {
    let mut window = open(Start::default(), Vec::new());
    window.packs.0.borrow_mut().loaded = None;
    window.activate("packs-reload");
    let file = FileLocation::new(PathBuf::from("/packs/none.zip"));
    window
        .files
        .change(|content| content.answer = FileAnswer::Chosen(file));
    window.activate("packs-install");
    let cause = "the archive is damaged";
    window.packs.0.borrow_mut().answer = Some(PackAnswer::Failed(cause.to_owned()));
    window.harness.run_steps(3);
    assert!(window.reads(cause));
    window.activate("dialog-close");
    assert!(window.reads(&window.text("packs-empty")));
}

#[test]
fn everything_fits_into_the_smallest_window_in_both_languages() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let mut refused = pack(PackKind::Theme, "broken", "");
            refused.state =
                PackState::Refused("profile.theme.toml:4: `darkish` is no mode".to_owned());
            let start = Start {
                preferences: Preferences {
                    scale,
                    ..in_language(language)
                },
                size: smallest(1.0),
                ..Start::default()
            };
            let mut window = open(start, vec![refused]);
            assert_fits(&window, &format!("{language} {scale:?}"));
            window.choose_pack(CheckedPack {
                pack: Some(pack(PackKind::Theme, "night", "1.1.0")),
                replaces: Some("1.0.0".to_owned()),
                findings: vec![PackFinding::Unreadable("a cause".to_owned())],
            });
            assert_fits(&window, &format!("{language} {scale:?}"));
        }
    }
}

/// Compares both dialogs with reference images, as the tests of `ui-kit` do.
#[cfg(windows)]
#[test]
fn the_dialogs_look() {
    let mut refused = pack(PackKind::Theme, "broken", "");
    refused.state = PackState::Refused("profile.theme.toml:4: `darkish` is no mode".to_owned());
    let start = Start {
        preferences: in_language("de-DE"),
        size: Vec2::new(800.0, 640.0),
        ..Start::default()
    };
    let packs = vec![refused, pack(PackKind::Theme, "night", "1.0.0")];
    let mut window = open(start, packs);
    draw_alone(|| window.harness.snapshot("packs"));
}

#[cfg(windows)]
#[test]
fn the_report_looks() {
    let start = Start {
        size: Vec2::new(800.0, 640.0),
        ..Start::default()
    };
    let mut window = open(start, Vec::new());
    let place = |line| MessagePlace {
        file: "packs.ftl".to_owned(),
        line,
    };
    let findings = [
        LanguageFinding::UnknownVariable {
            name: "count".to_owned(),
            message: "pack-place".to_owned(),
            place: place(12),
        },
        LanguageFinding::Obsolete {
            message: "old".to_owned(),
            place: place(40),
        },
    ];
    window.choose_pack(CheckedPack {
        pack: Some(pack(PackKind::Language, "fr-FR", "1.1.0")),
        replaces: Some("1.0.0".to_owned()),
        findings: findings.map(PackFinding::Language).to_vec(),
    });
    draw_alone(|| window.harness.snapshot("pack-report"));
}

/// A language that names a font.
fn language_with_font(tag: &str, fallback: &str) -> Pack {
    let manifest = format!(
        "tag = \"{tag}\"\nnative-name = \"{tag}\"\nenglish-name = \"{tag}\"\n\
         fallback = [{fallback}]\nversion = \"1\"\nlicence = \"MIT\"\n[formats]\n\
         decimal-separator = \",\"\ngroup-separator = \" \"\ndate = \"dd.MM.yyyy\"\n\
         [font]\nsystem = \"Any\"\n"
    );
    let source = PackSource {
        manifest: &manifest,
        catalogue: &[],
    };
    Pack::parse(&source).unwrap()
}

fn font(language: &str) -> LanguageFont {
    let content = include_bytes!("../../../../theme/fonts/NotoSansMono-Regular.ttf");
    LanguageFont {
        language: language.to_owned(),
        content: content.to_vec(),
        index: 0,
    }
}

#[test]
fn the_font_of_a_language_is_used_from_the_start() {
    // Only the monospaced font has box drawings.
    const LETTER: char = '┼';
    let start = Start {
        user_packs: vec![language_with_font("ka-GE", "")],
        ..Start::default()
    };
    let mut window = start.open();
    let has_letter = |window: &Window| {
        let sans = FontId::proportional(14.0);
        let context = &window.harness.ctx;
        context.fonts_mut(|fonts| fonts.has_glyph(&sans, LETTER))
    };
    assert!(!has_letter(&window));
    let loaded = LoadedPacks {
        fonts: vec![font("ka-GE")],
        ..bundled(Vec::new())
    };
    window.packs.0.borrow_mut().answer = Some(PackAnswer::Loaded(Box::new(loaded)));
    window.harness.run_steps(3);
    assert!(has_letter(&window));
}

#[test]
fn the_present_language_and_its_fallbacks_come_first_with_their_fonts() {
    let packs = vec![
        language_with_font("ka-GE", ""),
        language_with_font("hy-AM", "\"el-GR\""),
        language_with_font("el-GR", ""),
    ];
    let languages = Languages::with_user_packs(packs).unwrap();
    let fonts = LanguageFonts::new(vec![font("ka-GE"), font("el-GR"), font("hy-AM")]);
    assert_eq!(fonts.tags(&languages, "hy-AM"), ["hy-AM", "el-GR", "ka-GE"]);
    assert_eq!(fonts.tags(&languages, "en-GB"), ["ka-GE", "el-GR", "hy-AM"]);
}

#[test]
fn the_gallery_tries_a_theme_and_a_scale_until_it_closes() {
    let start = Start {
        size: Vec2::new(1200.0, 800.0),
        ..Start::default()
    };
    let mut window = open(start, Vec::new());
    window.activate("gallery-open");
    let pages = window.text("gallery-pages");
    assert!(window.harness.query_by_label(&pages).is_some());

    window.pick_text("Theme", "Light");
    assert!(window.harness.state().kit.theme().is_light());
    window.pick_text("Scale", "150\u{a0}%");
    window.harness.run_steps(3);
    assert_eq!(window.harness.ctx.zoom_factor().to_string(), "1.5");

    window.press(Modifiers::NONE, Key::Escape);
    window.harness.run_steps(3);
    assert!(!window.harness.state().kit.theme().is_light());
    assert_eq!(window.harness.ctx.zoom_factor().to_string(), "1");
    for saved in window.saved.borrow().iter() {
        assert_eq!(saved.look, LookPreferences::default());
        assert_eq!(saved.scale, Preferences::default().scale);
    }
    let packs = window.text("packs-install");
    assert!(window.harness.query_by_label(&packs).is_some());
}

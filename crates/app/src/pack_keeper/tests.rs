// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::fs;
use std::io::Cursor;
use std::io::Write;
use std::sync::Arc;

use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_testkit::api::TestFolder;
use spwk_theme::api::ColourToken;
use spwk_ui::api::CheckedPack;
use spwk_ui::api::LoadedPacks;
use spwk_ui::api::PackFinding;
use spwk_ui::api::PackKind;
use spwk_ui::api::PackState;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

use super::*;

mod targets;

const THEME: &str = r##"schema = 2
id = "night"
name = "Night"
accent = "#008478"
[extensions."org.spurwerk.spurwerk"]
version = 1
[extensions."org.spurwerk.spurwerk".data]
version = "1.0.0"
mode = "dark"
"##;
const LANGUAGE: &str = "tag = \"de-AT\"\nnative-name = \"Österreichisch\"\n\
                        english-name = \"Austrian German\"\nfallback = [\"de-DE\"]\n\
                        version = \"2.0.0\"\nlicence = \"GPL-3.0-or-later\"\n[formats]\n\
                        decimal-separator = \",\"\ngroup-separator = \" \"\ndate = \"dd.MM.yyyy\"\n";

const FONTS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../theme/fonts");

struct Desk {
    folder: TestFolder,
    keeper: PackKeeper,
}

impl Desk {
    fn new() -> Self {
        let folder = TestFolder::new();
        for kind in ["themes", "languages"] {
            fs::create_dir(folder.path().join(kind)).unwrap();
        }
        let dark = spwk_theme::api::default_theme().unwrap();
        let bundled = spwk_theme::api::bundled_themes(&dark).unwrap();
        let keeper = PackKeeper::start(PackPlaces {
            themes: Some(folder.location("themes")),
            languages: Some(folder.location("languages")),
            fonts: vec![FileLocation::new(FONTS.into())],
            bundled: Arc::new((dark, bundled)),
        });
        Self { folder, keeper }
    }

    fn ask(&mut self, request: PackRequest) -> PackAnswer {
        self.keeper.ask(request);
        loop {
            if let Some(answer) = self.keeper.take_answer() {
                assert!(self.keeper.take_answer().is_none());
                return answer;
            }
            thread::yield_now();
        }
    }

    fn check(&mut self, file: &str) -> CheckedPack {
        let file = self.folder.location(file);
        let answer = self.ask(PackRequest::Check(file));
        let PackAnswer::Checked(checked) = answer else {
            panic!("{answer:?}");
        };
        checked
    }

    fn load(&mut self, request: PackRequest) -> LoadedPacks {
        let answer = self.ask(request);
        let PackAnswer::Loaded(loaded) = answer else {
            panic!("{answer:?}");
        };
        *loaded
    }

    fn zip<T: AsRef<[u8]>>(&self, name: &str, files: &[(&str, T)]) {
        let mut writer = ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in files {
            let options = SimpleFileOptions::default();
            writer.start_file(*name, options).unwrap();
            writer.write_all(text.as_ref()).unwrap();
        }
        let archive = writer.finish().unwrap().into_inner();
        fs::write(self.folder.path().join(name), archive).unwrap();
    }
}

fn theme_ids(loaded: &LoadedPacks) -> Vec<&str> {
    let (_, others) = &loaded.themes;
    let ids = others.iter().map(spwk_theme::api::InstalledTheme::id);
    ids.collect()
}

#[test]
fn a_theme_with_one_colour_installs_from_a_zip_file_and_inherits_the_rest() {
    let mut desk = Desk::new();
    let night = format!(
        r##"{THEME}[extensions."org.spurwerk.spurwerk".data.tokens.surface]
window = "#000000"
"##
    );
    desk.zip("night.zip", &[("night/profile.theme.toml", night)]);
    let checked = desk.check("night.zip");
    assert_eq!(checked.findings, []);
    assert_eq!(checked.replaces, None);
    assert_eq!(checked.pack.unwrap().name("de-DE"), "Night");

    let loaded = desk.load(PackRequest::Install);
    let (dark, others) = &loaded.themes;
    let night = others.iter().find(|theme| theme.id() == "night").unwrap();
    let colour = |theme: &spwk_theme::api::InstalledTheme, token| theme.theme().colour(token);
    let (window, text) = (ColourToken::SurfaceWindow, ColourToken::TextPrimary);
    assert_ne!(colour(night, window), colour(dark, window));
    assert_eq!(colour(night, text), colour(dark, text));
    assert_eq!(desk.keeper.installed().len(), 1);

    // Nothing is left to install twice.
    let again = desk.ask(PackRequest::Install);
    assert!(matches!(again, PackAnswer::Failed(_)), "{again:?}");
}

#[test]
fn an_update_names_both_versions_and_removing_leaves_the_bundled_themes() {
    let mut desk = Desk::new();
    desk.zip("1.zip", &[("profile.theme.toml", THEME)]);
    desk.zip(
        "2.zip",
        &[("profile.theme.toml", &THEME.replace("1.0.0", "1.1.0"))],
    );
    desk.check("1.zip");
    desk.load(PackRequest::Install);
    let checked = desk.check("2.zip");
    assert_eq!(checked.replaces.as_deref(), Some("1.0.0"));
    assert_eq!(checked.pack.unwrap().version, "1.1.0");
    desk.load(PackRequest::Install);
    assert_eq!(desk.keeper.installed()[0].version, "1.1.0");

    let loaded = desk.load(PackRequest::Remove(PackKind::Theme, "night".to_owned()));
    assert!(!theme_ids(&loaded).contains(&"night"));
    assert_eq!(desk.keeper.installed(), []);
}

#[test]
fn a_language_installs_from_a_folder_and_falls_back() {
    let mut desk = Desk::new();
    let source = desk.folder.path().join("source");
    fs::create_dir(&source).unwrap();
    fs::write(source.join("language.toml"), LANGUAGE).unwrap();
    fs::write(source.join("texts.ftl"), "command-quit = Aus\n").unwrap();
    let checked = desk.check("source/language.toml");
    assert_eq!(checked.findings, []);
    let loaded = desk.load(PackRequest::Install);
    let text = |tag, id| {
        let translator = Translator::new(&loaded.languages, tag).unwrap();
        translator.text(id).into_owned()
    };
    let (quit, guide) = (
        MessageId::new("command-quit"),
        MessageId::new("command-guide"),
    );
    assert_eq!(text("de-AT", quit), "Aus");
    assert_eq!(text("de-AT", guide), text("de-DE", guide));
}

#[test]
fn the_profile_is_the_only_toml_document_in_a_theme() {
    let mut desk = Desk::new();
    desk.zip(
        "ambiguous.zip",
        &[("profile.theme.toml", THEME), ("more.toml", THEME)],
    );
    let result = desk.check("ambiguous.zip");
    assert!(result.pack.is_none());
    assert!(matches!(
        result.findings.as_slice(),
        [PackFinding::Unreadable(_)]
    ));
    assert!(matches!(
        desk.ask(PackRequest::Install),
        PackAnswer::Failed(_)
    ));
}

#[test]
fn mixed_case_ids_keep_their_spelling_and_report_collisions_before_installation() {
    let mut desk = Desk::new();
    for id in ["Night_1.2", "night_1.2", "NUL"] {
        let profile = THEME.replace("night", id);
        desk.zip("profile.zip", &[("profile.theme.toml", profile)]);
        let result = desk.check("profile.zip");
        if id == "Night_1.2" {
            assert!(result.findings.is_empty(), "{:?}", result.findings);
            let loaded = desk.load(PackRequest::Install);
            assert!(theme_ids(&loaded).contains(&id));
        } else {
            assert!(result.pack.is_none(), "{id}");
            assert!(!result.findings.is_empty(), "{id}");
        }
    }
}

#[test]
fn a_faulty_pack_is_told_and_not_installed() {
    let mut desk = Desk::new();
    let typo = format!(
        r##"{THEME}[extensions."org.spurwerk.spurwerk".data.tokens.surface]
windos = "#000000"
"##
    );
    desk.zip("typo.zip", &[("profile.theme.toml", typo)]);
    let checked = desk.check("typo.zip");
    assert_eq!(checked.pack, None);
    let [PackFinding::Theme(finding)] = checked.findings.as_slice() else {
        panic!("{:?}", checked.findings);
    };
    let spwk_theme::api::ThemeFinding::Refused(error) = finding else {
        panic!("{finding:?}");
    };
    assert_eq!(
        error.to_string(),
        "profile.theme.toml:11: there is no token `surface.windos`"
    );
    let installed = desk.ask(PackRequest::Install);
    assert!(matches!(installed, PackAnswer::Failed(_)), "{installed:?}");
}

#[test]
fn files_that_are_no_pack_are_refused() {
    let mut desk = Desk::new();
    desk.zip("other.zip", &[("readme.txt", "")]);
    fs::write(desk.folder.path().join("other.toml"), "").unwrap();
    for file in ["other.zip", "other.toml", "missing.zip"] {
        let answer = desk.ask(PackRequest::Check(desk.folder.location(file)));
        assert!(
            matches!(answer, PackAnswer::Failed(_)),
            "{file}: {answer:?}"
        );
    }
}

#[test]
fn a_faulty_edit_keeps_the_last_good_state_and_says_why() {
    let mut desk = Desk::new();
    desk.zip("night.zip", &[("profile.theme.toml", THEME)]);
    desk.check("night.zip");
    desk.load(PackRequest::Install);
    let manifest = desk.folder.path().join("themes/night/profile.theme.toml");
    fs::write(manifest, THEME.replace("dark", "darkish")).unwrap();
    let is_outdated = |state: &PackState| match state {
        PackState::Outdated(cause) => cause.starts_with("profile.theme.toml:"),
        PackState::Used | PackState::Refused(_) => false,
    };
    for _ in 0..2 {
        let loaded = desk.load(PackRequest::Reload);
        assert!(theme_ids(&loaded).contains(&"night"));
        let [pack] = desk.keeper.installed() else {
            panic!("{:?}", desk.keeper.installed());
        };
        assert_eq!((&*pack.id, &*pack.version), ("night", "1.0.0"));
        assert!(is_outdated(&pack.state), "{:?}", pack.state);
    }

    // A program that starts now has nothing to stay with.
    let places = desk.keeper.places.clone();
    desk.keeper = PackKeeper::start(places);
    let loaded = desk.load(PackRequest::Reload);
    assert!(!theme_ids(&loaded).contains(&"night"));
    let state = &desk.keeper.installed()[0].state;
    assert!(matches!(state, PackState::Refused(_)), "{state:?}");
}

#[test]
fn a_theme_stays_when_its_base_theme_is_spoilt() {
    let mut desk = Desk::new();
    let day = THEME
        .replace("night", "day")
        .replace("mode =", "base = \"night\"\nmode =");
    desk.zip("night.zip", &[("profile.theme.toml", THEME)]);
    desk.zip("day.zip", &[("profile.theme.toml", &day)]);
    for file in ["night.zip", "day.zip"] {
        let checked = desk.check(file);
        assert!(checked.pack.is_some(), "{:?}", checked.findings);
        desk.load(PackRequest::Install);
    }
    let manifest = desk.folder.path().join("themes/night/profile.theme.toml");
    fs::write(manifest, "").unwrap();
    let loaded = desk.load(PackRequest::Reload);
    let ids = theme_ids(&loaded);
    assert!(ids.contains(&"night") && ids.contains(&"day"), "{ids:?}");
}

#[test]
fn templates_go_into_a_new_folder_and_can_be_looked_through() {
    let mut desk = Desk::new();
    for (kind, manifest) in [
        (PackKind::Theme, "profile.theme.toml"),
        (PackKind::Language, "language.toml"),
    ] {
        let place = desk.folder.location("mine");
        let request = PackRequest::WriteTemplate(kind, place.clone());
        assert!(
            matches!(desk.ask(request.clone()), PackAnswer::TemplateWritten(name) if name == "mine")
        );
        assert!(matches!(desk.ask(request), PackAnswer::Failed(_)));
        let checked = desk.check(&format!("mine/{manifest}"));
        assert!(checked.pack.is_some(), "{:?}", checked.findings);
        fs::remove_dir_all(place.as_path()).unwrap();
    }
}

#[test]
fn a_language_brings_a_font_or_names_one_of_the_system() {
    let mut desk = Desk::new();
    let font = fs::read(format!("{FONTS}/NotoSansMono-Regular.ttf")).unwrap();
    let own = format!("{LANGUAGE}[font]\nfile = \"a.ttf\"\nlicence-file = \"OFL.txt\"\n");
    let files = [
        ("language.toml", own.as_bytes()),
        ("OFL.txt", b"Take it."),
        ("a.ttf", &font),
    ];
    desk.zip("own.zip", &files);
    let checked = desk.check("own.zip");
    assert_eq!(checked.findings, []);
    let loaded = desk.load(PackRequest::Install);
    let [found] = loaded.fonts.as_slice() else {
        panic!("{:?}", loaded.fonts.len());
    };
    assert_eq!(found.language, "de-AT");
    assert!(found.content == font);

    // Without its licence or with a font that cannot be drawn with, it is refused.
    desk.zip("no-licence.zip", &[files[0], files[2]]);
    desk.zip("no-font.zip", &[files[0], files[1], ("a.ttf", b"none")]);
    for (file, name) in [("no-licence.zip", "OFL.txt"), ("no-font.zip", "a.ttf")] {
        let checked = desk.check(file);
        assert_eq!(checked.pack, None);
        let [PackFinding::Unreadable(cause)] = checked.findings.as_slice() else {
            panic!("{:?}", checked.findings);
        };
        assert!(cause.contains(name), "{cause}");
    }

    let named = |family| format!("{LANGUAGE}[font]\nsystem = \"{family}\"\n");
    desk.zip("missing.zip", &[("language.toml", named("No Such Font"))]);
    let missing = desk.check("missing.zip").findings;
    assert_eq!(missing, [PackFinding::NoFont("No Such Font".to_owned())]);
    desk.zip("system.zip", &[("language.toml", named("Noto Sans"))]);
    assert_eq!(desk.check("system.zip").findings, []);
    let loaded = desk.load(PackRequest::Install);
    assert_eq!(loaded.fonts.len(), 1);
}

#[test]
fn the_examples_of_the_specifications_have_no_findings() {
    let mut desk = Desk::new();
    let specifications = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/spec");
    for example in [
        "theme-pack/2/examples/night/profile.theme.toml",
        "language-pack/1/examples/de-AT/language.toml",
    ] {
        let place = FileLocation::new(format!("{specifications}/{example}").into());
        let PackAnswer::Checked(checked) = desk.ask(PackRequest::Check(place)) else {
            panic!("{example} is no pack");
        };
        assert_eq!(checked.findings, [], "{example}");
        assert!(checked.pack.is_some());
    }
}

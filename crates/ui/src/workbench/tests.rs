// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Rect;
use eframe::egui::Shape;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Role;
use eframe::egui::accesskit::Toggled;
use eframe::egui::epaint::ClippedShape;
use eframe::egui::os::OperatingSystem;
use egui_kittest::Harness;
use egui_kittest::kittest::AccessKitNode;
use egui_kittest::kittest::NodeT;
use egui_kittest::kittest::Queryable;
use spwk_l10n::api::CatalogueFile;
use spwk_l10n::api::Pack;
use spwk_l10n::api::PackSource;
use spwk_ports_platform::api::NativeMenuBar;
use spwk_ports_platform::api::PlatformLook;
#[cfg(windows)]
use spwk_testkit::api::draw_alone;
use spwk_theme::api::ColourToken;
use spwk_theme::api::MIN_WINDOW_HEIGHT;
use spwk_theme::api::MIN_WINDOW_WIDTH;

use super::*;
use crate::browser::Browser;
use crate::browser::Page;
use crate::browser::PageState;
use crate::exporters::Exporters;
use crate::look::Following;
use crate::look::LookPreferences;
use crate::look::PlatformLooks;
use crate::preferences::DisplayPath;
use crate::preferences::SaveFailure;
use crate::preferences::SaveState;
use crate::preferences::UiScale;
use crate::project_desk::ProjectState;
use crate::settings_dialog::SettingsDialog;

mod arrange;
mod article;
mod attachments;
mod backups;
mod catalogue;
mod clipboard;
mod collection;
mod desktop;
mod docking;
mod drawing;
mod export_pictures;
mod exports;
mod findings;
mod full_screen;
mod heights;
mod help;
mod imported_track;
mod imports;
mod joining;
mod layers;
mod layouts;
mod looks;
mod menus;
mod packs;
mod parts;
mod parts_file;
mod paths;
mod plan;
mod platform_menus;
mod prices;
mod project;
mod project_settings;
mod refitting;
mod removal;
mod settings_pages;
mod themes;
mod tools;
mod track;
mod track_dialogs;
mod tutorial;
mod updates;
mod vehicle_import;
mod vehicles;
mod versions;

const LANGUAGES: [&str; 2] = ["en-GB", "de-DE"];

#[derive(Debug)]
struct FakeStore {
    saved: Rc<RefCell<Vec<Preferences>>>,
    state: SaveState,
}

impl PreferenceStore for FakeStore {
    fn save(&mut self, preferences: &Preferences) {
        self.saved.borrow_mut().push(preferences.clone());
    }

    fn state(&mut self) -> SaveState {
        self.state
    }
}

/// What the platform reports, and how often the window asked for it.
#[derive(Clone, Debug, Default)]
struct FakeLooks {
    look: Rc<Cell<Option<PlatformLook>>>,
    asks: Rc<Cell<usize>>,
}

impl PlatformLooks for FakeLooks {
    fn on_change(&mut self, _notify: Box<dyn Fn() + Send + Sync>) {}

    fn latest(&mut self) -> Option<PlatformLook> {
        self.look.get()
    }

    fn ask(&mut self) {
        self.asks.set(self.asks.get() + 1);
    }
}

type Opened = Rc<RefCell<Vec<Page>>>;

#[derive(Debug)]
struct FakeBrowser {
    opened: Opened,
    state: PageState,
}

impl Browser for FakeBrowser {
    fn open(&mut self, page: Page) {
        self.opened.borrow_mut().push(page);
    }

    fn state(&mut self) -> PageState {
        self.state.clone()
    }
}
struct Window {
    harness: Harness<'static, Workbench>,
    saved: Rc<RefCell<Vec<Preferences>>>,
    opened: Opened,
    files: project::Files,
    looks: FakeLooks,
    packs: packs::Packs,
    backups: backups::Backups,
    removals: removal::Removals,
}

/// What a test starts the window with.
struct Start {
    platform: Platform,
    look: Option<PlatformLook>,
    preferences: Preferences,
    user_packs: Vec<Pack>,
    user_themes: Vec<InstalledTheme>,
    notices: Vec<String>,
    save: SaveState,
    page: PageState,
    project: ProjectState,
    exporters: Exporters,
    /// The size of the window in points at the scale of the preferences.
    size: Vec2,
    monitors: Vec<Monitor>,
    menu_bar: Option<Box<dyn NativeMenuBar>>,
}

impl Default for Start {
    fn default() -> Self {
        Self {
            platform: Platform::Windows,
            look: None,
            preferences: Preferences::default(),
            user_packs: Vec::new(),
            user_themes: Vec::new(),
            notices: Vec::new(),
            save: SaveState::Saved,
            page: PageState::Opened,
            project: ProjectState::default(),
            exporters: exports::exporters(),
            size: smallest(1.0),
            monitors: Vec::new(),
            menu_bar: None,
        }
    }
}

fn is_focused(node: &AccessKitNode<'_>) -> bool {
    node.is_focused()
}

/// The smallest window at a scale, in points.
fn smallest(scale: f32) -> Vec2 {
    Vec2::new(MIN_WINDOW_WIDTH.get(), MIN_WINDOW_HEIGHT.get()) / scale
}

fn in_language(tag: &str) -> Preferences {
    Preferences {
        language: Some(tag.to_owned()),
        ..Preferences::default()
    }
}

/// The theme `id`, whatever the platform reports.
fn always(id: &str) -> LookPreferences {
    LookPreferences {
        following: Following::Off,
        theme: Some(id.to_owned()),
        ..LookPreferences::default()
    }
}

impl Start {
    fn open(self) -> Window {
        let saved = Rc::new(RefCell::new(Vec::new()));
        let opened = Opened::default();
        let files = project::Files::new(self.project);
        let looks = FakeLooks::default();
        looks.look.set(self.look);
        let [first, others @ ..] = Workspace::ALL;
        let dark = spwk_theme::api::default_theme().unwrap();
        let mut themes = spwk_theme::api::bundled_themes(&dark).unwrap();
        themes.extend(self.user_themes);
        let packs = packs::Packs::default();
        let backups = backups::Backups::default();
        let removals = removal::Removals::default();
        let setup = Setup {
            packs: packs.desk(),
            backups: backups.desk(),
            removal: removals.desk(),
            languages: Languages::with_user_packs(self.user_packs).unwrap(),
            themes: (dark, themes),
            workspaces: (first, others.to_vec()),
            preferences: self.preferences,
            notices: self.notices,
            store: Box::new(FakeStore {
                saved: Rc::clone(&saved),
                state: self.save,
            }),
            desk: files.desk(),
            chooser: files.chooser(),
            places: files.places(),
            exporters: self.exporters,
            importers: imports::IMPORTERS.to_vec(),
            layout_importers: vec![layouts::IMPORTER],
            list_importers: vec![prices::IMPORTER],
            vehicle_importers: vec![vehicle_import::IMPORTER],
            today: exports::today,
            menu_bar: self.menu_bar,
            browser: Box::new(FakeBrowser {
                opened: Rc::clone(&opened),
                state: self.page,
            }),
            looks: Box::new(looks.clone()),
            has_x11: || false,
        };
        let os = match self.platform {
            Platform::Windows => OperatingSystem::Windows,
            Platform::MacOs => OperatingSystem::Mac,
            Platform::Linux => OperatingSystem::Nix,
        };
        let workbench = Workbench::new(setup, self.platform).unwrap();
        let kit = workbench.kit.clone();
        let mut is_installed = false;
        let monitors = self.monitors;
        let screen = self.size * workbench.preferences.scale.factor();
        let harness = Harness::builder()
            .with_size(screen)
            .with_os(os)
            .with_context_setup(move |context| {
                kit.install(context, &[]);
                context.set_embed_viewports(false);
                context.add_plugin(desktop::Screens::default());
            })
            .build_ui_state(
                move |ui, workbench: &mut Workbench| {
                    if !is_installed {
                        workbench.install(ui);
                        // An image must not depend on the phase of the text cursor.
                        ui.all_styles_mut(|style| style.visuals.text_cursor.blink = false);
                        is_installed = true;
                    }
                    let monitors = || monitors.clone();
                    CentralPanel::default().show(ui, |ui| workbench.show(ui, &monitors));
                },
                workbench,
            );
        Window {
            harness,
            saved,
            opened,
            files,
            looks,
            packs,
            backups,
            removals,
        }
    }
}

impl Window {
    fn press(&mut self, modifiers: Modifiers, key: Key) {
        self.harness.key_press_modifiers(modifiers, key);
        self.harness.run();
    }

    fn focused(&self) -> Option<String> {
        let node = self.harness.query_by(is_focused)?;
        node.accesskit_node().label()
    }

    fn shown_panel(&self) -> Option<String> {
        let mut panels = self.harness.query_all_by_role(Role::TabPanel);
        panels.next()?.accesskit_node().label()
    }

    fn has_dialog(&self) -> bool {
        self.harness.query_by_role(Role::Dialog).is_some()
    }

    fn text(&self, id: &'static str) -> String {
        let translator = &self.harness.state().translator;
        translator.text(MessageId::new(id)).into_owned()
    }

    /// Moves the focus with the Tab key until the element called `label` has it.
    fn tab_to(&mut self, label: &str) {
        let mut seen = Vec::new();
        for _ in 0..100 {
            if self.focused().as_deref() == Some(label) {
                return;
            }
            self.press(Modifiers::NONE, Key::Tab);
            seen.push(self.focused());
        }
        panic!("{label} cannot be reached, only {seen:?}");
    }

    /// Opens the menu bar and presses the arrow keys until the item `label` of `menu` has the
    /// focus.
    fn go_to_item(&mut self, menu: &str, label: &str) {
        self.press(Modifiers::NONE, Key::F10);
        self.press_until(Key::ArrowRight, menu);
        self.press_until(Key::ArrowDown, label);
    }

    fn press_until(&mut self, key: Key, label: &str) {
        for _ in 0..40 {
            if self.focused().as_deref() == Some(label) {
                return;
            }
            self.press(Modifiers::NONE, key);
        }
        panic!("{label} is not reached, only {:?}", self.focused());
    }

    /// Opens the page of the settings that `title` names, with the keyboard alone.
    fn open_settings(&mut self, title: &'static str) {
        self.press(Modifiers::COMMAND, Key::Comma);
        self.go_to_page(title);
    }

    /// Goes from the first page of the open settings to another one, whether the window has room
    /// for the list of pages or shows them in a drop-down list.
    fn go_to_page(&mut self, title: &'static str) {
        let pages = self.text("settings-pages");
        let list = self.harness.query_by_role_and_label(Role::ComboBox, &pages);
        if list.is_some() {
            return self.pick("settings-pages", title);
        }
        let general = self.text("settings-general");
        self.tab_to(&general);
        let page = self.text(title);
        self.press_until(Key::ArrowDown, &page);
    }
}

#[test]
fn the_tree_names_everything_in_both_languages() {
    for (language, title, menus, names) in [
        (
            "en-GB",
            "Untitled – Spurwerk",
            ["File", "Edit", "Track", "View", "Help"],
            ["Plan", "Simulate", "Build", "Manage", "Operate"],
        ),
        (
            "de-DE",
            "Unbenannt – Spurwerk",
            ["Datei", "Bearbeiten", "Gleis", "Ansicht", "Hilfe"],
            ["Planen", "Simulieren", "Bauen", "Verwalten", "Betreiben"],
        ),
    ] {
        let preferences = in_language(language);
        let window = Start {
            preferences,
            ..Start::default()
        };
        let window = window.open();
        let harness = &window.harness;
        assert_eq!(
            harness.root().accesskit_node().label().as_deref(),
            Some(title)
        );
        harness.get_by_role_and_label(Role::MenuBar, &window.text("menu-bar"));
        harness.get_by_role_and_label(Role::TabList, &window.text("workspaces"));
        for menu in menus {
            harness.get_by_role_and_label(Role::MenuItem, menu);
        }
        for (index, name) in names.into_iter().enumerate() {
            let tab = harness.get_by_role_and_label(Role::Tab, name);
            let selected = tab.accesskit_node().is_selected();
            assert_eq!(selected, Some(index == 0), "{name}");
        }
        assert_eq!(window.shown_panel().as_deref(), names.first().copied());
        let plan = harness.get_by_role(Role::GraphicsDocument).accesskit_node();
        let name = plan.label().unwrap();
        assert!(
            name.starts_with(&*window.text("plan-canvas")) && name.ends_with('1'),
            "{name}"
        );
    }
}

#[test]
fn every_workspace_has_a_shortcut() {
    for platform in [Platform::Windows, Platform::MacOs, Platform::Linux] {
        let window = Start {
            platform,
            ..Start::default()
        };
        let mut window = window.open();
        for (key, name) in [
            (Key::Num2, "Simulate"),
            (Key::Num3, "Build"),
            (Key::Num4, "Manage"),
            (Key::Num5, "Operate"),
            (Key::Num1, "Plan"),
        ] {
            window.press(Modifiers::COMMAND, key);
            assert_eq!(window.shown_panel().as_deref(), Some(name), "{platform:?}");
        }
    }
}

#[test]
fn the_menu_bar_leads_to_every_command() {
    let mut window = Start::default().open();
    window.go_to_item("View", "Plan");
    let plan = window
        .harness
        .get_by_role_and_label(Role::MenuItemRadio, "Plan");
    assert_eq!(plan.accesskit_node().toggled(), Some(Toggled::True));
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.shown_panel().as_deref(), Some("Simulate"));

    window.go_to_item("File", "Settings");
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.has_dialog());
}

#[test]
fn a_shortcut_closes_an_open_menu() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.press(Modifiers::NONE, Key::F10);
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::COMMAND, Key::Comma);
    assert!(window.has_dialog());
    assert!(window.harness.query_by_role(Role::Menu).is_none());
}

#[test]
fn quitting_closes_the_window() {
    let mut window = Start::default().open();
    let input = window.harness.input_mut();
    input.events.push(Event::Key {
        key: Key::F4,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::ALT,
    });
    window.harness.step();
    let output = window.harness.output();
    let commands = output
        .viewport_output
        .values()
        .flat_map(|one| &one.commands);
    assert!(
        commands
            .into_iter()
            .any(|one| *one == ViewportCommand::Close)
    );
}

/// A Dutch pack that translates one message.
fn dutch_pack() -> Pack {
    let source = PackSource {
        manifest: "tag = \"nl-NL\"\nnative-name = \"Nederlands\"\nenglish-name = \"Dutch\"\n\
                   version = \"1.0.0\"\nlicence = \"GPL-3.0-or-later\"\n[formats]\n\
                   decimal-separator = \",\"\ngroup-separator = \".\"\ndate = \"dd-MM-yyyy\"\n",
        catalogue: &[CatalogueFile {
            name: "workbench.ftl",
            text: "menu-file = Bestand\n",
        }],
    };
    Pack::parse(&source).unwrap()
}

#[test]
fn a_pack_of_the_user_is_offered_with_its_completeness() {
    let mut window = Start {
        platform: Platform::Linux,
        user_packs: vec![dutch_pack()],
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Comma);
    window.tab_to("Language");
    window.press(Modifiers::NONE, Key::Space);
    let options = window.harness.query_all_by_role(Role::ListBoxOption);
    let options: Vec<_> = options
        .filter_map(|option| option.accesskit_node().label())
        .collect();
    let expected = [
        "English (United Kingdom), 100 %",
        "Deutsch (Deutschland), 100 %",
        "Nederlands, 0 %",
    ];
    assert_eq!(options, expected);
    window.press(Modifiers::NONE, Key::End);
    window.press(Modifiers::NONE, Key::Enter);
    window.press(Modifiers::NONE, Key::Escape);
    let bar = &window.harness;
    bar.get_by_role_and_label(Role::MenuItem, "Bestand");
    bar.get_by_role_and_label(Role::MenuItem, "View");
}

/// A theme based on Dark that sets what `tokens` says.
fn user_theme(tokens: &str) -> InstalledTheme {
    let source = spwk_theme::api::PackSource {
        manifest: "schema = 1\nid = \"own\"\nversion = \"1.0.0\"\nmode = \"dark\"\n\
                   author = \"Someone\"\nlicence = \"MIT\"\n[name]\nen-GB = \"My own\"\n",
        token_files: &[spwk_theme::api::TokenFile {
            name: "a.toml",
            text: tokens,
        }],
    };
    let pack = spwk_theme::api::Pack::parse(&source).unwrap();
    let dark = spwk_theme::api::default_theme().unwrap();
    let (mut themes, _) = spwk_theme::api::install(&dark, &[], vec![pack]);
    themes.pop().unwrap()
}

#[test]
fn xwayland_can_be_chosen_on_linux_only() {
    for platform in [Platform::Windows, Platform::MacOs, Platform::Linux] {
        let mut window = Start {
            platform,
            size: smallest(1.0) * 1.5,
            ..Start::default()
        }
        .open();
        window.harness.state_mut().dialog = Some(OpenDialog::Settings(SettingsDialog::default()));
        window.harness.run();
        let field = window
            .harness
            .query_by_role_and_label(Role::Switch, "Run through XWayland");
        let Some(field) = field else {
            assert_ne!(platform, Platform::Linux);
            continue;
        };
        assert_eq!(platform, Platform::Linux);
        field.click_accesskit();
        window.harness.run();
        let saved = window.saved.borrow();
        let path = saved.last().map(|saved| saved.display);
        assert_eq!(path, Some(DisplayPath::XWayland));
    }
}

#[test]
fn missing_x11_is_said_at_the_start() {
    let mut window = Start::default().open();
    window.harness.state_mut().note_missing_x11();
    window.harness.run();
    let text = window.text("display-no-x11");
    window.harness.get_by_value(&text);
}

#[test]
fn a_theme_of_the_user_changes_the_look_at_once() {
    let mut window = Start {
        platform: Platform::Linux,
        user_themes: vec![user_theme("[surface]\nwindow = \"#010203\"\n")],
        ..Start::default()
    }
    .open();
    let window_colour = |window: &Window| {
        let kit = &window.harness.state().kit;
        kit.colour(ColourToken::SurfaceWindow)
    };
    let before = window_colour(&window);
    window.open_settings("settings-appearance");
    window.tab_to("Theme");
    window.press(Modifiers::NONE, Key::Space);
    window
        .harness
        .get_by_role_and_label(Role::ListBoxOption, "Dark");
    window.press(Modifiers::NONE, Key::End);
    window.press(Modifiers::NONE, Key::Enter);
    let after = window_colour(&window);
    assert_ne!(after, before);
    assert_eq!([after.r(), after.g(), after.b()], [1, 2, 3]);
    let saved = window.saved.borrow();
    let theme = saved.last().and_then(|saved| saved.look.theme.as_deref());
    assert_eq!(theme, Some("own"));
}

#[test]
fn the_settings_warn_of_colours_that_are_hard_to_see() {
    for (tokens, expected) in [
        (
            "[safety]\nstop-fill = \"#1A1B1E\"\n",
            "Some colours or sizes of this theme would hide safety controls or safety states. \
             Spurwerk uses those of its base theme instead: safety.stop-fill",
        ),
        (
            "[size]\nsafety-min = 0\n",
            "Some colours or sizes of this theme would hide safety controls or safety states. \
             Spurwerk uses those of its base theme instead: size.safety-min",
        ),
        (
            "[selection]\non-fill = \"#808080\"\n",
            "2 combinations of colours in this theme have too little contrast.",
        ),
    ] {
        let mut window = Start {
            platform: Platform::Linux,
            user_themes: vec![user_theme(tokens)],
            preferences: Preferences {
                look: always("own"),
                ..Preferences::default()
            },
            ..Start::default()
        }
        .open();
        window.open_settings("settings-appearance");
        window.harness.get_by_value(expected);
        let field = window
            .harness
            .get_by_role_and_label(Role::ComboBox, "Theme");
        let description = field.accesskit_node().description();
        assert_eq!(description.as_deref(), Some(expected));
    }
}

#[test]
fn a_language_takes_effect_at_once_and_is_kept() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.press(Modifiers::COMMAND, Key::Comma);
    window.tab_to("Language");
    window.press(Modifiers::NONE, Key::Space);
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.press(Modifiers::NONE, Key::Enter);
    window
        .harness
        .get_by_role_and_label(Role::Dialog, "Einstellungen");
    let saved = window.saved.borrow();
    assert_eq!(saved.last(), Some(&in_language("de-DE")));
}

#[test]
fn a_scale_takes_effect_at_once_and_is_kept() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.open_settings("settings-appearance");
    window.tab_to("Scale");
    window.press(Modifiers::NONE, Key::Space);
    window.press(Modifiers::NONE, Key::End);
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.harness.ctx.zoom_factor(), 2.0);
    let saved = window.saved.borrow();
    let scale = saved.last().map(|saved| saved.scale);
    assert_eq!(scale, UiScale::from_percent(200));
}

#[test]
fn a_shortcut_can_be_changed_and_works_at_once() {
    let mut window = Start {
        platform: Platform::Linux,
        ..Start::default()
    }
    .open();
    window.open_settings("settings-shortcuts");
    window.tab_to("Build");
    window.press(Modifiers::NONE, Key::Enter);
    window.press(Modifiers::COMMAND, Key::B);
    let field = window.harness.get_by_role_and_label(Role::Button, "Build");
    assert_eq!(field.accesskit_node().value().as_deref(), Some("Ctrl+B"));
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    window.press(Modifiers::COMMAND, Key::B);
    assert_eq!(window.shown_panel().as_deref(), Some("Build"));
    let saved = window.saved.borrow();
    let changes = &saved.last().unwrap().shortcuts;
    let keys = "Primary+B".parse().ok();
    assert_eq!(changes.get("workspace-build"), Some(&keys));
}

#[test]
fn a_conflict_and_the_emergency_stop_are_refused_with_a_reason() {
    for (modifiers, key, reason) in [
        (
            Modifiers::COMMAND,
            Key::Num1,
            "These keys already start “Plan”",
        ),
        (
            Modifiers::SHIFT,
            Key::Escape,
            "These keys belong to the emergency stop",
        ),
        (
            Modifiers::NONE,
            Key::Pause,
            "These keys belong to the emergency stop",
        ),
        (
            Modifiers::NONE,
            Key::F10,
            "The system or the program needs these keys",
        ),
        (Modifiers::NONE, Key::B, "Hold Ctrl together"),
    ] {
        let mut window = Start {
            platform: Platform::Linux,
            ..Start::default()
        }
        .open();
        window.open_settings("settings-shortcuts");
        window.tab_to("Build");
        window.press(Modifiers::NONE, Key::Enter);
        window.press(modifiers, key);
        let field = window.harness.get_by_role_and_label(Role::Button, "Build");
        let description = field.accesskit_node().description().unwrap();
        assert!(description.starts_with(reason), "{description}");
        assert!(window.saved.borrow().is_empty(), "{key:?}");
    }
}

#[test]
fn all_shortcuts_can_be_restored() {
    let mut preferences = Preferences::default();
    preferences.shortcuts.insert("quit".to_owned(), None);
    let window = Start {
        platform: Platform::Linux,
        preferences,
        ..Start::default()
    };
    let mut window = window.open();
    window.open_settings("settings-shortcuts");
    window.tab_to("Restore all shortcuts");
    window.press(Modifiers::NONE, Key::Enter);
    assert_eq!(window.focused().as_deref(), Some("Cancel"));
    window.tab_to("Restore shortcuts");
    window.press(Modifiers::NONE, Key::Enter);
    let saved = window.saved.borrow();
    assert_eq!(saved.last(), Some(&Preferences::default()));
}

#[test]
fn says_when_changes_are_not_kept() {
    for (failure, id) in [
        (SaveFailure::Protected, "settings-protected"),
        (SaveFailure::NotWritten, "settings-not-saved"),
    ] {
        let window = Start {
            platform: Platform::Linux,
            save: SaveState::Failed(failure),
            ..Start::default()
        };
        let mut window = window.open();
        window.press(Modifiers::COMMAND, Key::Comma);
        window.harness.get_by_value(&window.text(id));
    }
}

#[test]
fn notices_of_the_start_come_first() {
    let window = Start {
        notices: vec!["The log cannot be written.".to_owned()],
        ..Start::default()
    };
    let mut window = window.open();
    window.harness.get_by_value("The log cannot be written.");
    window.press(Modifiers::COMMAND, Key::Num2);
    assert_eq!(window.shown_panel().as_deref(), Some("Plan"));
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    window.press(Modifiers::COMMAND, Key::Num2);
    assert_eq!(window.shown_panel().as_deref(), Some("Simulate"));
}

#[test]
fn everything_fits_the_smallest_window_at_every_scale() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let mut preferences = in_language(language);
            preferences.shortcuts.insert(
                "workspace-plan".to_owned(),
                "Primary+Shift+Alt+F12".parse().ok(),
            );
            let window = Start {
                platform: Platform::Linux,
                preferences,
                size: smallest(scale.factor()),
                ..Start::default()
            };
            let mut window = window.open();
            let case = format!("{language} at {} %", scale.percent());
            assert_fits(&window, &case);
            for page in ["settings-general", "settings-appearance", "settings-saving"] {
                window.open_settings(page);
                assert_fits(&window, &case);
                window.press(Modifiers::NONE, Key::Escape);
            }
            window.open_settings("settings-shortcuts");
            for _ in 0..Command::all(&Workspace::ALL).len() + 3 {
                assert_fits(&window, &case);
                window.press(Modifiers::NONE, Key::Tab);
            }
        }
    }
}

/// Checks that the focus is inside the window and that no text is cut but the title of a tab, the
/// cell of a table and the line about the tool, which show in full in their tooltips.
fn assert_fits(window: &Window, case: &str) {
    assert_fits_in(window, window.harness.ctx.content_rect(), case);
}

/// The text of a shape of which only a part is seen from left to right.
fn text_beside_its_place(clipped: &ClippedShape, content: Rect) -> Option<&str> {
    let Shape::Text(text) = &clipped.shape else {
        return None;
    };
    let place = text.visual_bounding_rect();
    let seen = clipped.clip_rect.intersect(content);
    let is_seen = place.is_positive() && seen.intersect(place).is_positive();
    let across = seen.expand(1.0).x_range();
    let is_whole = across.contains(place.left()) && across.contains(place.right());
    (is_seen && !is_whole).then(|| text.galley.text())
}

/// Checks the same for what lies within `content` and above its background.
fn assert_fits_in(window: &Window, content: Rect, case: &str) {
    let harness = &window.harness;
    if let Some(focused) = harness.query_by(is_focused) {
        assert!(content.contains_rect(focused.rect()), "{case}: {focused:?}");
    }
    let shapes = &harness.output().shapes;
    let is_background = |shape: &Shape| {
        let place = shape.visual_bounding_rect();
        matches!(shape, Shape::Rect(_))
            && place.contains_rect(content)
            && place.width() < content.width() + 4.0
    };
    let behind = shapes
        .iter()
        .rposition(|clipped| is_background(&clipped.shape));
    let shapes = shapes.iter().skip(behind.unwrap_or_default());
    let beside: Vec<_> = shapes
        .clone()
        .filter_map(|clipped| text_beside_its_place(clipped, content))
        .collect();
    assert_eq!(beside, [""; 0], "{case}: these end beside their places");
    let tool = harness.query_all_by_role(Role::Status);
    let of_tool: Vec<_> = tool
        .flat_map(|tool| {
            let tool = tool.accesskit_node();
            [tool.label(), tool.description()]
        })
        .flatten()
        .collect();
    let cut: Vec<_> = shapes
        .filter(|clipped| content.contains_rect(clipped.shape.visual_bounding_rect()))
        .filter_map(|clipped| {
            let Shape::Text(text) = &clipped.shape else {
                return None;
            };
            text.galley.elided.then(|| text.galley.text().to_owned())
        })
        .filter(|text| !of_tool.contains(text))
        .filter(|text| {
            let mut may_be_cut = [Role::Tab, Role::GridCell].into_iter();
            !may_be_cut.any(|role| {
                let mut found = harness.query_all_by_role_and_label(role, text);
                found.next().is_some()
            })
        })
        .collect();
    assert!(cut.is_empty(), "{case}: cut are {cut:?}");
}

/// Compares the settings with reference images, as the tests of `ui-kit` do.
#[cfg(windows)]
#[test]
fn settings_look() {
    let mut window = Start {
        platform: Platform::Linux,
        preferences: in_language("de-DE"),
        ..Start::default()
    }
    .open();
    window.open_settings("settings-general");
    draw_alone(|| window.harness.snapshot("settings-general"));
    window.press(Modifiers::NONE, Key::ArrowDown);
    draw_alone(|| window.harness.snapshot("settings-appearance"));
    window.press(Modifiers::NONE, Key::ArrowDown);
    draw_alone(|| window.harness.snapshot("settings-saving"));
    window.press(Modifiers::NONE, Key::ArrowDown);
    window.tab_to("Bauen");
    window.press(Modifiers::NONE, Key::Enter);
    window.press(Modifiers::COMMAND, Key::Num1);
    draw_alone(|| window.harness.snapshot("settings-shortcuts"));
}

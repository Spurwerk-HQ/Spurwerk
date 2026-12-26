// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Fitting turnouts into straight track and changing its length.

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Placement;
use spwk_geometry::api::Side;
use spwk_project::api::Command as Edit;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::ObjectId;

use super::parts::article;
use super::*;

const TURNOUT: u8 = 9;

fn mm(value: f64) -> Value<Length> {
    Value::plain(Length::from_millimetres(value))
}

fn source() -> ThirdPartySource {
    ThirdPartySource {
        tool: "XTrackCAD".to_owned(),
        collection: "Example H0".to_owned(),
        licence: None,
        version: "1".to_owned(),
    }
}

fn straight(length: u8) -> Arc<Article> {
    let measures = Measures::Straight {
        length: mm(f64::from(length)),
    };
    let origin = Origin::ThirdParty(source());
    article(length, &format!("G{length}"), measures, origin)
}

/// A turnout of 130 mm to the left.
fn turnout() -> Arc<Article> {
    let measures = Measures::Turnout {
        length: mm(130.0),
        lead: mm(0.0),
        radius: mm(400.0),
        angle: Value::plain(Angle::from_degrees(12.0)),
        side: Side::Left,
    };
    article(TURNOUT, "WL", measures, Origin::ThirdParty(source()))
}

/// Five straights of 100 mm in a line, all selected, beside a Catalogue with the straights of
/// these lengths and a turnout.
fn line(lengths: &[u8], language: &str, size: Vec2) -> Window {
    let known = lengths.iter().map(|length| straight(*length));
    let known = known.chain([turnout()]).map(|one| Article::clone(&one));
    let set = ImportedSet::new(source(), known);
    let mut editor = Editor::new(Project::default());
    for place in 0..5 {
        let place = Edit::PlaceArticle {
            article: straight(100),
            placement: Placement::new((f64::from(place) * 100.0, 0.0).into(), Angle::ZERO),
            layer: ObjectId::FIRST,
        };
        editor.execute(place).unwrap();
    }
    let mut window = Start {
        project: ProjectState {
            project: Arc::new(editor.project().clone()),
            catalogue: Arc::new(Catalogue::of(vec![Arc::new(set)])),
            ..ProjectState::default()
        },
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open();
    window.files.change(|content| content.editor = Some(editor));
    window.press(Modifiers::COMMAND, Key::A);
    window
}

/// The line with a turnout in its middle, which is selected.
fn with_turnout(lengths: &[u8], language: &str, size: Vec2) -> Window {
    let mut window = line(lengths, language, size);
    window.fit(200.0);
    let state = window.harness.state_mut().project.state().clone();
    let mut pieces = state.project.track().pieces();
    let turnout = pieces.find(|piece| piece.endpoints().count() == 3);
    let turnout = [turnout.unwrap().id].into();
    window.harness.state_mut().views.select(&state, &turnout);
    window.harness.run();
    window
}

impl Window {
    /// Fits the turnout into the line where it begins `along` millimetres after the start.
    fn fit(&mut self, along: f64) {
        let context = self.harness.ctx.clone();
        let workbench = self.harness.state_mut();
        let track = workbench.project.state().project.track();
        let first = track.pieces().next().unwrap().id;
        let held = Placement::new((along, 0.0).into(), Angle::ZERO);
        workbench.fit_in(&context, &turnout(), held, first);
        self.harness.run_steps(3);
    }

    /// The length from the first to the last end of the line.
    fn extent(&mut self) -> f64 {
        let state = self.harness.state_mut().project.state();
        let ends = state.project.track().pieces();
        let ends = ends.flat_map(|piece| piece.endpoints().map(|(_, end)| end.position.x));
        let (least, most) = ends.fold((f64::MAX, f64::MIN), |(least, most), x| {
            (least.min(x), most.max(x))
        });
        (most - least).round()
    }

    /// Types a number and goes on to the next field, since Enter would carry out the dialog.
    pub(super) fn wish(&mut self, label: &str, text: &str) {
        // The inspector, which comes before the dialog, may have a field of the same name.
        let fields = self
            .harness
            .get_all_by_role_and_label(Role::SpinButton, label);
        fields.last().unwrap().focus();
        self.harness.run();
        self.press(Modifiers::COMMAND, Key::A);
        let fields = self
            .harness
            .get_all_by_role_and_label(Role::SpinButton, label);
        fields.last().unwrap().type_text(text);
        self.harness.run();
        self.press(Modifiers::NONE, Key::Tab);
    }
    fn open_refit(&mut self, command: &'static str) {
        let (menu, command) = (self.text("menu-track"), self.text(command));
        self.go_to_item(&menu, &command);
        self.press(Modifiers::NONE, Key::Enter);
        assert!(self.has_dialog());
    }
}

#[test]
fn a_turnout_takes_the_place_of_a_straight() {
    let mut window = line(&[70], "en-GB", smallest(1.0));
    window.fit(203.0);
    let [pieces, connections, _] = window.count();
    assert_eq!([pieces, connections], [5, 4]);
    assert_eq!(window.told(&window.text("refused-no-room")), 0);
    let state = window.harness.state_mut().project.state();
    let mut pieces = state.project.track().pieces();
    assert!(pieces.any(|piece| piece.endpoints().count() == 3));
}

#[test]
fn a_gap_that_no_straight_fills_is_told() {
    let mut window = line(&[], "en-GB", smallest(1.0));
    window.fit(200.0);
    let connections = window.count()[1];
    assert_eq!(connections, 2);
    let told = "No straight of this track system fills the last 70\u{a0}mm. The gap stays open.";
    assert_eq!(window.told(told), 1);
}

#[test]
fn a_run_gets_one_of_the_lengths_that_its_system_can_make() {
    let mut window = line(&[60, 70, 100], "en-GB", smallest(1.0));
    window.open_refit("command-lengthen-track");
    let wish = window.value(Role::SpinButton, "Length");
    assert_eq!(wish.as_deref(), Some("500 mm"));
    window.wish("Length", "475");
    let chosen = window.value(Role::ComboBox, "Possible length");
    assert_eq!(chosen.as_deref(), Some("470\u{a0}mm"));
    assert!(window.shown_track() > 0);
    window.pick_text("Possible length", "460\u{a0}mm");
    window.confirm("Change");
    assert!(!window.has_dialog());
    assert_eq!(window.extent(), 460.0);
}

#[test]
fn a_turnout_slides_along_its_line() {
    let mut window = with_turnout(&[60, 70, 100], "en-GB", smallest(1.0));
    window.open_refit("command-slide-turnout");
    window.wish("Distance", "-75");
    let chosen = window.value(Role::ComboBox, "Possible distance");
    assert_eq!(chosen.as_deref(), Some("-80\u{a0}mm"));
    window.confirm("Slide");
    assert_eq!(window.extent(), 500.0);
    assert!(!window.can_run_track("Change length…"));
}

#[test]
fn a_run_without_straights_to_choose_from_says_so() {
    let mut window = line(&[], "en-GB", smallest(1.0));
    window.open_refit("command-lengthen-track");
    let nothing = window.text("refit-nothing");
    let shown = window.harness.query_all_by_label(&nothing).count();
    assert_eq!(shown, 1);
}

#[test]
fn the_dialogs_fit_the_smallest_window() {
    for language in LANGUAGES {
        for command in ["command-lengthen-track", "command-slide-turnout"] {
            let mut window = if command == "command-slide-turnout" {
                with_turnout(&[60, 70, 100], language, smallest(1.0))
            } else {
                line(&[60, 70, 100], language, smallest(1.0))
            };
            window.open_refit(command);
            let dialog = window.harness.get_by_role(Role::Dialog).rect();
            assert_fits_in(&window, dialog, &format!("{command} in {language}"));
        }
    }
}

#[cfg(windows)]
#[test]
fn slide_turnout_looks() {
    let mut window = with_turnout(&[60, 70, 100], "de-DE", Vec2::new(800.0, 600.0));
    window.open_refit("command-slide-turnout");
    draw_alone(|| window.harness.snapshot("slide-turnout"));
}

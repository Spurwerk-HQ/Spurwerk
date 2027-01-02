// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The steps of the tutorial in the user guide, with the keyboard alone (R-DOC-1, R-UI-24).

use std::sync::Arc;

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::ImportedSet;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::Origin;
use spwk_catalogue::api::ThirdPartySource;
use spwk_catalogue::api::Value;
use spwk_geometry::api::Side;
use spwk_project::api::Editor;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::Length;

use super::parts::article;
use super::*;

fn mm(value: f64) -> Value<Length> {
    Value::plain(Length::from_millimetres(value))
}

fn catalogue() -> Catalogue {
    let source = ThirdPartySource {
        tool: "XTrackCAD".to_owned(),
        collection: "Example H0".to_owned(),
        licence: None,
        version: "1".to_owned(),
    };
    let straight = |length| Measures::Straight { length: mm(length) };
    let curve = Measures::Curve {
        radius: mm(360.0),
        angle: Value::plain(Angle::from_degrees(30.0)),
    };
    let turnout = Measures::Turnout {
        length: mm(200.0),
        lead: mm(0.0),
        radius: mm(400.0),
        angle: Value::plain(Angle::from_degrees(12.0)),
        side: Side::Left,
    };
    let articles = [("S200", straight(200.0)), ("C30", curve), ("WL", turnout)];
    let articles = (1..).zip(articles).map(|(key, (number, measures))| {
        let origin = Origin::ThirdParty(source.clone());
        Article::clone(&article(key, number, measures, origin))
    });
    Catalogue::of(vec![Arc::new(ImportedSet::new(source.clone(), articles))])
}

impl Window {
    /// Goes from the plan to the panel "Catalogue" and takes the article to the plan.
    fn take_with_keys(&mut self, number: &str) {
        let title = self.text("panel-catalogue");
        for _ in 0..8 {
            self.press(Modifiers::NONE, Key::F6);
            if self.focused().as_deref() == Some(&title) {
                break;
            }
            self.press(Modifiers::NONE, Key::ArrowRight);
            if self.focused().as_deref() == Some(&title) {
                break;
            }
        }
        let search = self.text("catalogue-search");
        self.tab_to(&search);
        self.press(Modifiers::COMMAND, Key::A);
        let field = self
            .harness
            .get_by_role_and_label(Role::SearchInput, &search);
        field.type_text(number);
        self.harness.run();
        self.press(Modifiers::NONE, Key::ArrowDown);
        self.press(Modifiers::NONE, Key::Enter);
    }

    fn place(&mut self, count: usize) {
        for _ in 0..count {
            self.press(Modifiers::NONE, Key::Enter);
            self.harness.run_steps(2);
        }
        self.press(Modifiers::NONE, Key::Escape);
    }

    fn pieces_and_open_ends(&mut self) -> (usize, usize) {
        let track = self.harness.state_mut().project.state().project.track();
        (track.pieces().count(), track.open_endpoints().count())
    }
}

#[test]
fn an_oval_with_a_siding_is_planned_with_the_keyboard_alone() {
    let mut window = Start {
        project: ProjectState {
            catalogue: Arc::new(catalogue()),
            ..ProjectState::default()
        },
        size: Vec2::new(1200.0, 800.0),
        ..Start::default()
    }
    .open();
    let editor = Editor::new(Project::default());
    window.files.change(|content| content.editor = Some(editor));

    window.take_with_keys("C30");
    window.place(6);
    assert_eq!(window.pieces_and_open_ends(), (6, 2));
    window.take_with_keys("S200");
    window.place(3);
    assert_eq!(window.pieces_and_open_ends(), (9, 2));
    window.take_with_keys("C30");
    window.place(6);
    assert_eq!(window.pieces_and_open_ends(), (15, 2));
    window.take_with_keys("S200");
    window.place(3);
    assert_eq!(window.pieces_and_open_ends(), (18, 0));

    window.take_with_keys("WL");
    window.press(Modifiers::NONE, Key::ArrowUp);
    window.place(1);
    assert_eq!(window.pieces_and_open_ends(), (18, 1));
    window.take_with_keys("S200");
    window.place(2);
    assert_eq!(window.pieces_and_open_ends(), (20, 1));
}

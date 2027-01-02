// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The details of an article with the source of each value.

use std::sync::Arc;

use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::Measures;
use spwk_catalogue::api::PublishedParts;
use spwk_catalogue::api::PublishedSet;
use spwk_catalogue::api::Value;
use spwk_shared_kernel::api::Length;
use spwk_testkit::api::sample_published_parts;

use super::*;

/// The invented data set, with a tolerance for the radius of a curve and with a turnout for the left
/// side whose radius no source states and that has no lead.
fn parts() -> PublishedParts {
    let mut parts = sample_published_parts();
    for article in &mut parts.articles {
        let measures = &mut article.track.measures;
        if let Measures::Curve {
            radius: Value::Known { tolerance, .. },
            ..
        } = measures
        {
            *tolerance = Some(Length::from_millimetres(0.5));
        }
        if let Measures::Turnout { radius, lead, .. } = measures {
            *radius = Value::Unknown;
            *lead = Value::Inapplicable;
        }
    }
    parts
}

fn open(language: &str, size: Vec2) -> Window {
    let set = PublishedSet::new(parts()).unwrap();
    let catalogue = Catalogue::default().with_published(vec![Arc::new(set)]);
    let project = ProjectState {
        catalogue: Arc::new(catalogue),
        ..ProjectState::default()
    };
    let mut window = Start {
        project,
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open();
    let title = window.text("panel-catalogue");
    window.click_on(Role::Tab, &title);
    window
}

impl Window {
    /// Opens the details of the first article that the search for `text` finds.
    fn describe(&mut self, text: &str) {
        self.search(text);
        self.press(Modifiers::NONE, Key::ArrowDown);
        let button = self.text("article-details");
        self.harness.key_press_modifiers(Modifiers::SHIFT, Key::Tab);
        self.settle_catalogue_focus();
        assert_eq!(self.focused(), Some(button));
        self.press(Modifiers::NONE, Key::Enter);
        assert!(self.has_dialog());
    }

    /// The rows of the table with the details.
    fn facts(&self) -> Vec<String> {
        let table = self.text("article-values");
        let table = self.harness.get_by_role_and_label(Role::Grid, &table);
        let cells = table.query_all_by_role(Role::GridCell);
        let cells = cells.map(|cell| cell.accesskit_node().label().unwrap_or_default());
        let cells: Vec<_> = cells.collect();
        cells.chunks(5).map(|row| row.join(" | ")).collect()
    }
}

#[test]
fn each_value_names_its_source_its_day_and_its_status() {
    let mut window = open("en-GB", Vec2::new(1200.0, 800.0));
    window.describe("R360");
    let facts = [
        "Article number | Example R360 |  |  | ",
        "Name | Curve |  |  | ",
        "Track system | Example track |  |  | ",
        "Size | H0, 16.5\u{a0}mm |  |  | ",
        "Radius | 360\u{a0}mm ± 0.5\u{a0}mm | Provisional | \
         Example track, geometry, 2026 | 30/11/2026",
        "Angle | 30° | Confirmed | Instructions of the turnouts, 3/2025 | 30/11/2026",
    ];
    assert_eq!(window.facts(), facts);
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());
    assert_eq!(window.focused().as_deref(), Some("Details…"));
}

#[test]
fn unknown_and_inapplicable_values_are_told_apart() {
    let mut window = open("de-DE", Vec2::new(1200.0, 800.0));
    window.describe("WR");
    let facts = window.facts();
    let measures: Vec<_> = facts.iter().skip(4).map(String::as_str).collect();
    let expected = [
        "Länge | 230\u{a0}mm | Vorläufig | Example track, geometry, 2026 | 30.11.2026",
        "Weg bis zum Bogen | Trifft nicht zu |  |  | ",
        "Radius | Nicht bekannt |  |  | ",
        "Winkel | 15° | Bestätigt | Instructions of the turnouts, 3/2025 | 30.11.2026",
    ];
    assert_eq!(measures, expected);
}

#[test]
fn the_details_fit_the_smallest_window() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let mut window = open(language, smallest(scale.factor()));
            window.describe("BWL");
            window.dialog_fits(&format!("{language} {scale:?}"));
        }
    }
}

#[cfg(windows)]
#[test]
fn the_details_look_as_designed() {
    let mut window = open("de-DE", Vec2::new(1200.0, 800.0));
    window.describe("R360");
    draw_alone(|| window.harness.snapshot("article-details"));
}

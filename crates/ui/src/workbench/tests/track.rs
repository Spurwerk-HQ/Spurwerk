// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::Detection;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::FeedbackSupport;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Presence;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TurnoutPosition;
use spwk_testkit::api::Answers;

use super::operation::operate;
use super::*;

const FEEDBACK: FeedbackSupport = FeedbackSupport::Modules {
    modules: 4,
    contacts: 8,
};

fn turnout(number: u16) -> AccessoryAddress {
    AccessoryAddress::new(number).unwrap()
}

const fn input(module: u8, contact: u8) -> FeedbackInput {
    FeedbackInput { module, contact }
}

fn station() -> FakeStation {
    FakeStation::new(TrackPower::Off)
        .with_accessories()
        .with_feedback(FEEDBACK)
}

/// The workspace for operation with the panel called `panel` in front, on a track with power.
pub(super) fn open_panel(station: &FakeStation, panel: &'static str, start: Start) -> Window {
    let mut window = operate(station, TrackPowerSupport::Switched, start);
    let power = window.text("track-power");
    window.harness.get_by_label(&power).click();
    window.settle();
    window.open_tab(panel);
    window
}

impl Window {
    /// Brings the panel called `panel` to the front.
    pub(super) fn open_tab(&mut self, panel: &'static str) {
        let title = self.text(panel);
        let tab = self.harness.get_by_role_and_label(Role::Tab, &title);
        tab.scroll_to_me();
        self.settle();
        let tab = self.harness.get_by_role_and_label(Role::Tab, &title);
        assert!(
            self.harness.ctx.content_rect().contains_rect(tab.rect()),
            "{title}: {:?}",
            tab.rect()
        );
        tab.click();
        self.settle();
    }

    /// Enters the address of an accessory and adds it with the keyboard.
    fn add(&mut self, address: &str) {
        self.type_into(Role::TextInput, "accessory-address", address);
        self.press(Modifiers::NONE, Key::Enter);
        self.settle();
    }

    pub(super) fn type_into(&mut self, role: Role, id: &'static str, text: &str) {
        let label = self.text(id);
        let field = self.harness.get_by_role_and_label(role, &label);
        field.focus();
        self.harness.run();
        self.harness.event(Event::Text(text.to_owned()));
        self.harness.run();
    }

    /// Presses a button of the accessory with this address.
    fn press_button(&mut self, address: u16, label: &str) {
        let name = format!("Accessory {address}");
        let accessory = self.harness.get_by_role_and_label(Role::Group, &name);
        accessory.get_by_role_and_label(Role::Button, label).focus();
        self.harness.run();
        self.press(Modifiers::NONE, Key::Enter);
        self.settle();
    }

    /// Whether the accessory with this address shows `state`.
    fn shows(&self, address: u16, state: &str) -> bool {
        let name = format!("Accessory {address}");
        let accessory = self.harness.get_by_role_and_label(Role::Group, &name);
        accessory.query_by_value(state).is_some()
    }

    /// The rows of the table that are in view.
    pub(super) fn rows(&self) -> Vec<String> {
        let rows = self.harness.query_all_by_role(Role::Row);
        rows.filter_map(|row| row.accesskit_node().label())
            .collect()
    }
}

#[test]
fn a_turnout_is_switched_by_its_address_and_shows_what_is_reported() {
    let station = station();
    let mut window = open_panel(&station, "panel-accessories", Start::default());
    window.add("5");
    assert!(window.shows(5, "Position unknown"));
    window.press_button(5, "Diverging");
    assert_eq!(
        station.position(turnout(5)),
        Some(TurnoutPosition::Diverging)
    );
    assert!(window.shows(5, "Reported: diverging"));

    station.set_answers(Answers::Never);
    window.press_button(5, "Straight");
    assert!(window.shows(5, "Reported: diverging, told: straight"));
}

#[test]
fn a_turnout_that_someone_else_sets_shows_it() {
    let station = station();
    let mut window = open_panel(&station, "panel-accessories", Start::default());
    window.add("2048");
    station.set_accessory_by_hand(turnout(2048), TurnoutPosition::Straight);
    window.settle();
    assert!(window.shows(2048, "Reported: straight"));
    window.press_button(2048, "Remove");
    let accessory = window.harness.query_by_label("Accessory 2048");
    assert!(accessory.is_none());
}

#[test]
fn accessories_wait_for_the_release_of_the_emergency_stop() {
    let station = station();
    let mut window = open_panel(&station, "panel-accessories", Start::default());
    window.add("5");
    window.harness.get_by_label("Emergency stop").click();
    window.settle();
    let notice = window.text("accessory-stopped");
    assert!(window.harness.query_by_value(&notice).is_some());
    let button = window
        .harness
        .get_by_role_and_label(Role::Button, "Straight");
    assert!(button.accesskit_node().is_disabled());
}

#[test]
fn an_accessory_is_added_once() {
    let station = station();
    let mut window = open_panel(&station, "panel-accessories", Start::default());
    window.add("5");
    window.add("5");
    let label = window.text("accessory-address");
    let field = window
        .harness
        .get_by_role_and_label(Role::TextInput, &label);
    let description = field.accesskit_node().description().unwrap();
    assert!(description.contains("Accessory 5 is already in the panel."));
}

#[test]
fn feedback_is_unknown_until_it_is_reported_and_follows_the_track() {
    let station = station();
    station.occupy(input(1, 2), Occupancy::Free);
    let mut window = open_panel(&station, "panel-feedback", Start::default());
    let rows = window.rows();
    assert_eq!(rows.first().unwrap(), "Input 1.1, Unknown");
    assert!(rows.contains(&"Input 1.2, Free".to_owned()));

    station.occupy(input(1, 2), Occupancy::Occupied);
    let detection = Detection {
        address: LocomotiveAddress::new(218).unwrap(),
        input: Some(input(1, 2)),
    };
    station.detect(detection, Presence::Here);
    window.settle();
    let rows = window.rows();
    let locomotive = "Locomotive 218, At input 1.2";
    assert_eq!(rows.first().unwrap(), locomotive);
    assert!(rows.contains(&"Input 1.2, Occupied".to_owned()));

    station.detect(detection, Presence::Gone);
    window.settle();
    assert!(!window.rows().contains(&locomotive.to_owned()));
}

#[test]
fn feedback_can_be_filtered_and_sorted() {
    let station = station();
    for contact in [3, 5] {
        station.occupy(input(4, contact), Occupancy::Occupied);
    }
    station.occupy(input(2, 1), Occupancy::Occupied);
    let mut window = open_panel(&station, "panel-feedback", Start::default());
    window.type_into(Role::SearchInput, "feedback-search", "4. occupied");
    let filtered = ["Input 4.3, Occupied", "Input 4.5, Occupied"];
    assert_eq!(window.rows(), filtered);

    window.press(Modifiers::NONE, Key::Escape);
    window.harness.get_by_label("State").click();
    window.settle();
    assert_eq!(window.rows().first().unwrap(), "Input 2.1, Occupied");

    window.type_into(Role::SearchInput, "feedback-search", "nothing");
    let text = window.text("feedback-no-match");
    assert!(window.harness.query_by_value(&text).is_some());
}

#[test]
fn panels_say_what_no_command_station_offers() {
    let station = FakeStation::new(TrackPower::Off);
    for (panel, text) in [
        ("panel-accessories", "accessory-no-station"),
        ("panel-feedback", "feedback-no-station"),
    ] {
        let window = open_panel(&station, panel, Start::default());
        let text = window.text(text);
        assert!(window.harness.query_by_value(&text).is_some());
    }
}

#[test]
fn the_focused_address_stays_between_the_safety_controls_and_the_status_bar() {
    let start = Start {
        size: smallest(2.0),
        ..Start::default()
    };
    let mut window = open_panel(&station(), "panel-accessories", start);
    let address = window.text("accessory-address");
    window
        .harness
        .get_by_role_and_label(Role::TextInput, &address)
        .focus();
    window.settle();
    let field = window
        .harness
        .get_by_role_and_label(Role::TextInput, &address)
        .rect();
    let status = window.harness.get_by_role(Role::Status).rect();
    let stop = window
        .harness
        .get_by_label(&window.text("emergency-stop"))
        .rect();
    assert!(field.top() >= stop.bottom(), "{field:?} {stop:?}");
    assert!(field.bottom() <= status.top(), "{field:?} {status:?}");
}

#[test]
fn both_panels_fit_into_the_width_of_the_smallest_window() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            for (panel, parts) in [
                (
                    "panel-accessories",
                    ["accessory-straight", "accessory-diverging"],
                ),
                ("panel-feedback", ["feedback-search", "feedback-state"]),
            ] {
                let start = Start {
                    preferences: in_language(language),
                    size: smallest(scale.factor()),
                    ..Start::default()
                };
                let mut window = open_panel(&station(), panel, start);
                if panel == "panel-accessories" {
                    window.add("5");
                }
                let title = window.text(panel);
                let place = window
                    .harness
                    .get_by_role_and_label(Role::Group, &title)
                    .rect();
                for part in parts {
                    let label = window.text(part);
                    let part = window.harness.get_by_label(&label).rect();
                    assert!(
                        place.x_range().contains(part.left())
                            && place.x_range().contains(part.right()),
                        "{language} {scale:?} {label}: {part:?} in {place:?}"
                    );
                }
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn accessories_and_feedback_look() {
    let station = station();
    station.occupy(input(1, 2), Occupancy::Occupied);
    station.occupy(input(1, 3), Occupancy::Free);
    let detection = Detection {
        address: LocomotiveAddress::new(218).unwrap(),
        input: Some(input(1, 2)),
    };
    station.detect(detection, Presence::Here);
    let start = Start {
        size: Vec2::new(1100.0, 760.0),
        ..Start::default()
    };
    let mut window = open_panel(&station, "panel-accessories", start);
    window.add("5");
    window.press_button(5, "Diverging");
    window.add("12");
    draw_alone(|| window.harness.snapshot("accessories"));
    window.open_tab("panel-feedback");
    draw_alone(|| window.harness.snapshot("feedback"));
}

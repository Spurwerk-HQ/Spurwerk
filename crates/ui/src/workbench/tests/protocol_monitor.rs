// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::path::PathBuf;
use std::time::Duration;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::MessageDirection;
use spwk_hal::api::TrackPower;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::Place;
use spwk_shared_kernel::api::Timestamp;

use super::project::HOME;
use super::track::open_panel;
use super::*;
use crate::message_desk::MonitorEntry;
use crate::message_desk::NotedMessage;
use crate::message_desk::Watching;
use crate::record_store::RecordProblem;

const PANEL: &str = "panel-monitor";

fn message(connection: u16, millis: u64, direction: MessageDirection, text: &str) -> MonitorEntry {
    MonitorEntry::Message(NotedMessage {
        connection: ConnectionId::new(connection),
        at: Timestamp::from_start(Duration::from_millis(millis)),
        direction,
        text: text.to_owned(),
    })
}

/// The monitor with three entries, one of them a gap.
fn open(start: Start) -> Window {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = open_panel(&station, PANEL, start);
    let clear = window.text("monitor-clear");
    window.click(&clear);
    let answer = "Track power is on";
    for entry in [
        message(1, 12_345, MessageDirection::Sent, "Switch track power on"),
        MonitorEntry::Missed(3),
        message(1, 12_398, MessageDirection::Received, answer),
    ] {
        window.messages.add(entry);
    }
    window.settle();
    window
}

impl Window {
    /// Leads through the dialogs up to the file at `HOME`.
    fn save_messages(&mut self) {
        for label in ["monitor-save", "monitor-save-choose", "path-dialog-save"] {
            let label = self.text(label);
            self.click(&label);
        }
        self.settle();
    }
}

#[test]
fn messages_are_shown_with_time_direction_and_gaps_the_newest_first() {
    let window = open(Start::default());
    let expected = [
        "12.398, Received, Track power is on",
        "3 messages are missing: they came too fast.",
        "12.345, Sent, Switch track power on",
    ];
    assert_eq!(window.rows(), expected);
}

#[test]
fn what_the_backend_really_exchanges_is_shown() {
    let station = FakeStation::new(TrackPower::Off);
    let mut window = open_panel(&station, PANEL, Start::default());
    let power = window.text("track-power");
    window.harness.get_by_label(&power).click();
    window.settle();
    let rows = window.rows();
    assert!(rows.iter().any(|row| row.contains("Sent")), "{rows:?}");
    assert!(rows.iter().any(|row| row.contains("Received")), "{rows:?}");
}

#[test]
fn messages_are_recorded_only_while_the_panel_is_in_view_and_recording() {
    let mut window = open(Start::default());
    assert_eq!(window.messages.watching(), Watching::On);
    let record = window.text("monitor-record");
    window.harness.get_by_label(&record).click();
    window.settle();
    assert_eq!(window.messages.watching(), Watching::Off);
    window.harness.get_by_label(&record).click();
    window.settle();
    assert_eq!(window.messages.watching(), Watching::On);
    window.open_tab("panel-feedback");
    assert_eq!(window.messages.watching(), Watching::Off);
}

#[test]
fn the_filter_leaves_the_messages_that_match() {
    let mut window = open(Start::default());
    window.type_into(Role::SearchInput, "monitor-search", "received power");
    assert_eq!(window.rows(), ["12.398, Received, Track power is on"]);
    window.type_into(Role::SearchInput, "monitor-search", " nothing");
    let text = window.text("monitor-no-match");
    assert!(window.harness.query_by_value(&text).is_some());
}

#[test]
fn a_chosen_message_is_there_in_full() {
    let mut window = open(Start::default());
    let long = "Drive 218 forwards at step 42. ".repeat(20);
    let entry = message(1, 14_000, MessageDirection::Sent, &long);
    window.messages.add(entry);
    window.settle();
    let row = format!("14.000, Sent, {long}");
    assert!(window.harness.query_by_value(&row).is_none());
    window
        .harness
        .get_by_role_and_label(Role::GridCell, &long)
        .click_accesskit();
    window.settle();
    assert!(window.harness.query_by_value(&row).is_some());
}

#[test]
fn everything_is_saved_where_the_user_chose_after_saying_what_it_is() {
    let mut window = open(Start::default());
    window.type_into(Role::SearchInput, "monitor-search", "received");
    window
        .files
        .change(|content| content.found = Some(Ok(Place::Free)));
    let save = window.text("monitor-save");
    window.click(&save);
    let dialog = window.harness.get_by_role(Role::Dialog);
    let text = dialog.accesskit_node().description().unwrap_or_default();
    assert!(text.contains("all 3 recorded entries"), "{text}");
    assert!(text.contains("no passwords"), "{text}");
    assert_eq!(window.records.saved(), []);
    window.press(Modifiers::NONE, Key::Escape);
    assert!(!window.has_dialog());

    window.save_messages();
    let saved = window.records.saved();
    let [(file, record)] = saved.as_slice() else {
        panic!("{saved:?}");
    };
    let expected = PathBuf::from(HOME).join("Spurwerk messages.csv");
    assert_eq!(file.as_path(), expected);
    assert_eq!(record.entries.len(), 3);
    assert_eq!(
        record.connections[&ConnectionId::new(1)],
        "Station".to_owned()
    );
    let told = "Messages saved in Spurwerk messages.csv.";
    assert!(window.harness.query_by_value(told).is_some());
}

#[test]
fn a_file_that_is_not_written_is_told() {
    let mut window = open(Start::default());
    window
        .files
        .change(|content| content.found = Some(Ok(Place::Free)));
    window.records.fail(RecordProblem::NoSpace);
    window.save_messages();
    let told = "The messages were not saved: there is no space left for Spurwerk messages.csv. \
                Free some space or choose another drive.";
    assert!(window.harness.query_by_value(told).is_some());
}

#[test]
fn without_a_command_station_the_panel_says_so() {
    let mut window = Start::default().open();
    window.press(Modifiers::COMMAND, Key::Num5);
    window.open_tab(PANEL);
    let text = window.text("monitor-no-station");
    assert!(window.harness.query_by_value(&text).is_some());
}

#[test]
fn the_monitor_and_its_dialogs_fit_the_smallest_window() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let case = format!("{language} {scale:?}");
            let mut window = open(Start {
                preferences: in_language(language),
                size: smallest(scale.factor()),
                ..Start::default()
            });
            let title = window.text(PANEL);
            let panel = window
                .harness
                .get_by_role_and_label(Role::Group, &title)
                .rect();
            for part in [
                "monitor-record",
                "monitor-save",
                "monitor-clear",
                "monitor-search",
                "monitor-message",
            ] {
                let label = window.text(part);
                let part = window.harness.get_by_label(&label).rect();
                assert!(
                    panel.x_range().contains(part.left()) && panel.x_range().contains(part.right()),
                    "{case} {label}: {part:?} in {panel:?}"
                );
            }
            window
                .files
                .change(|content| content.found = Some(Err(FileError::NotFound)));
            let save = window.text("monitor-save");
            let save = window.harness.get_by_role_and_label(Role::Button, &save);
            save.focus();
            window.settle();
            window.press(Modifiers::NONE, Key::Enter);
            assert!(window.has_dialog(), "{case}");
            let dialog = window.harness.get_by_role(Role::Dialog).rect();
            let content = window.harness.ctx.content_rect();
            assert!(content.contains_rect(dialog), "{case}: {dialog:?}");
        }
    }
}

#[cfg(windows)]
#[test]
fn the_monitor_looks_as_designed() {
    let mut window = open(Start {
        size: Vec2::new(1100.0, 760.0),
        ..Start::default()
    });
    window
        .harness
        .get_by_role_and_label(Role::GridCell, "Received")
        .click_accesskit();
    window.settle();
    draw_alone(|| window.harness.snapshot("protocol-monitor"));
}

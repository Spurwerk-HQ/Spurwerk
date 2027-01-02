// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The record of the protocol monitor as CSV (`docs/spec/protocol-record/`): RFC 4180 in UTF-8
//! without a byte order mark (ADR-0013 rule 11).

use std::borrow::Cow;

use spwk_hal::api::MessageDirection;
use spwk_shared_kernel::api::Timestamp;
use spwk_ui::api::MessageRecord;
use spwk_ui::api::MonitorEntry;

const HEADER: [&str; 4] = ["time in s", "connection", "event", "message"];

const LINE_END: &str = "\r\n";

/// The whole file with `record`.
pub(crate) fn write(record: &MessageRecord) -> String {
    let mut file = String::new();
    add_record(&mut file, HEADER);
    for entry in &record.entries {
        match entry {
            MonitorEntry::Message(message) => {
                let name = record.connections.get(&message.connection);
                let event = match message.direction {
                    MessageDirection::Sent => "sent",
                    MessageDirection::Received => "received",
                };
                let name = name.map_or("", String::as_str);
                add_record(
                    &mut file,
                    [&*seconds(message.at), name, event, &message.text],
                );
            }
            MonitorEntry::Missed(count) => {
                add_record(&mut file, ["", "", "missed", &count.to_string()]);
            }
        }
    }
    file
}

/// The seconds from the start of the program, in milliseconds.
fn seconds(at: Timestamp) -> String {
    let elapsed = at.since(Timestamp::default());
    format!("{}.{:03}", elapsed.as_secs(), elapsed.subsec_millis())
}

fn add_record(file: &mut String, fields: [&str; HEADER.len()]) {
    let fields = fields.map(|field| {
        if field.contains([',', '"', '\r', '\n']) {
            Cow::Owned(format!("\"{}\"", field.replace('"', "\"\"")))
        } else {
            Cow::Borrowed(field)
        }
    });
    file.push_str(&fields.join(","));
    file.push_str(LINE_END);
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use spwk_hal::api::ConnectionId;
    use spwk_testkit::api::Specification;
    use spwk_ui::api::NotedMessage;

    use super::*;

    fn message(millis: u64, direction: MessageDirection, text: &str) -> MonitorEntry {
        MonitorEntry::Message(NotedMessage {
            connection: ConnectionId::new(1),
            at: Timestamp::from_start(Duration::from_millis(millis)),
            direction,
            text: text.to_owned(),
        })
    }

    #[test]
    fn the_published_example_is_what_the_code_writes() {
        let record = MessageRecord {
            connections: [(ConnectionId::new(1), "Cellar, left".to_owned())].into(),
            entries: vec![
                message(12_345, MessageDirection::Sent, "Track power on"),
                message(12_398, MessageDirection::Received, "Track power: \"on\""),
                MonitorEntry::Missed(17),
                message(75_004, MessageDirection::Received, "Input 1.3: occupied"),
            ],
        };
        let example = Specification::new("protocol-record");
        let written = write(&record);
        assert_eq!(example.check("1/examples/record.csv", &written), Ok(()));
    }

    #[test]
    fn a_line_break_stays_inside_its_field() {
        let record = MessageRecord {
            entries: vec![message(0, MessageDirection::Sent, "{\n}")],
            ..MessageRecord::default()
        };
        let expected = "time in s,connection,event,message\r\n0.000,,sent,\"{\n}\"\r\n";
        assert_eq!(write(&record), expected);
    }
}

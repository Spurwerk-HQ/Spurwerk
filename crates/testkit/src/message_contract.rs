// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules for what a backend tells the protocol monitor.

use std::sync::mpsc;
use std::sync::mpsc::Sender;

use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::Message;
use spwk_hal::api::MessageDirection;
use spwk_hal::api::MessageSink;
use spwk_hal::api::Sinks;
use spwk_hal::api::TrackPowerSupport;

use crate::backend_contract::ANSWER_LIMIT;
use crate::backend_contract::BackendFixture;
use crate::backend_contract::Collector;
use crate::backend_contract::send;
use crate::contract::Violation;
use crate::contract::expect;
use crate::fake_clock::FakeClock;
use crate::no_alarms::NoAlarms;

#[derive(Debug)]
struct Notes(Sender<(MessageDirection, String)>);

impl MessageSink for Notes {
    fn note(&self, message: Message<'_>) {
        // A backend may tell something after the suite is done with it.
        let _heard = self.0.send((message.direction, message.text.to_string()));
    }
}

/// A command and its answer both show in the protocol monitor, with a text.
pub(crate) fn check_messages<F: BackendFixture>(fixture: &F) -> Result<(), Violation> {
    let (events, _heard) = mpsc::channel();
    let (notes, received) = mpsc::channel();
    let sinks = Sinks {
        events: Box::new(Collector(events)),
        alarms: Box::new(NoAlarms),
        messages: Box::new(Notes(notes)),
    };
    let (mut backend, _lane) = fixture.connect(sinks, Box::new(FakeClock::default()));
    let sent = send(&mut backend, Command::ReportState);
    expect("the state can be asked for", &sent, &Ok(()))?;
    let mut expected = vec![MessageDirection::Sent];
    if backend.capabilities().track_power != TrackPowerSupport::None {
        expected.push(MessageDirection::Received);
    }
    for direction in expected {
        let is_noted = loop {
            match received.recv_timeout(ANSWER_LIMIT) {
                Ok((one, text)) if one == direction => break !text.is_empty(),
                Ok(_other) => {}
                Err(_ended) => break false,
            }
        };
        expect("the protocol monitor hears every message", &is_noted, &true)?;
    }
    Ok(())
}

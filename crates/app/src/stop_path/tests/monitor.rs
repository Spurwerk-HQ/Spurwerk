// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A protocol monitor that does not return.

use std::sync::mpsc::Receiver;

use spwk_hal::api::Message;
use spwk_hal::api::MessageDirection;
use spwk_hal::api::MessageSink;
use spwk_testkit::api::measure_alone;

use super::*;

/// Tells when it was given a sent message, and returns only when it is told to.
#[derive(Debug)]
struct SlowMonitor {
    entered: Sender<()>,
    resume: Receiver<()>,
}

impl MessageSink for SlowMonitor {
    fn note(&self, message: Message<'_>) {
        if message.direction == MessageDirection::Sent {
            // The test may be over.
            let _received = self.entered.send(());
            let _is_told = self.resume.recv_timeout(PATIENCE);
        }
    }
}

fn stop_beside_a_blocked_monitor() {
    let clock = SystemClock::new();
    let inbox = AlarmInbox::new(Arc::default());
    let station = FakeStation::new(TrackPower::On);
    let (alarm_sink, alarms) = inbox.sink(ConnectionId::new(1));
    let (entered, waiting) = mpsc::channel();
    let (resume, resumed) = mpsc::channel();
    let monitor = SlowMonitor {
        entered,
        resume: resumed,
    };
    let sinks = Sinks {
        events: Box::new(Deaf),
        alarms: alarm_sink,
        messages: Box::new(monitor),
    };
    let support = TrackPowerSupport::Switched;
    let (mut backend, lane) =
        FakeBackend::connect(station.clone(), support, Box::new(clock), sinks);
    let lane = Lane {
        name: "Station".to_owned(),
        alarms,
        watchdog: ConnectionWatchdog::None,
        writer: Box::new(lane),
    };
    thread::scope(|scope| {
        let started = StopPath::start(scope, clock, inbox, vec![lane]).unwrap();
        scope.spawn(move || send(&mut backend, Command::ReportState));
        waiting.recv_timeout(PATIENCE).unwrap();
        let at = clock.now();
        started.trigger.trigger(StopInput::Control);
        let end = Instant::now() + PATIENCE;
        while station.stops().is_empty() && Instant::now() < end {
            thread::sleep(Duration::from_millis(1));
        }
        // The monitor is still blocked here.
        let stops = station.stops();
        drop(resume);
        drop(started);
        assert!(stops[0].since(at) < LATENESS, "{stops:?}");
    });
}

#[test]
fn a_protocol_monitor_that_does_not_return_does_not_hold_the_stop_up() {
    measure_alone(stop_beside_a_blocked_monitor);
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A backend that never returns, as if a call into it hung.

use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::MutexGuard;

use spwk_hal::api::Backend;
use spwk_hal::api::Capabilities;
use spwk_hal::api::Command;
use spwk_hal::api::CommandNumber;
use spwk_hal::api::Refusal;
use spwk_hal::api::Ticket;
use spwk_hal::api::TrackPower;
use spwk_shared_kernel::api::Clock as _;
use spwk_shared_kernel::api::Timestamp;

use crate::operation::WiredBackend;
use crate::system_clock::SystemClock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    /// Calls pass.
    #[default]
    Free,
    /// The next call that switches the track power on hangs.
    Armed,
    /// A call hangs.
    Hanging,
    /// The call that hung goes on and has not returned.
    Resuming,
    /// Calls pass for good.
    Ended,
}

/// Lets calls into a backend hang; its clones are the same one.
#[derive(Clone, Debug)]
pub(super) struct Hang {
    state: Arc<(Mutex<Phase>, Condvar)>,
    /// When the last call went through.
    passed_at: Arc<Mutex<Option<Timestamp>>>,
    clock: SystemClock,
}

impl Hang {
    pub(super) fn new(clock: SystemClock) -> Self {
        Self {
            state: Arc::default(),
            passed_at: Arc::default(),
            clock,
        }
    }

    /// Puts itself in front of the backend.
    pub(super) fn wire(&self, (backend, lane): WiredBackend) -> WiredBackend {
        let hanging = HangingBackend {
            backend,
            hang: self.clone(),
        };
        (Box::new(hanging), lane)
    }

    /// Lets the next call hang that switches the track power on.
    pub(super) fn arm(&self) {
        *self.phase() = Phase::Armed;
    }

    /// When the last call went through.
    pub(super) fn passed_at(&self) -> Option<Timestamp> {
        *self.passed_at.lock().unwrap()
    }

    pub(super) fn is_hanging(&self) -> bool {
        *self.phase() == Phase::Hanging
    }

    /// Lets the call go on and every later one pass; the call has returned when this does.
    pub(super) fn end(&self) {
        let mut phase = self.phase();
        if *phase == Phase::Hanging {
            *phase = Phase::Resuming;
            self.state.1.notify_all();
        }
        while *phase == Phase::Resuming {
            phase = self.state.1.wait(phase).unwrap();
        }
        *phase = Phase::Ended;
    }

    fn pass(&self, command: Command) {
        let mut phase = self.phase();
        if *phase == Phase::Armed && command == Command::SwitchTrackPower(TrackPower::On) {
            *phase = Phase::Hanging;
        }
        while *phase == Phase::Hanging {
            phase = self.state.1.wait(phase).unwrap();
        }
        *self.passed_at.lock().unwrap() = Some(self.clock.now());
    }

    /// Notes that the call that hung has returned.
    fn finish(&self) {
        let mut phase = self.phase();
        if *phase == Phase::Resuming {
            *phase = Phase::Ended;
            self.state.1.notify_all();
        }
    }

    fn phase(&self) -> MutexGuard<'_, Phase> {
        self.state.0.lock().unwrap()
    }
}

#[derive(Debug)]
struct HangingBackend {
    backend: Box<dyn Backend>,
    hang: Hang,
}

impl Backend for HangingBackend {
    fn capabilities(&self) -> Capabilities {
        self.backend.capabilities()
    }

    fn ticket(&self) -> Option<Ticket> {
        self.backend.ticket()
    }

    fn send(&mut self, command: Command, ticket: Ticket) -> Result<CommandNumber, Refusal> {
        self.hang.pass(command);
        let result = self.backend.send(command, ticket);
        self.hang.finish();
        result
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;
    use std::sync::atomic::Ordering;
    use std::thread;
    use std::time::Duration;

    use spwk_hal::api::FrameGate;

    use super::*;

    /// A backend that takes its time for a command and notes when it is done.
    #[derive(Debug)]
    struct SlowBackend {
        gate: FrameGate,
        is_done: Arc<AtomicBool>,
    }

    impl Backend for SlowBackend {
        fn capabilities(&self) -> Capabilities {
            Capabilities::default()
        }

        fn ticket(&self) -> Option<Ticket> {
            self.gate.ticket()
        }

        fn send(&mut self, _command: Command, ticket: Ticket) -> Result<CommandNumber, Refusal> {
            thread::sleep(Duration::from_millis(20));
            self.is_done.store(true, Ordering::Release);
            self.gate.number(ticket).ok_or(Refusal::Stopped)
        }
    }

    #[test]
    fn the_end_waits_until_the_call_that_hung_has_returned() {
        let is_done = Arc::new(AtomicBool::new(false));
        let slow = SlowBackend {
            gate: FrameGate::default(),
            is_done: Arc::clone(&is_done),
        };
        let hang = Hang::new(SystemClock::new());
        let mut backend = HangingBackend {
            backend: Box::new(slow),
            hang: hang.clone(),
        };
        hang.arm();
        thread::scope(|scope| {
            scope.spawn(move || {
                let ticket = backend.ticket().unwrap();
                backend.send(Command::SwitchTrackPower(TrackPower::On), ticket)
            });
            while !hang.is_hanging() {
                thread::yield_now();
            }
            hang.end();
            assert!(is_done.load(Ordering::Acquire));
        });
    }
}

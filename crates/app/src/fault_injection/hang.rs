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
use spwk_hal::api::Refusal;
use spwk_shared_kernel::api::Clock as _;
use spwk_shared_kernel::api::Timestamp;

use crate::operation::WiredConnection;
use crate::system_clock::SystemClock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    /// Calls pass.
    #[default]
    Free,
    /// The next call hangs.
    Armed,
    /// A call hangs.
    Hanging,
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
    pub(super) fn wire(&self, (mut connection, lane): WiredConnection) -> WiredConnection {
        connection.backend = Box::new(HangingBackend {
            backend: connection.backend,
            hang: self.clone(),
        });
        (connection, lane)
    }

    /// Lets the next call hang.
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

    /// Lets the call go on and every later one pass.
    pub(super) fn end(&self) {
        *self.phase() = Phase::Ended;
        self.state.1.notify_all();
    }

    /// Ends the hang when the result is dropped.
    pub(super) fn end_with_this(&self) -> impl Drop {
        EndOfHang(self.clone())
    }

    fn pass(&self) {
        let mut phase = self.phase();
        if *phase == Phase::Armed {
            *phase = Phase::Hanging;
        }
        while *phase == Phase::Hanging {
            phase = self.state.1.wait(phase).unwrap();
        }
        *self.passed_at.lock().unwrap() = Some(self.clock.now());
    }

    fn phase(&self) -> MutexGuard<'_, Phase> {
        self.state.0.lock().unwrap()
    }
}

struct EndOfHang(Hang);

impl Drop for EndOfHang {
    fn drop(&mut self) {
        self.0.end();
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

    fn send(&mut self, command: Command) -> Result<(), Refusal> {
        self.hang.pass();
        self.backend.send(command)
    }
}

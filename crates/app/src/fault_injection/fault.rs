// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What is broken while a stop is measured.

use std::hint;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::thread;
use std::thread::Scope;
use std::time::Duration;

use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::SpeedStep;
use spwk_hal::api::TrackPower;
use spwk_runtime::api::DrivingRequest;
use spwk_runtime::api::Request;
use spwk_testkit::api::BackendFixture;
use spwk_testkit::api::QueueFlow;
use spwk_ui::api::OperationDesk as _;

use crate::fault_injection::hang::Hang;
use crate::runtime_thread::RuntimeThread;

/// How many commands go to a peer that takes in nothing, more than any queue holds.
const FLOOD: usize = 10_000;
/// The time that a slow peer takes for one command, far more than there are.
const SLOWNESS: Duration = Duration::from_millis(5);
/// How many busy threads every processor gets.
const LOAD: usize = 2;
const POLL: Duration = Duration::from_micros(200);

/// What is broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    /// The windows take in no state and give no sign of life.
    BlockedWindows,
    /// The runtime does not return from a call into the backend.
    HungRuntime,
    /// The inbox of the runtime and the queue of the backend are full.
    FullQueues,
    /// Every processor has more to do than it can.
    HighLoad,
    /// The peer is slower than the commands that it gets.
    SlowPeer,
    /// The queue writer stands still in the middle of the frame that switches the track power on.
    StalledFrame,
}

impl Fault {
    /// How many frames can be under way that reach the peer after the stop.
    pub(super) const fn begun_frames(self) -> usize {
        match self {
            Self::StalledFrame => 1,
            Self::BlockedWindows
            | Self::HungRuntime
            | Self::FullQueues
            | Self::HighLoad
            | Self::SlowPeer => 0,
        }
    }
}

/// A fault that lasts until it ends or is dropped.
#[derive(Debug)]
pub(super) struct Injection {
    is_ended: Arc<AtomicBool>,
}

impl Injection {
    /// Breaks something; the fault is in force when this returns.
    pub(super) fn start<'scope, F: BackendFixture>(
        scope: &'scope Scope<'scope, '_>,
        fault: Fault,
        peer: &F,
        hang: &Hang,
        runtime: &mut RuntimeThread,
    ) -> Self {
        let is_ended = Arc::new(AtomicBool::new(false));
        match fault {
            Fault::BlockedWindows => {}
            Fault::HungRuntime => hang_up(hang, runtime),
            Fault::FullQueues => {
                peer.set_queue(QueueFlow::Blocked);
                for _ in 0..FLOOD {
                    ask_to_start(runtime);
                }
                hang_up(hang, runtime);
                while runtime.ask(request(TrackPower::On)).is_ok() {}
            }
            Fault::HighLoad => {
                let processors = thread::available_parallelism().unwrap().get();
                for _ in 0..processors * LOAD {
                    let is_ended = Arc::clone(&is_ended);
                    scope.spawn(move || {
                        while !is_ended.load(Ordering::Relaxed) {
                            hint::spin_loop();
                        }
                    });
                }
            }
            Fault::SlowPeer => {
                peer.set_queue(QueueFlow::OnePer(SLOWNESS));
                for power in [TrackPower::On, TrackPower::Off]
                    .into_iter()
                    .cycle()
                    .take(FLOOD)
                {
                    let _taken = runtime.ask(request(power));
                }
            }
            Fault::StalledFrame => {
                // Only a change of the power makes a frame.
                let _taken = runtime.ask(request(TrackPower::Off));
                while peer.track_power() != TrackPower::Off {
                    thread::sleep(POLL);
                }
                peer.set_queue(QueueFlow::Stalled);
                let passed_at = hang.passed_at();
                let _taken = runtime.ask(request(TrackPower::On));
                while hang.passed_at() == passed_at {
                    thread::sleep(POLL);
                }
            }
        }
        // They wait while the runtime hangs, and are under way otherwise.
        ask_to_start(runtime);
        Self { is_ended }
    }

    /// Ends what the injection itself runs.
    pub(super) fn end(self) {
        drop(self);
    }
}

impl Drop for Injection {
    fn drop(&mut self) {
        self.is_ended.store(true, Ordering::Relaxed);
    }
}

/// Lets a call of the runtime into the backend hang, right after one that went through: the last
/// sign of life of the runtime comes between them.
fn hang_up(hang: &Hang, runtime: &mut RuntimeThread) {
    let passed_at = hang.passed_at();
    ask_until(runtime, || hang.passed_at() > passed_at);
    hang.arm();
    ask_until(runtime, || hang.is_hanging());
}

fn ask_until(runtime: &mut RuntimeThread, is_reached: impl Fn() -> bool) {
    let mut powers = [TrackPower::Off, TrackPower::On].into_iter().cycle();
    while !is_reached() {
        let _taken = powers.next().map(|power| runtime.ask(request(power)));
        thread::sleep(POLL);
    }
}

/// Asks for what an emergency stop has to void.
fn ask_to_start(runtime: &mut RuntimeThread) {
    for request in [drive(), request(TrackPower::On)] {
        let _taken = runtime.ask(request);
    }
}

/// The locomotive that drives when the stop comes.
pub(super) fn locomotive() -> LocomotiveAddress {
    LocomotiveAddress::new(3).unwrap()
}

/// The speed that it is asked for.
pub(super) fn speed() -> SpeedStep {
    SpeedStep::new(40).unwrap()
}

pub(super) fn drive() -> Request {
    Request::Drive(locomotive(), DrivingRequest::SetSpeed(speed()))
}

const fn request(power: TrackPower) -> Request {
    Request::SwitchTrackPower(power)
}

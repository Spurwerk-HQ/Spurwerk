// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Quitting through the question of the main window.

use std::thread;
use std::time::Duration;

use spwk_emergency_stop::api::Stop;
use spwk_emergency_stop::api::StopCause;
use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::TrackPower;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::LayoutPower;
use spwk_shared_kernel::api::Clock as _;
use spwk_shared_kernel::api::Timestamp;
use spwk_testkit::api::QueueFlow;
use spwk_ui::api::OperationDesk as _;

use crate::fault_injection::Failure;
use crate::fault_injection::Peer;
use crate::fault_injection::fault::Fault;
use crate::fault_injection::fault::Injection;
use crate::fault_injection::hang::Hang;
use crate::fault_injection::rig::AFTERMATH;
use crate::fault_injection::rig::LONG_AFTERMATH;
use crate::fault_injection::rig::Running;
use crate::fault_injection::rig::connect;
use crate::fault_injection::rig::layout;
use crate::fault_injection::rig::plug;
use crate::fault_injection::wait_until;
use crate::fault_injection::window::Answer;
use crate::fault_injection::window::Closing;
use crate::fault_injection::window::Resources;
use crate::fault_injection::window::Window;
use crate::operation;
use crate::system_clock::SystemClock;

/// What the program knows of the layout when the user quits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fault_injection) enum Situation {
    /// Every track has power, and a locomotive drives.
    Running,
    /// No command station has said anything yet.
    Unknown,
}

/// Who must trigger the first stop while the window asks.
#[derive(Clone, Copy, Debug)]
pub(in crate::fault_injection) enum Question {
    Confirm {
        situation: Situation,
        fault: Option<Fault>,
    },
    Unanswered,
}

/// The runtime must be able to return before the operation ends, also on failure.
struct Restore<'a, F: Peer> {
    peers: [&'a F; 2],
    hang: &'a Hang,
}

impl<F: Peer> Drop for Restore<'_, F> {
    fn drop(&mut self) {
        self.peers[0].set_queue(QueueFlow::Free);
        self.hang.end();
        for peer in self.peers {
            peer.restore();
        }
    }
}

/// Measures the stop at both peers from confirmation or the runtime watchdog deadline.
pub(in crate::fault_injection) fn quit<F: Peer>(
    peers: [&F; 2],
    question: Question,
) -> Result<Duration, Failure> {
    let (situation, fault) = match question {
        Question::Confirm { situation, fault } => (situation, fault),
        Question::Unanswered => (Situation::Running, Some(Fault::HungRuntime)),
    };
    let resources = Resources::load();
    let clock = SystemClock::new();
    let hang = Hang::new(clock);
    if situation == Situation::Unknown {
        for peer in peers {
            peer.hang();
        }
    }
    let plugs = vec![
        plug(1, |sinks| hang.wire(connect(peers[0], sinks, clock))),
        plug(2, |sinks| connect(peers[1], sinks, clock)),
    ];
    let outcome = operation::run(clock, plugs, |scope, mut operation| {
        let injection = prepare(peers, situation, &mut operation).and_then(|()| {
            let mut inject =
                |fault| Injection::start(scope, fault, peers[0], &hang, &mut operation.runtime);
            match fault {
                None | Some(Fault::HungRuntime) => Ok(None),
                Some(other) => inject(other).map(Some),
            }
        });
        let (_end, open) = resources.attach(operation);
        let restore = Restore { peers, hang: &hang };
        let injection = injection?;
        let mut window = open();
        if fault == Some(Fault::HungRuntime) {
            window.pause(&hang)?;
        }
        let closing = window.close();
        if window.first_stop().is_some() || peers.into_iter().any(|peer| !peer.stops().is_empty()) {
            return Err(Failure::BeforeAnswer(while_asking(&mut window)?));
        }
        if closing != Closing::Asked {
            return Err(Failure::WrongQuestion);
        }

        let (expected, earliest) = match question {
            Question::Confirm { .. } => {
                let answered_at = clock.now();
                window.answer(Answer::Stop);
                (StopCause::Input(StopInput::Quit), answered_at)
            }
            Question::Unanswered => {
                let last = hang.passed_at().ok_or(Failure::NoFault)?;
                let runtime = Watched::Runtime;
                (StopCause::Silence(runtime), last.after(runtime.limit()))
            }
        };
        let latency = measure(peers, situation, earliest)?;
        drop(injection);
        drop(restore);

        let observed = match question {
            Question::Confirm { .. } => {
                wait_until(|| window.wants_to_close(), Failure::WrongEnd)?;
                window.first_stop().ok_or(Failure::Lost)?
            }
            Question::Unanswered => while_asking(&mut window)?,
        };
        if observed.cause != expected || observed.at < earliest {
            return Err(Failure::WrongStop {
                expected,
                earliest,
                observed,
            });
        }
        layout::expect_rest(peers)?;
        Ok(latency)
    });
    outcome.unwrap()
}

/// Lets the user think better of quitting while the tracks of `peers` have `power`; without power
/// nobody asks, and the window closes at once. Nothing may stop the layout.
pub(in crate::fault_injection) fn stay<F: Peer>(
    peers: [&F; 2],
    power: TrackPower,
) -> Result<(), Failure> {
    let resources = Resources::load();
    let clock = SystemClock::new();
    let plugs = vec![
        plug(1, |sinks| connect(peers[0], sinks, clock)),
        plug(2, |sinks| connect(peers[1], sinks, clock)),
    ];
    let outcome = operation::run(clock, plugs, |_, mut operation| {
        match power {
            TrackPower::On => layout::start_train(peers, &mut operation)?,
            TrackPower::Off => {
                let is_off = || layout::track_power(&mut operation) == LayoutPower::Off;
                wait_until(is_off, Failure::NoStart)?;
            }
        }
        let (_end, open) = resources.attach(operation);
        let mut window = open();
        let expected = match power {
            TrackPower::On => Closing::Asked,
            TrackPower::Off => Closing::Free,
        };
        if window.close() != expected {
            return Err(Failure::WrongQuestion);
        }
        if power == TrackPower::On {
            window.answer(Answer::Stay);
        }
        thread::sleep(LONG_AFTERMATH);
        let is_untouched = |peer: &F| peer.track_power() == power && peer.stops().is_empty();
        if window.wants_to_close() {
            return Err(Failure::WrongEnd);
        }
        if peers.into_iter().all(is_untouched) {
            Ok(())
        } else {
            Err(Failure::Unwanted)
        }
    });
    outcome.unwrap()
}

/// Waits until the layout is in `situation`.
fn prepare<F: Peer>(
    peers: [&F; 2],
    situation: Situation,
    operation: &mut Running,
) -> Result<(), Failure> {
    match situation {
        Situation::Running => layout::start_train(peers, operation),
        Situation::Unknown => {
            let is_unknown = |one: &ConnectionState| one.track_power.is_none();
            let has_no_word = || {
                let connections = &operation.runtime.snapshot().connections;
                !connections.is_empty() && connections.iter().all(is_unknown)
            };
            wait_until(has_no_word, Failure::NoStart)
        }
    }
}

/// Reads the first stop as the window sees it, without answering the question.
fn while_asking(window: &mut Window) -> Result<Stop, Failure> {
    let mut closed = false;
    let received = || {
        if window.first_stop().is_none() {
            closed = window.wants_to_close();
        }
        closed || window.first_stop().is_some()
    };
    wait_until(received, Failure::Lost)?;
    if closed {
        return Err(Failure::WrongEnd);
    }
    window.first_stop().ok_or(Failure::Lost)
}

fn measure<F: Peer>(
    peers: [&F; 2],
    situation: Situation,
    cause: Timestamp,
) -> Result<Duration, Failure> {
    let mut latency = Duration::ZERO;
    for peer in peers {
        latency = latency.max(layout::arrival(peer, 0, cause)?);
        if situation == Situation::Running {
            latency = latency.max(layout::effect(peer, cause)?);
        }
    }
    thread::sleep(AFTERMATH);
    layout::expect_no_command(&peers)?;
    Ok(latency)
}

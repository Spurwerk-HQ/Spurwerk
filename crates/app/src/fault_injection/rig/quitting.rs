// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Quitting through the question of the main window.

use std::thread;
use std::time::Duration;

use spwk_hal::api::TrackPower;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::LayoutPower;
use spwk_shared_kernel::api::Clock as _;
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

/// Quits while the layout of `peers` is in `situation` and `fault` is broken, and agrees to stop.
///
/// Returns the longest time from the click on the answer until a command station had taken the stop
/// in and, where it does what it is told, until its track had no power.
pub(in crate::fault_injection) fn quit<F: Peer>(
    peers: [&F; 2],
    situation: Situation,
    fault: Option<Fault>,
) -> Result<Duration, Failure> {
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
    let repair = || {
        peers[0].set_queue(QueueFlow::Free);
        hang.end();
        for peer in peers {
            peer.restore();
        }
    };
    let outcome = operation::run(clock, plugs, |scope, mut operation| {
        let injection = prepare(peers, situation, &mut operation).and_then(|()| {
            let inject =
                |fault| Injection::start(scope, fault, peers[0], &hang, &mut operation.runtime);
            fault.map(inject).transpose()
        });
        let mut window = Window::open(operation);
        let latency = injection.and_then(|injection| {
            let latency = stop(peers, situation, clock, &mut window);
            drop(injection);
            latency
        });
        repair();
        let latency = latency?;
        let is_closed = || window.wants_to_close();
        wait_until(is_closed, Failure::WrongEnd)?;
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
        let mut window = Window::open(operation);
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

/// Closes the window, agrees to stop the layout and follows the stop to `peers`.
fn stop<F: Peer>(
    peers: [&F; 2],
    situation: Situation,
    clock: SystemClock,
    window: &mut Window,
) -> Result<Duration, Failure> {
    if window.close() != Closing::Asked {
        return Err(Failure::WrongQuestion);
    }
    if peers.into_iter().any(|peer| !peer.stops().is_empty()) {
        return Err(Failure::Unwanted);
    }
    let answered_at = clock.now();
    window.answer(Answer::Stop);
    let mut latency = Duration::ZERO;
    for peer in peers {
        latency = latency.max(layout::arrival(peer, 0, answered_at)?);
        if situation == Situation::Running {
            latency = latency.max(layout::effect(peer, answered_at)?);
        }
    }
    thread::sleep(AFTERMATH);
    layout::expect_no_command(&peers)?;
    Ok(latency)
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The program with two command stations, one stop and what comes after it.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use spwk_emergency_stop::api::StopInput;
use spwk_emergency_stop::api::Watched;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::LocomotiveCommand;
use spwk_hal::api::Sinks;
use spwk_hal::api::TrackPower;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::DrivingRequest;
use spwk_runtime::api::LayoutPower;
use spwk_runtime::api::Request;
use spwk_runtime::api::StopKey;
use spwk_shared_kernel::api::Clock as _;
use spwk_shared_kernel::api::Timestamp;
use spwk_testkit::api::PeerFrame;
use spwk_testkit::api::QueueFlow;
use spwk_ui::api::OperationDesk as _;
use spwk_ui::api::StopDesk as _;
use spwk_ui::api::StopTrigger as _;
use spwk_ui::api::Supervision as _;

use crate::fault_injection::Cause;
use crate::fault_injection::Failure;
use crate::fault_injection::Peer;
use crate::fault_injection::Repair;
use crate::fault_injection::Scene;
use crate::fault_injection::Watch;
use crate::fault_injection::fault;
use crate::fault_injection::fault::Injection;
use crate::fault_injection::hang::Hang;
use crate::fault_injection::screen::Screen;
use crate::fault_injection::wait_until;
use crate::operation;
use crate::operation::Operation;
use crate::operation::Plug;
use crate::operation::WiredBackend;
use crate::runtime_thread::LayoutState;
use crate::session_end;
use crate::system_clock::SystemClock;

/// How long the peers are watched after a stop and after its release.
const AFTERMATH: Duration = Duration::from_millis(20);
const LONG_AFTERMATH: Duration = Duration::from_millis(250);

type Running = Operation<SystemClock>;

/// The program with its two command stations.
struct Rig<'a, F: Peer> {
    peers: [&'a F; 2],
    clock: SystemClock,
    /// What hangs between the program and the first one.
    hang: &'a Hang,
}

/// Runs the program with `peers`, whose tracks have power, breaks something at the first, causes a
/// stop and releases it. Returns the longest time that a command station waited for the stop: from
/// its cause, or from the return of a connection that was gone.
pub(super) fn measure<F: Peer>(
    peers: [&F; 2],
    scene: Scene,
    screen: &mut Screen,
) -> Result<Duration, Failure> {
    let clock = SystemClock::new();
    let hang = Hang::new(clock);
    let rig = Rig {
        peers,
        clock,
        hang: &hang,
    };
    if scene.cause == Cause::Quit {
        for peer in peers {
            peer.hang();
        }
    }
    let plugs = vec![
        plug(1, |sinks| {
            scene.sabotage.wire(&hang, connect(peers[0], sinks, clock))
        }),
        plug(2, |sinks| connect(peers[1], sinks, clock)),
    ];
    let outcome = operation::run(clock, plugs, |scope, mut operation| {
        let injection = rig.prepare(scene.cause, &mut operation).map(|()| {
            Injection::start(scope, scene.fault, peers[0], &hang, &mut operation.runtime)
        });
        let mut kept = Some(operation);
        let latency = injection.and_then(|injection| {
            let latency = rig.observe(scene, screen, &mut kept);
            injection.end();
            latency
        });
        // The program ends only once the runtime goes on, and every command station has confirmed
        // the stop or counts as lost.
        hang.end();
        if latency.is_err() {
            for peer in peers {
                peer.cut();
            }
        }
        latency
    });
    outcome.unwrap()
}

impl<F: Peer> Rig<'_, F> {
    /// Waits until the program knows the layout, and lets a locomotive drive where it can.
    fn prepare(&self, cause: Cause, operation: &mut Running) -> Result<(), Failure> {
        if cause == Cause::Quit {
            let is_unknown = |one: &ConnectionState| one.track_power.is_none();
            let has_no_word = || {
                let connections = &operation.runtime.snapshot().connections;
                !connections.is_empty() && connections.iter().all(is_unknown)
            };
            wait_until(has_no_word, Failure::NoStart)
        } else {
            start_train(self.peers, operation)
        }
    }

    /// Lets what was broken work again.
    fn repair(&self) {
        self.peers[0].set_queue(QueueFlow::Free);
        self.hang.end();
    }

    /// Causes the stop, follows it until after its release and measures it.
    fn observe(
        &self,
        scene: Scene,
        screen: &mut Screen,
        kept: &mut Option<Running>,
    ) -> Result<Duration, Failure> {
        let caused_at = self.cause_stop(scene.cause, screen, kept);
        let caused_at = caused_at.after(scene.cause.limit());
        let (reachable, absent) = scene.cause.split(&self.peers);
        let mut latency = Duration::ZERO;
        for peer in reachable {
            latency = latency.max(arrival(*peer, 0)?.since(caused_at));
        }

        if scene.repair == Repair::BeforeRelease {
            self.repair();
        }
        thread::sleep(AFTERMATH);
        expect_no_command(reachable)?;
        let Some(operation) = kept else {
            // The program has ended, and nobody can release the stop.
            return Ok(latency);
        };
        release(operation)?;
        self.repair();

        for peer in absent {
            let before = peer.stops().len();
            // One that hangs is still connected.
            peer.cut();
            let returned_at = self.clock.now();
            peer.restore();
            latency = latency.max(arrival(*peer, before)?.since(returned_at));
        }
        // A lost connection voids what waits, so it comes only after what may follow the release.
        thread::sleep(AFTERMATH);
        for peer in self.peers {
            peer.cut();
            peer.restore();
        }
        thread::sleep(match scene.watch {
            Watch::Short => AFTERMATH,
            Watch::Long => LONG_AFTERMATH,
        });
        expect_rest(self.peers)?;
        Ok(latency)
    }

    /// Causes the stop and returns when. The end of the program takes `kept`.
    fn cause_stop(
        &self,
        cause: Cause,
        screen: &mut Screen,
        kept: &mut Option<Running>,
    ) -> Timestamp {
        let clock = self.clock;
        let Some(operation) = kept.take_if(|_| cause == Cause::End) else {
            let at = clock.now();
            if let Some(operation) = kept {
                self.stop_through(cause, screen, operation);
            }
            return if cause == Cause::Silence(Watched::Runtime) {
                self.hang.passed_at().unwrap()
            } else {
                at
            };
        };
        // It waits for the runtime, which may hang until the stop has arrived.
        let (start, started) = mpsc::channel();
        thread::spawn(move || {
            start.send(clock.now()).unwrap();
            drop(operation);
        });
        started.recv().unwrap()
    }

    fn stop_through(&self, cause: Cause, screen: &mut Screen, operation: &Running) {
        let [first, second] = self.peers;
        let layout = operation.runtime.layout();
        match cause {
            Cause::Control if screen.press() => operation.trigger.trigger(StopInput::Control),
            Cause::Shortcut => operation.trigger.trigger(StopInput::Shortcut),
            Cause::Quit if layout.state() == LayoutState::MayRunOn => {
                operation.trigger.trigger(StopInput::Quit);
            }
            Cause::StopKey => first.press_stop_key(),
            Cause::SystemEnd => {
                // A peer that is slow or hangs may hold it up longer than the test waits.
                let _outcome =
                    session_end::stop_layout(&operation.trigger, &layout, StopInput::SystemEnd);
            }
            Cause::LostConnection => {
                // The injection may have switched it off.
                second.switch_by_hand(TrackPower::On);
                second.cut();
            }
            // The last sign of life.
            Cause::Silence(Watched::Windows) => operation.windows.beat(),
            Cause::Silence(Watched::Runtime) | Cause::End | Cause::Control | Cause::Quit => {}
        }
    }
}
impl Cause {
    /// How long the path waits before it counts this as a cause.
    const fn limit(self) -> Duration {
        if let Self::Silence(silent) = self {
            silent.limit()
        } else {
            Duration::ZERO
        }
    }

    /// Those of `peers` that the stop reaches, and those that answer only after its release.
    fn split<'a, F: Peer>(self, peers: &'a [&'a F; 2]) -> (&'a [&'a F], &'a [&'a F]) {
        if self == Self::LostConnection {
            peers.split_at(1)
        } else if self == Self::Quit {
            (peers, peers)
        } else {
            (peers, &[])
        }
    }
}

fn connect<F: Peer>(peer: &F, sinks: Sinks, clock: SystemClock) -> WiredBackend {
    let (backend, lane) = peer.connect(sinks, Box::new(clock));
    (Box::new(backend), Box::new(lane))
}

fn plug<'a>(id: u16, connect: impl FnOnce(Sinks) -> WiredBackend + 'a) -> Plug<'a> {
    Plug {
        id: ConnectionId::new(id),
        name: format!("Peer {id}"),
        stop_key: StopKey::default(),
        connect: Box::new(connect),
    }
}

fn track_power(operation: &mut Running) -> LayoutPower {
    operation.runtime.snapshot().track_power()
}

/// Gives every track power and lets a locomotive drive.
fn start_train<F: Peer>(peers: [&F; 2], operation: &mut Running) -> Result<(), Failure> {
    wait_until(
        || track_power(operation) == LayoutPower::Off,
        Failure::NoStart,
    )?;
    for peer in peers {
        peer.switch_by_hand(TrackPower::On);
    }
    wait_until(
        || track_power(operation) == LayoutPower::On,
        Failure::NoStart,
    )?;
    let follow = Request::Drive(fault::locomotive(), DrivingRequest::Follow);
    let _taken = operation.runtime.ask(follow);
    let is_known = |operation: &mut Running| {
        let mut connections = operation.runtime.snapshot().connections.iter();
        connections.any(|one| one.locomotives.iter().any(|one| one.motion.is_some()))
    };
    wait_until(|| is_known(operation), Failure::NoStart)?;
    let _taken = operation.runtime.ask(fault::drive());
    let is_driving = |peer: &F| peer.motion(fault::locomotive()).speed == fault::speed();
    wait_until(|| peers.into_iter().any(is_driving), Failure::NoStart)
}

/// When the first stop after `before` others arrived at `peer`.
fn arrival<F: Peer>(peer: &F, before: usize) -> Result<Timestamp, Failure> {
    wait_until(|| peer.stops().len() > before, Failure::Lost)?;
    peer.stops().get(before).copied().ok_or(Failure::Lost)
}

/// Releases every stop until none is left.
fn release(operation: &mut Running) -> Result<(), Failure> {
    wait_until(|| operation.stop.state().stop.is_some(), Failure::NoRelease)?;
    let is_released = || {
        // Whoever releases it does so in a window.
        operation.windows.beat();
        let stop = operation.stop.state().stop;
        if let Some(stop) = stop {
            operation.stop.release(stop.number);
        }
        stop.is_none()
    };
    wait_until(is_released, Failure::NoRelease)
}

/// What reached `peer` after the first stop.
fn frames_after_stop<F: Peer>(peer: &F) -> impl Iterator<Item = PeerFrame> {
    let is_before = |frame: &PeerFrame| *frame != PeerFrame::StopLocomotives;
    peer.frames().into_iter().skip_while(is_before)
}

/// No command at all follows a stop that is not released yet.
fn expect_no_command<F: Peer>(peers: &[&F]) -> Result<(), Failure> {
    let is_command = |frame| matches!(frame, PeerFrame::Command(_));
    let mut frames = peers.iter().flat_map(|peer| frames_after_stop(*peer));
    if frames.any(is_command) {
        return Err(Failure::CommandAfterStop);
    }
    Ok(())
}

/// Nothing that was asked for before the stop happens after its release: every track stays without
/// power and every locomotive stands.
fn expect_rest<F: Peer>(peers: [&F; 2]) -> Result<(), Failure> {
    let can_start = |frame| {
        matches!(
            frame,
            PeerFrame::Command(
                Command::SwitchTrackPower(TrackPower::On)
                    | Command::Accessory(..)
                    | Command::Locomotive(
                        _,
                        LocomotiveCommand::Drive(_) | LocomotiveCommand::Switch(..)
                    )
            )
        )
    };
    for peer in peers {
        let is_at_rest = peer.track_power() == TrackPower::Off
            && peer.motion(fault::locomotive()).speed != fault::speed();
        if !is_at_rest || frames_after_stop(peer).any(can_start) {
            return Err(Failure::CommandAfterRelease);
        }
    }
    Ok(())
}

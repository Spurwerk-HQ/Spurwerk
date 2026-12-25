// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A backend and what is known about its peer.

use std::collections::BTreeMap;

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::AccessoryCommand;
use spwk_hal::api::AccessorySupport;
use spwk_hal::api::Backend;
use spwk_hal::api::Command;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::Event;
use spwk_hal::api::LinkState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::LocomotiveCommand;
use spwk_hal::api::Refusal;
use spwk_hal::api::Report;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::WatchdogState;
use spwk_shared_kernel::api::Timestamp;

use crate::accessory::Accessory;
use crate::locomotive::Locomotive;
use crate::runtime::CONFIRMATION_LIMIT;
use crate::runtime::DrivingRequest;
use crate::snapshot::ConnectionState;
use crate::track_feedback::TrackFeedback;

/// Whether a stop key of a command station, or of a throttle plugged into it, is within reach.
///
/// Only the user knows (ADR-0032 rule 6).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StopKey {
    /// Nobody has confirmed it.
    #[default]
    Unconfirmed,
    /// The user has confirmed it.
    WithinReach,
}

/// A backend that the runtime takes over.
#[derive(Debug)]
pub struct Connection {
    /// Its ID in this session.
    pub id: ConnectionId,
    /// The name that the user gave it.
    pub name: String,
    /// Whether a stop key of its command station is within reach.
    pub stop_key: StopKey,
    /// The backend.
    pub backend: Box<dyn Backend>,
}

/// A command that the peer has not confirmed yet.
#[derive(Clone, Copy, Debug)]
struct Pending {
    power: TrackPower,
    deadline: Timestamp,
}

/// A connection in operation.
#[derive(Debug)]
pub(crate) struct Peer {
    connection: Connection,
    reported: Option<TrackPower>,
    pending: Option<Pending>,
    watchdog: Option<WatchdogState>,
    link: LinkState,
    /// When it is asked again for its state, because it could not be asked before.
    asks_at: Option<Timestamp>,
    locomotives: BTreeMap<LocomotiveAddress, Locomotive>,
    accessories: BTreeMap<AccessoryAddress, Accessory>,
    feedback: TrackFeedback,
}

impl Peer {
    pub(crate) fn new(connection: Connection) -> Self {
        Self {
            feedback: TrackFeedback::new(connection.backend.capabilities().feedback),
            connection,
            reported: None,
            pending: None,
            watchdog: None,
            link: LinkState::Up,
            asks_at: None,
            locomotives: BTreeMap::new(),
            accessories: BTreeMap::new(),
        }
    }

    pub(crate) const fn id(&self) -> ConnectionId {
        self.connection.id
    }

    pub(crate) fn state(&self) -> ConnectionState {
        ConnectionState {
            id: self.connection.id,
            name: self.connection.name.clone(),
            capabilities: self.connection.backend.capabilities(),
            track_power: self.reported,
            switching_to: self.pending.map(|pending| pending.power),
            connection_watchdog: self.watchdog,
            link: self.link,
            stop_key: self.connection.stop_key,
            locomotives: self.locomotives.values().map(Locomotive::state).collect(),
            accessories: self.accessories.values().map(Accessory::state).collect(),
            inputs: self.feedback.inputs(),
            detected: self.feedback.detected(),
        }
    }

    /// Switches the track power where the backend offers it, and waits for the answer until
    /// `deadline`. A lost peer is told nothing, so that nothing starts when it returns.
    pub(crate) fn switch(&mut self, power: TrackPower, deadline: Timestamp) {
        let support = self.connection.backend.capabilities().track_power;
        if support != TrackPowerSupport::Switched || self.link == LinkState::Lost {
            return;
        }
        let sent = self
            .connection
            .backend
            .send(Command::SwitchTrackPower(power));
        self.pending = sent.is_ok().then_some(Pending { power, deadline });
        // A stopped layout stays as it is; otherwise nobody knows what the peer does next.
        if sent.is_err_and(|refusal| refusal != Refusal::Stopped) {
            self.reported = None;
        }
    }

    /// Whether locomotives can be driven through it.
    pub(crate) fn drives(&self) -> bool {
        self.connection.backend.capabilities().driving != DrivingSupport::None
    }

    /// Does what was asked for a locomotive; one that nobody follows is not driven, and a lost
    /// peer is told nothing.
    pub(crate) fn drive(
        &mut self,
        address: LocomotiveAddress,
        request: DrivingRequest,
        now: Timestamp,
    ) {
        let backend = self.connection.backend.as_mut();
        let is_reachable = self.link == LinkState::Up;
        if request == DrivingRequest::Follow {
            self.locomotives.entry(address).or_insert_with(|| {
                let mut locomotive = Locomotive::new(address);
                if is_reachable {
                    locomotive.follow(backend, now);
                }
                locomotive
            });
            return;
        }
        let Some(locomotive) = self.locomotives.get_mut(&address) else {
            return;
        };
        if request == DrivingRequest::LetGo {
            if !locomotive.is_moving() {
                self.locomotives.remove(&address);
                // The reports of one that is still followed are for nobody.
                let _is_taken = is_reachable
                    && backend
                        .send(Command::Locomotive(address, LocomotiveCommand::LetGo))
                        .is_ok();
            }
            return;
        }
        if !is_reachable {
            return;
        }
        match request {
            DrivingRequest::Follow | DrivingRequest::LetGo => {}
            DrivingRequest::SetSpeed(speed) => locomotive.set_speed(speed, backend, now),
            DrivingRequest::Turn(direction) => locomotive.turn(direction, backend, now),
            DrivingRequest::Stop => locomotive.stop(backend, now),
            DrivingRequest::Switch(function, state) => {
                locomotive.switch((function, state), backend, now);
            }
        }
    }

    /// Whether accessories can be switched through it.
    pub(crate) fn has_accessories(&self) -> bool {
        self.connection.backend.capabilities().accessories != AccessorySupport::None
    }

    /// Does what was asked for an accessory; one that nobody follows is not set, and a lost peer
    /// is told nothing.
    pub(crate) fn switch_accessory(
        &mut self,
        address: AccessoryAddress,
        command: AccessoryCommand,
        now: Timestamp,
    ) {
        let backend = self.connection.backend.as_mut();
        let is_reachable = self.link == LinkState::Up;
        match command {
            AccessoryCommand::Follow => {
                self.accessories.entry(address).or_insert_with(|| {
                    let mut accessory = Accessory::new(address);
                    if is_reachable {
                        accessory.follow(backend, now);
                    }
                    accessory
                });
            }
            AccessoryCommand::LetGo => {
                let is_followed = self.accessories.remove(&address).is_some();
                // The reports of one that is still followed are for nobody.
                let _is_taken = is_followed
                    && is_reachable
                    && backend.send(Command::Accessory(address, command)).is_ok();
            }
            AccessoryCommand::Set(position) => {
                if is_reachable && let Some(accessory) = self.accessories.get_mut(&address) {
                    accessory.set(position, backend, now);
                }
            }
        }
    }

    pub(crate) fn hear(&mut self, Event { at, report }: Event) {
        match report {
            Report::TrackPower(power) => {
                self.reported = Some(power);
                self.pending.take_if(|pending| pending.power == power);
            }
            Report::ConnectionWatchdog(state) => self.watchdog = Some(state),
            Report::Stopped => {
                self.reported = Some(TrackPower::Off);
                self.pending = None;
                self.locomotives.values_mut().for_each(Locomotive::halt);
                self.accessories.values_mut().for_each(Accessory::halt);
            }
            Report::Link(link) => {
                self.link = link;
                self.pending = None;
                self.ask_again(at);
            }
            Report::Motion(address, motion) => {
                if let Some(locomotive) = self.locomotives.get_mut(&address) {
                    locomotive.hear_motion(motion, self.connection.backend.as_mut(), at);
                }
            }
            Report::Functions(address, functions) => {
                if let Some(locomotive) = self.locomotives.get_mut(&address) {
                    locomotive.hear_functions(functions);
                }
            }
            Report::Accessory(address, position) => {
                if let Some(accessory) = self.accessories.get_mut(&address) {
                    accessory.hear(position);
                }
            }
            Report::Occupancy(input, occupancy) => self.feedback.hear_occupancy(input, occupancy),
            Report::RailCom(detection, presence) => self.feedback.hear_railcom(detection, presence),
            _ => {}
        }
    }

    pub(crate) fn deadline(&self) -> Option<Timestamp> {
        let pending = self.pending.map(|pending| pending.deadline);
        let locomotives = self.locomotives.values();
        let locomotives = locomotives.filter_map(Locomotive::deadline);
        pending
            .into_iter()
            .chain(self.asks_at)
            .chain(locomotives)
            .chain(self.accessories.values().filter_map(Accessory::deadline))
            .min()
    }

    /// Gives up waiting for an answer that is overdue; nothing is known until the peer reports.
    pub(crate) fn pass_time(&mut self, now: Timestamp) {
        let is_overdue = self.pending.take_if(|pending| pending.deadline <= now);
        if is_overdue.is_some() || self.asks_at.is_some_and(|at| at <= now) {
            self.ask_for_state(now);
        }
        for locomotive in self.locomotives.values_mut() {
            locomotive.pass_time(self.connection.backend.as_mut(), now);
        }
        for accessory in self.accessories.values_mut() {
            accessory.pass_time(self.connection.backend.as_mut(), now);
        }
    }

    /// Forgets what was reported about it and everything behind it and asks for all of it.
    pub(crate) fn ask_again(&mut self, now: Timestamp) {
        self.ask_for_state(now);
        for locomotive in self.locomotives.values_mut() {
            if self.link == LinkState::Lost {
                locomotive.lose();
            } else {
                locomotive.follow(self.connection.backend.as_mut(), now);
            }
        }
        for accessory in self.accessories.values_mut() {
            if self.link == LinkState::Lost {
                accessory.lose();
            } else {
                accessory.follow(self.connection.backend.as_mut(), now);
            }
        }
    }

    /// Forgets what was reported and asks the peer for it, with its watchdog on where it has one.
    fn ask_for_state(&mut self, now: Timestamp) {
        self.reported = None;
        self.watchdog = None;
        self.feedback.forget();
        self.asks_at = None;
        if self.link == LinkState::Lost {
            return;
        }
        let backend = &mut self.connection.backend;
        if backend.capabilities().connection_watchdog != ConnectionWatchdog::None {
            // What becomes of it shows in the report that follows.
            let _is_taken = backend.send(Command::SwitchOnConnectionWatchdog).is_ok();
        }
        let asked = backend.send(Command::ReportState);
        let is_worth_repeating = asked.is_err_and(|refusal| refusal != Refusal::Unsupported);
        self.asks_at = is_worth_repeating.then(|| now.after(CONFIRMATION_LIMIT));
    }
}

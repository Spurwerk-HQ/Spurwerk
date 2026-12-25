// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A locomotive that is driven through a command station.

use std::collections::BTreeMap;
use std::time::Duration;

use spwk_hal::api::Command;
use spwk_hal::api::Direction;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::FunctionState;
use spwk_hal::api::Functions;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::LocomotiveCommand;
use spwk_hal::api::Motion;
use spwk_hal::api::Refusal;
use spwk_hal::api::SpeedStep;
use spwk_shared_kernel::api::Timestamp;

use crate::line::Line;
use crate::runtime::CONFIRMATION_LIMIT;
use crate::snapshot::LocomotiveState;

/// How long a new speed waits for the confirmation of the one before, so that a moved speed
/// control never fills the queue of the command station.
pub(crate) const DRIVE_PAUSE: Duration = Duration::from_millis(100);

/// What a locomotive was told and what is known about it.
#[derive(Debug)]
pub(crate) struct Locomotive {
    address: LocomotiveAddress,
    reported: Option<Motion>,
    functions: Functions,
    /// The last motion that it was told and that is not reported yet.
    told: Option<Told>,
    /// The motion that it is told next.
    wanted: Option<Motion>,
    /// The direction that it takes once it is told to stand.
    turning_to: Option<Direction>,
    /// When `wanted` and `turning_to` were asked for.
    asked_at: Timestamp,
    switching: BTreeMap<FunctionNumber, Switching>,
    /// When it is asked for again, because its motion is not known.
    asks_at: Option<Timestamp>,
}

#[derive(Clone, Copy, Debug)]
struct Told {
    /// How it moves then, or `None` for a stop while its direction is not known.
    motion: Option<Motion>,
    at: Timestamp,
    /// Whether another motion was reported since, so that someone else may have overridden it.
    is_overridden: bool,
}

impl Told {
    const fn new(motion: Option<Motion>, at: Timestamp) -> Self {
        Self {
            motion,
            at,
            is_overridden: false,
        }
    }

    fn is_confirmed_by(self, reported: Motion) -> bool {
        self.motion
            .map_or(reported.speed == SpeedStep::STOP, |told| told == reported)
    }
}

/// A function that was switched and is not reported yet.
#[derive(Clone, Copy, Debug)]
struct Switching {
    state: FunctionState,
    at: Timestamp,
}

impl Switching {
    fn deadline(self) -> Timestamp {
        self.at.after(CONFIRMATION_LIMIT)
    }
}

impl Locomotive {
    pub(crate) fn new(address: LocomotiveAddress) -> Self {
        Self {
            address,
            asked_at: Timestamp::default(),
            reported: None,
            functions: Functions::unknown(),
            told: None,
            wanted: None,
            turning_to: None,
            switching: BTreeMap::new(),
            asks_at: None,
        }
    }

    pub(crate) fn state(&self) -> LocomotiveState {
        let switching = self.switching.iter();
        LocomotiveState {
            address: self.address,
            motion: self.reported,
            target: self.target(),
            functions: self.functions,
            switching_to: switching.fold(Functions::default(), |functions, (number, one)| {
                functions.with(*number, one.state)
            }),
        }
    }

    /// The motion that it was asked for last, or the reported one.
    fn target(&self) -> Option<Motion> {
        let told = self.told.and_then(|told| told.motion);
        self.wanted.or(told).or(self.reported)
    }

    /// Whether it drives or is about to.
    pub(crate) fn is_moving(&self) -> bool {
        let told = self.told.and_then(|told| told.motion);
        let motions = [self.wanted, told, self.reported].into_iter().flatten();
        motions.map(|motion| motion.speed).max() > Some(SpeedStep::STOP)
    }

    /// Forgets everything and asks for its state again.
    pub(crate) fn follow(&mut self, line: &mut Line<'_>, now: Timestamp) {
        *self = Self::new(self.address);
        let asked = line.send(Command::Locomotive(self.address, LocomotiveCommand::Follow));
        let is_worth_repeating = asked != Err(Refusal::Unsupported);
        self.asks_at = is_worth_repeating.then(|| now.after(CONFIRMATION_LIMIT));
    }

    /// Forgets everything while the command station cannot be reached.
    pub(crate) fn lose(&mut self) {
        *self = Self::new(self.address);
    }

    /// Sets the speed in the present direction; nothing happens while the motion is not known.
    pub(crate) fn set_speed(&mut self, speed: SpeedStep, line: &mut Line<'_>, now: Timestamp) {
        if let Some(target) = self.target() {
            self.asked_at = now;
            self.turning_to = None;
            self.wanted = Some(Motion { speed, ..target });
            self.tell(line, now);
        }
    }

    /// Lets it take `direction`, after it was told to brake to a standstill.
    pub(crate) fn turn(&mut self, direction: Direction, line: &mut Line<'_>, now: Timestamp) {
        let Some(target) = self.target() else {
            return;
        };
        if target.direction == direction {
            self.turning_to = None;
            return;
        }
        self.asked_at = now;
        if self.is_moving() {
            self.turning_to = Some(direction);
            self.wanted = Some(target.stopped());
        } else {
            self.wanted = Some(Motion {
                direction,
                ..target
            });
        }
        self.tell(line, now);
    }

    /// Stops it at once, ahead of every speed that waits.
    pub(crate) fn stop(&mut self, line: &mut Line<'_>, now: Timestamp) {
        let motion = self.target().map(Motion::stopped);
        self.wanted = None;
        self.turning_to = None;
        let sent = line.send(Command::Locomotive(self.address, LocomotiveCommand::Stop));
        self.note(sent, Told::new(motion, now));
    }

    pub(crate) fn switch(
        &mut self,
        (function, state): (FunctionNumber, FunctionState),
        line: &mut Line<'_>,
        now: Timestamp,
    ) {
        let sent = line.send(Command::Locomotive(
            self.address,
            LocomotiveCommand::Switch(function, state),
        ));
        match sent {
            Ok(()) => {
                let switching = Switching { state, at: now };
                self.switching.insert(function, switching);
            }
            // It stays as it is.
            Err(Refusal::Stopped | Refusal::Unsupported) => {}
            Err(_) => self.functions = self.functions.without(function),
        }
    }

    /// Takes in what the command station said `at` this time, which may come from someone else who
    /// drives it. It says nothing about what the locomotive was told since.
    pub(crate) fn hear_motion(
        &mut self,
        motion: Motion,
        at: Timestamp,
        line: &mut Line<'_>,
        now: Timestamp,
    ) {
        self.reported = Some(motion);
        self.asks_at = None;
        self.told
            .take_if(|told| told.at <= at && told.is_confirmed_by(motion));
        if let Some(told) = &mut self.told {
            told.is_overridden |= told.at <= at;
        }
        if self.told.is_none() && self.wanted.is_none() && motion.speed == SpeedStep::STOP {
            let turn = |direction| Motion {
                direction,
                ..motion
            };
            self.wanted = self.turning_to.take().map(turn);
        }
        self.tell(line, now);
    }

    pub(crate) fn hear_functions(&mut self, functions: Functions, at: Timestamp) {
        self.functions = self.functions.updated(functions);
        self.switching
            .retain(|number, one| one.at > at || functions.state(*number) != Some(one.state));
    }

    /// The emergency stop was in effect `at` this time: it stood, and what was asked for until then
    /// is void.
    pub(crate) fn halt(&mut self, at: Timestamp) {
        self.reported = self.reported.map(Motion::stopped);
        self.told.take_if(|told| told.at <= at);
        self.switching.retain(|_, one| one.at > at);
        if self.asked_at <= at {
            self.wanted = None;
            self.turning_to = None;
        }
    }

    /// An emergency stop came in between: what was asked for before is void.
    pub(crate) fn void(&mut self) {
        self.told = None;
        self.wanted = None;
        self.turning_to = None;
        self.switching.clear();
    }

    pub(crate) fn deadline(&self) -> Option<Timestamp> {
        let told = self.told.map(|told| {
            let is_waiting = self.wanted.is_some();
            told.at.after(if is_waiting {
                DRIVE_PAUSE
            } else {
                CONFIRMATION_LIMIT
            })
        });
        let switching = self.switching.values().map(|one| one.deadline());
        told.into_iter().chain(self.asks_at).chain(switching).min()
    }

    /// Tells it a speed that has waited long enough, and gives up on what was not confirmed.
    pub(crate) fn pass_time(&mut self, line: &mut Line<'_>, now: Timestamp) {
        self.tell(line, now);
        let is_overdue = |told: Told| told.at.after(CONFIRMATION_LIMIT) <= now;
        self.told
            .take_if(|told| told.is_overridden && is_overdue(*told));
        let is_function_overdue = |one: &Switching| one.deadline() <= now;
        if self.told.is_some_and(is_overdue)
            || self.switching.values().any(is_function_overdue)
            || self.asks_at.is_some_and(|at| at <= now)
        {
            self.follow(line, now);
        }
    }

    /// Tells it what is wanted, unless the motion before may still be under way.
    fn tell(&mut self, line: &mut Line<'_>, now: Timestamp) {
        let is_free = self
            .told
            .is_none_or(|told| told.at.after(DRIVE_PAUSE) <= now);
        let Some(motion) = self.wanted.take_if(|_| is_free) else {
            return;
        };
        if self.told.is_none() && self.reported == Some(motion) {
            return;
        }
        let sent = line.send(Command::Locomotive(
            self.address,
            LocomotiveCommand::Drive(motion),
        ));
        self.note(sent, Told::new(Some(motion), now));
    }

    /// Remembers what it was told. After a refusal nobody knows how it goes on, except that a
    /// stopped layout stays as it is.
    fn note(&mut self, sent: Result<(), Refusal>, told: Told) {
        self.told = sent.is_ok().then_some(told);
        match sent {
            Ok(()) => {}
            Err(Refusal::Stopped) => self.turning_to = None,
            Err(_) => {
                let at = told.at;
                *self = Self::new(self.address);
                self.asks_at = Some(at.after(CONFIRMATION_LIMIT));
            }
        }
    }
}

#[cfg(test)]
mod tests;

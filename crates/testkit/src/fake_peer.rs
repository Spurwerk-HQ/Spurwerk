// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The command station in memory as a peer that a test controls.

use spwk_hal::api::AccessoryAddress;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::Functions;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::Occupancy;
use spwk_hal::api::Sinks;
use spwk_hal::api::TrackPower;
use spwk_hal::api::TrackPowerSupport;
use spwk_hal::api::TurnoutPosition;
use spwk_shared_kernel::api::Clock;
use spwk_shared_kernel::api::Timestamp;

use crate::backend_contract::BackendFixture;
use crate::fake_backend::Answers;
use crate::fake_backend::FakeBackend;
use crate::fake_backend::PeerFrame;
use crate::fake_backend::QueueFlow;
use crate::fake_backend::fake_lane::FakeLane;
use crate::fake_backend::fake_station::FakeStation;

/// A [`FakeStation`] whose backend offers `support`.
#[derive(Clone, Debug)]
pub struct FakePeer {
    /// The command station.
    pub station: FakeStation,
    /// What the backend offers for the track power.
    pub support: TrackPowerSupport,
}

impl BackendFixture for FakePeer {
    type Backend = FakeBackend;
    type Lane = FakeLane;

    fn connect(&self, sinks: Sinks, clock: Box<dyn Clock>) -> (FakeBackend, FakeLane) {
        FakeBackend::connect(self.station.clone(), self.support, clock, sinks)
    }

    fn track_power(&self) -> TrackPower {
        self.station.track_power()
    }

    fn power_changed_at(&self) -> Option<Timestamp> {
        self.station.power_changed_at()
    }

    fn motion(&self, address: LocomotiveAddress) -> Motion {
        self.station.motion(address)
    }

    fn functions(&self, address: LocomotiveAddress) -> Functions {
        self.station.functions(address)
    }

    fn drive_by_hand(&self, address: LocomotiveAddress, motion: Motion) {
        self.station.drive_by_hand(address, motion);
    }

    fn position(&self, address: AccessoryAddress) -> Option<TurnoutPosition> {
        self.station.position(address)
    }

    fn set_accessory_by_hand(&self, address: AccessoryAddress, position: TurnoutPosition) {
        self.station.set_accessory_by_hand(address, position);
    }

    fn occupy(&self, input: FeedbackInput, occupancy: Occupancy) {
        self.station.occupy(input, occupancy);
    }

    fn frames(&self) -> Vec<PeerFrame> {
        self.station.frames()
    }

    fn stops(&self) -> Vec<Timestamp> {
        self.station.stops()
    }

    fn answered_at(&self) -> Timestamp {
        self.station.answered_at()
    }

    fn switch_by_hand(&self, power: TrackPower) {
        self.station.switch_by_hand(power);
    }

    fn set_queue(&self, queue: QueueFlow) {
        self.station.set_queue(queue);
    }

    fn is_frame_stalled(&self) -> bool {
        self.station.is_frame_stalled()
    }

    fn hang(&self) {
        self.station.set_answers(Answers::Never);
    }

    fn press_stop_key(&self) {
        self.station.press_stop_key();
    }

    fn cut(&self) {
        self.station.cut();
    }

    /// It answers again, whether its cable was cut or it hung.
    fn restore(&self) {
        self.station.set_answers(Answers::AtOnce);
        self.station.restore();
    }
}

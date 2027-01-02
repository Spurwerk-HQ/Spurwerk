// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;
use std::time::Instant;

use spwk_emergency_stop::api::StopNumber;
use spwk_hal::api::Alarm;
use spwk_hal::api::AlarmKind;
use spwk_hal::api::Confirmation;
use spwk_hal::api::ConnectionId;
use spwk_hal::api::ConnectionWatchdog;
use spwk_hal::api::NotWritten;
use spwk_hal::api::TrackPower;
use spwk_shared_kernel::api::Timestamp;

use super::*;
use crate::stop_path::alarm_slots::AlarmSlots;
use crate::system_clock::SystemClock;

const PATIENCE: Duration = Duration::from_secs(10);

/// A lane that loses its connection, and whose stop is released, while the thread looks at the
/// first confirmation.
#[derive(Debug)]
struct LaneOfALostPeer {
    slots: Arc<Slots>,
    clock: SystemClock,
    /// How many stops it wrote.
    writes: Arc<AtomicUsize>,
    is_written_since_hold: bool,
    is_released: bool,
}

impl StopLane for LaneOfALostPeer {
    fn hold(&mut self) {
        self.is_written_since_hold = false;
    }

    fn is_clear(&self) -> bool {
        true
    }

    fn write_stop(&mut self) -> Result<(), NotWritten> {
        self.writes.fetch_add(1, Ordering::SeqCst);
        self.is_written_since_hold = true;
        Ok(())
    }

    fn confirmation(&self) -> Confirmation {
        if !self.is_written_since_hold {
            return Confirmation::Missing;
        }
        let slot = &self.slots.lanes[0];
        let is_first = self.writes.load(Ordering::SeqCst) == 1;
        if is_first && slot.epoch() == Epoch::default() {
            raise(
                slot,
                AlarmKind::ConnectionLost {
                    track_power: Some(TrackPower::Off),
                },
            );
            slot.hand(None);
        }
        Confirmation::Received
    }

    fn heard_at(&self) -> Timestamp {
        self.clock.now()
    }

    fn write_heartbeat(&mut self) -> Result<(), NotWritten> {
        Ok(())
    }

    fn release(&mut self) {
        assert!(!self.is_released, "only once");
        self.is_released = true;
    }
}

fn raise(slot: &LaneSlot, kind: AlarmKind) {
    let at = Timestamp::default();
    slot.alarms.raise(Alarm { at, kind });
}

fn wait_until(is_reached: impl Fn() -> bool) -> bool {
    let end = Instant::now() + PATIENCE;
    while !is_reached() && Instant::now() < end {
        thread::sleep(Duration::from_millis(1));
    }
    is_reached()
}

#[test]
fn a_confirmation_from_before_a_loss_does_not_settle_the_debt_to_the_peer() {
    let (latch, turns) = (Arc::default(), Arc::default());
    let alarms = AlarmSlots::new(ConnectionId::new(1), Arc::clone(&latch), Arc::clone(&turns));
    let lanes = [(ConnectionWatchdog::None, Arc::new(alarms))];
    let slots = Arc::new(Slots::new(latch, turns, lanes));
    let slot = &slots.lanes[0];
    slot.hand(Some(StopNumber::FIRST));
    let writes = Arc::<AtomicUsize>::default();
    let clock = SystemClock::new();
    let lane = LaneOfALostPeer {
        slots: Arc::clone(&slots),
        clock,
        writes: Arc::clone(&writes),
        is_written_since_hold: false,
        is_released: false,
    };
    let (is_lost, is_written_again, is_settled) = thread::scope(|scope| {
        scope.spawn(|| {
            slot.thread.register();
            run(Box::new(lane), slot, &slots, &clock);
        });
        let is_lost = wait_until(|| slot.is_settled());
        raise(slot, AlarmKind::ConnectionReturned);
        slot.follow_epoch();
        let is_written_again = wait_until(|| writes.load(Ordering::SeqCst) == 2);
        let is_settled = wait_until(|| slot.is_settled());
        slots.end();
        (is_lost, is_written_again, is_settled)
    });
    assert!(is_lost);
    assert!(is_written_again, "the peer that returned gets the stop");
    assert!(is_settled);
}

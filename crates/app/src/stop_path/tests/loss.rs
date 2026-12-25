// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a lost connection does.

use super::*;

#[test]
fn a_lost_command_station_stops_the_layout_and_gets_the_stop_when_it_returns() {
    let (lost, other) = (
        FakeStation::new(TrackPower::On),
        FakeStation::new(TrackPower::On),
    );
    with_path(&[&lost, &other], |mut started, mut backends| {
        lost.cut();
        let halfway = [LaneProgress::Lost, LaneProgress::Confirmed];
        wait_for(&mut started.path, |state| progress(state) == halfway);
        let stop = started.path.state().stop.unwrap();
        assert_eq!(stop.cause, StopCause::LostConnection(ConnectionId::new(1)));
        assert_eq!(lost.track_power(), TrackPower::On, "nothing reaches it");

        started.path.release(stop.number);
        wait_for(&mut started.path, is_released);
        assert_eq!(send(&mut backends[0], ON), Err(Refusal::Stopped));
        lost.restore();
        let end = Instant::now() + PATIENCE;
        while lost.track_power() != TrackPower::Off {
            assert!(Instant::now() < end, "{:?}", lost.frames());
            thread::sleep(Duration::from_millis(1));
        }
        assert_eq!(started.path.state().stop, None);
    });
}

#[test]
fn a_command_station_that_is_lost_without_track_power_stops_nothing() {
    let (lost, other) = (
        FakeStation::new(TrackPower::Off),
        FakeStation::new(TrackPower::On),
    );
    with_path(&[&lost, &other], |mut started, _backends| {
        lost.switch_by_hand(TrackPower::Off);
        lost.cut();
        thread::sleep(LATENESS);
        assert_eq!(started.path.state().stop, None);
        assert_eq!(other.track_power(), TrackPower::On);
    });
}

#[test]
fn a_command_that_waited_when_the_connection_was_lost_stays_void() {
    let station = FakeStation::new(TrackPower::Off);
    with_path(&[&station], |started, mut backends| {
        station.switch_by_hand(TrackPower::Off);
        station.set_queue(QueueFlow::Blocked);
        assert_eq!(send(&mut backends[0], ON), Ok(()));
        station.cut();
        station.set_queue(QueueFlow::Free);
        station.restore();
        station.settle();
        assert_eq!(send(&mut backends[0], Command::ReportState), Ok(()));
        assert_eq!(station.received(), [Command::ReportState]);
        assert_eq!(station.track_power(), TrackPower::Off);
        drop(started);
    });
}

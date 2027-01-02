// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

use spwk_hal::api::Direction;
use spwk_hal::api::DrivingSupport;
use spwk_hal::api::FunctionNumber;
use spwk_hal::api::FunctionState;
use spwk_hal::api::LocomotiveAddress;
use spwk_hal::api::Motion;
use spwk_hal::api::SpeedStep;
use spwk_hal::api::TrackPower;
use spwk_testkit::api::Answers;

use super::operation::operate;
use super::*;

fn number(number: u8) -> FunctionNumber {
    FunctionNumber::new(number).unwrap()
}

fn address(number: u16) -> LocomotiveAddress {
    LocomotiveAddress::new(number).unwrap()
}

fn motion(speed: u8, direction: Direction) -> Motion {
    let speed = SpeedStep::new(speed).unwrap();
    Motion { speed, direction }
}

fn station() -> FakeStation {
    let driving = DrivingSupport::ByAddress {
        last_function: number(28),
    };
    FakeStation::new(TrackPower::Off).with_driving(driving)
}

/// The workspace for operation with these locomotives, on a track with power.
fn driving(station: &FakeStation, locomotives: &[u16], start: Start) -> Window {
    let mut window = operate(station, TrackPowerSupport::Switched, start);
    let power = window.text("track-power");
    window.harness.get_by_label(&power).click();
    window.settle();
    for locomotive in locomotives {
        window.take(&locomotive.to_string());
    }
    window
}

impl Window {
    /// Enters `address` and asks for its throttle with the keyboard.
    fn take(&mut self, address: &str) {
        let label = self.text("throttle-address");
        let field = self.harness.get_by_role_and_label(Role::TextInput, &label);
        field.focus();
        self.harness.run();
        self.harness.event(Event::Text(address.to_owned()));
        self.harness.run();
        self.press(Modifiers::NONE, Key::Enter);
        self.settle();
    }

    /// Gives an element of the throttle called `throttle` the focus.
    fn go_to(&mut self, throttle: &str, role: Role, name: &str) {
        let throttle = self.harness.get_by_role_and_label(Role::Group, throttle);
        throttle.get_by_role_and_label(role, name).focus();
        self.harness.run();
    }

    fn hit(&mut self, key: Key) {
        self.press(Modifiers::NONE, key);
        self.settle();
    }

    /// The value of the speed control of `throttle` for assistive technology.
    fn speed_of(&self, throttle: &str) -> Option<String> {
        let throttle = self.harness.get_by_role_and_label(Role::Group, throttle);
        let speed = throttle.get_by_role_and_label(Role::Slider, "Speed");
        speed.accesskit_node().value()
    }

    /// What `throttle` says about why its locomotive does not drive.
    fn reason_of(&self, throttle: &str) -> Option<String> {
        let throttle = self.harness.get_by_role_and_label(Role::Group, throttle);
        throttle.accesskit_node().description()
    }
}

#[test]
fn several_throttles_drive_their_own_locomotives_with_the_keyboard() {
    let station = station();
    let mut window = driving(&station, &[3, 10_239], Start::default());
    window.go_to("Locomotive 3", Role::Slider, "Speed");
    window.hit(Key::PageUp);
    window.go_to("Locomotive 10239", Role::Slider, "Speed");
    window.hit(Key::ArrowLeft);
    window.hit(Key::ArrowUp);
    window.hit(Key::Num0);

    let forward = motion(13, Direction::Forward);
    let backward = motion(1, Direction::Reverse);
    assert_eq!(station.motion(address(3)), forward);
    assert_eq!(station.motion(address(10_239)), backward);
    let light = station.functions(address(10_239)).state(number(0));
    assert_eq!(light, Some(FunctionState::On));
    let value = window.speed_of("Locomotive 3");
    assert_eq!(value.as_deref(), Some("10 %, step 13 of 126"));

    window.hit(Key::Space);
    assert_eq!(station.motion(address(10_239)), backward.stopped());
    assert_eq!(station.motion(address(3)), forward);
}

#[test]
fn a_change_made_elsewhere_shows() {
    let station = station();
    let mut window = driving(&station, &[3], Start::default());
    station.drive_by_hand(address(3), motion(63, Direction::Reverse));
    let functions = station.functions(address(3));
    let functions = functions.with(number(2), FunctionState::On);
    station.switch_functions_by_hand(address(3), functions);
    window.settle();
    let value = window.speed_of("Locomotive 3");
    assert_eq!(value.as_deref(), Some("50 %, step 63 of 126"));
    for (role, name) in [(Role::RadioButton, "Reverse"), (Role::Button, "F2")] {
        let node = window.harness.get_by_role_and_label(role, name);
        assert_eq!(node.accesskit_node().toggled(), Some(Toggled::True));
    }
}

#[test]
fn a_throttle_says_why_its_locomotive_does_not_drive() {
    let station = station();
    let mut window = driving(&station, &[3], Start::default());
    assert_eq!(window.reason_of("Locomotive 3"), None);

    window.go_to("Locomotive 3", Role::Slider, "Speed");
    window.harness.get_by_label("Emergency stop").click();
    window.settle();
    let reason = window.reason_of("Locomotive 3").unwrap();
    assert!(reason.starts_with("The emergency stop is active."));
    window.go_to("Locomotive 3", Role::Slider, "Speed");
    window.hit(Key::PageUp);
    assert_eq!(station.motion(address(3)).speed, SpeedStep::STOP);

    let release = window.text("emergency-stop-release");
    window.harness.get_by_label(&release).click();
    window.settle();
    let reason = window.reason_of("Locomotive 3").unwrap();
    assert!(reason.starts_with("Track power is off"), "{reason}");
    assert_eq!(station.motion(address(3)).speed, SpeedStep::STOP);
}

#[test]
fn a_locomotive_that_is_not_reported_can_only_be_stopped() {
    let station = station();
    let mut window = driving(&station, &[], Start::default());
    station.set_answers(Answers::Never);
    window.take("3");
    let reason = window.reason_of("Locomotive 3").unwrap();
    assert!(reason.starts_with("The command station has not reported"));
    let value = window.speed_of("Locomotive 3");
    assert_eq!(value.as_deref(), Some("Speed unknown"));
    // A stop tells nothing about how it stood before.
    for _ in 0..2 {
        let speed = window.harness.get_by_role_and_label(Role::Slider, "Speed");
        assert!(speed.accesskit_node().is_disabled());
        let forward = window.harness.get_by_label("Forward");
        assert!(forward.accesskit_node().is_disabled());
        let stop = window.harness.get_by_role_and_label(Role::Button, "Stop");
        assert!(!stop.accesskit_node().is_disabled());
        stop.click();
        window.settle();
    }
}

#[test]
fn an_address_is_checked_before_it_gets_a_throttle() {
    let station = station();
    let mut window = driving(&station, &[3], Start::default());
    for (typed, error) in [
        ("0", "Enter a whole number from 1 to 10239."),
        ("10240", "Enter a whole number from 1 to 10239."),
        ("3", "Locomotive 3 already has a throttle."),
    ] {
        window.take(typed);
        let label = window.text("throttle-address");
        let field = window
            .harness
            .get_by_role_and_label(Role::TextInput, &label);
        let description = field.accesskit_node().description().unwrap();
        assert!(description.contains(error), "{typed}: {description}");
        window.press(Modifiers::COMMAND, Key::A);
    }
    window.take("4");
    window
        .harness
        .get_by_role_and_label(Role::Group, "Locomotive 4");
}

#[test]
fn a_locomotive_is_let_go_only_at_a_standstill() {
    let station = station();
    let mut window = driving(&station, &[3], Start::default());
    window.go_to("Locomotive 3", Role::Slider, "Speed");
    window.hit(Key::ArrowUp);
    let let_go = window.harness.get_by_label("Let go");
    assert!(let_go.accesskit_node().is_disabled());
    window.hit(Key::Home);
    window.go_to("Locomotive 3", Role::Button, "Let go");
    window.hit(Key::Enter);
    let throttle = window
        .harness
        .query_by_role_and_label(Role::Group, "Locomotive 3");
    assert!(throttle.is_none());
}

#[test]
fn without_a_command_station_that_drives_nothing_can_be_entered() {
    let station = FakeStation::new(TrackPower::Off);
    let window = operate(&station, TrackPowerSupport::Switched, Start::default());
    let text = window.text("throttle-no-station");
    window.harness.get_by_label(&text);
    let field = window.harness.query_by_role(Role::TextInput);
    assert!(field.is_none());
}

#[test]
fn a_throttle_fits_into_the_width_of_the_smallest_window() {
    for language in LANGUAGES {
        for scale in UiScale::STEPS {
            let station = station();
            let start = Start {
                preferences: in_language(language),
                size: smallest(scale.factor()),
                ..Start::default()
            };
            let mut window = driving(&station, &[3], start);
            let panel = window.text("panel-throttles");
            let panel = window
                .harness
                .get_by_role_and_label(Role::Group, &panel)
                .rect();
            let [name, functions] = ["throttle-speed", "throttle-functions"];
            for (role, id) in [
                (Role::Slider, name),
                (Role::RadioGroup, "throttle-direction"),
                (Role::Button, "throttle-stop"),
                (Role::Group, functions),
                (Role::Button, "throttle-let-go"),
            ] {
                let label = window.text(id);
                let part = window.harness.get_by_role_and_label(role, &label).rect();
                assert!(
                    panel.x_range().contains(part.left()) && panel.x_range().contains(part.right()),
                    "{language} {scale:?} {id}: {part:?} in {panel:?}"
                );
            }
            let label = window.text("throttle-stop");
            window
                .harness
                .get_by_role_and_label(Role::Button, &label)
                .focus();
            window.settle();
            let panel = window
                .harness
                .get_by_role_and_label(Role::Group, &window.text("panel-throttles"))
                .rect();
            let stop = window.harness.get_by_role_and_label(Role::Button, &label);
            assert!(
                stop.is_focused(),
                "{language} {scale:?} stop did not receive focus"
            );
            assert!(
                panel.contains_rect(stop.rect()),
                "{language} {scale:?} stop {:?} in {panel:?}",
                stop.rect()
            );
        }
    }
}

#[cfg(windows)]
#[test]
fn throttles_look() {
    let station = station();
    let start = Start {
        size: Vec2::new(1100.0, 760.0),
        ..Start::default()
    };
    let mut window = driving(&station, &[3, 218], start);
    window.go_to("Locomotive 3", Role::Slider, "Speed");
    window.hit(Key::PageUp);
    window.hit(Key::Num0);
    draw_alone(|| window.harness.snapshot("throttles"));
}

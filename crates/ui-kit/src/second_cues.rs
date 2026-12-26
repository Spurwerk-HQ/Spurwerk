// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tests that no state is told by its colour alone (R-UI-5; design system 02 §5 tests 5 and 6).

use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Shape;
use eframe::egui::Ui;
use eframe::egui::pos2;
use eframe::epaint::ColorMode;
use spwk_ports_platform::api::Marked;
use spwk_theme::api::Theme;

use crate::control_panel::SignalAspect;
use crate::control_panel::TrackState;
use crate::control_panel::paint_signal;
use crate::control_panel::paint_track;
use crate::kit::Kit;
use crate::platform::Platform;
use crate::pose::Pose;
use crate::safety::StopControl;
use crate::safety::StopState;
use crate::safety::TrackPower;
use crate::safety::TrackPowerControl;
use crate::safety::TrackPowerLabels;
use crate::slider::Slider;
use crate::status_symbol::Status;
use crate::status_symbol::paint_status;
use crate::switch::Switch;
use crate::test_kit;
use crate::toggle_button::ToggleButton;

mod colour_vision;

use colour_vision::Channels;
use colour_vision::Vision;

/// The least contrast by which two states are told apart without a pattern or a symbol.
const DISTINCT: f64 = 3.0;

const ENDS: [Pos2; 2] = [pos2(20.0, 100.0), pos2(200.0, 100.0)];
const CENTRE: Pos2 = pos2(100.0, 100.0);

/// What a state looks like.
struct Look {
    /// The shapes without their colours and the widths of their lines.
    form: Vec<String>,
    /// The colour of the shape on top, which is the one that carries the state.
    colour: Color32,
}

/// The five bundled themes with their names.
fn themes() -> Vec<(String, Theme)> {
    let dark = spwk_theme::api::default_theme().unwrap();
    let others = spwk_theme::api::bundled_themes(&dark).unwrap();
    let all = std::iter::once(&dark).chain(&others);
    all.map(|theme| (theme.id().to_owned(), theme.theme().clone()))
        .collect()
}

fn look(theme: &Theme, mut content: impl FnMut(&mut Ui, &Kit)) -> Look {
    let kit = Kit::new(theme.clone(), Platform::Windows);
    look_with(kit, &mut content)
}

fn look_with(kit: Kit, content: &mut dyn FnMut(&mut Ui, &Kit)) -> Look {
    let mut harness = test_kit::harness_with(kit, (), |ui, kit, ()| content(ui, kit));
    harness.run();
    let shapes = harness.output().shapes.iter();
    let mut parts = Vec::new();
    shapes.for_each(|clipped| add_parts(&clipped.shape, &mut parts));
    // The first part is the ground that the test lays below everything.
    parts.remove(0);
    let colour = parts.last().unwrap().1;
    let form = parts.into_iter().map(|(form, _)| form).collect();
    Look { form, colour }
}

/// Adds the form and the colour of what `shape` draws.
fn add_parts(shape: &Shape, parts: &mut Vec<(String, Color32)>) {
    let fill_or = |fill: Color32, line: Color32| if fill.a() == 0 { line } else { fill };
    match shape {
        Shape::Noop => {}
        Shape::Vec(shapes) => shapes.iter().for_each(|shape| add_parts(shape, parts)),
        Shape::Circle(circle) => parts.push((
            format!("circle {} {}", circle.center, circle.fill.a()),
            fill_or(circle.fill, circle.stroke.color),
        )),
        Shape::LineSegment { points, stroke } => {
            parts.push((format!("line {points:?}"), stroke.color));
        }
        Shape::Path(path) => {
            let ColorMode::Solid(line) = path.stroke.color else {
                panic!("a line without a colour of its own");
            };
            parts.push((
                format!("path {:?} {}", path.points, path.fill.a()),
                fill_or(path.fill, line),
            ));
        }
        Shape::Rect(rect) => {
            let is_line = rect.stroke.width > 0.0;
            parts.push((
                format!("rectangle {} {} {is_line}", rect.rect, rect.fill.a()),
                fill_or(rect.fill, rect.stroke.color),
            ));
        }
        Shape::Text(text) => parts.push((
            format!("text {} {}", text.pos, text.galley.text()),
            text.fallback_color,
        )),
        Shape::Ellipse(_)
        | Shape::Band(_)
        | Shape::Mesh(_)
        | Shape::QuadraticBezier(_)
        | Shape::CubicBezier(_)
        | Shape::Callback(_)
        | Shape::Clear(_) => panic!("a shape that these tests cannot compare: {shape:?}"),
    }
}

/// Fails where two of `states` differ in nothing but a colour that some viewers cannot tell apart.
fn assert_distinct<S: Copy + std::fmt::Debug>(
    states: &[S],
    mut paint: impl FnMut(&Painter, &Kit, S),
) {
    for (name, theme) in themes() {
        let looks: Vec<_> = states
            .iter()
            .map(|state| {
                let look = look(&theme, |ui, kit| paint(ui.painter(), kit, *state));
                (*state, look)
            })
            .collect();
        for (place, (first, look)) in looks.iter().enumerate() {
            for (second, other) in &looks[place + 1..] {
                if look.form != other.form {
                    continue;
                }
                for vision in Vision::ALL {
                    for channels in [Channels::Linear, Channels::Encoded] {
                        let seen = vision.of(look.colour, channels);
                        let contrast = seen.contrast_on(vision.of(other.colour, channels));
                        assert!(
                            contrast >= DISTINCT,
                            "{name}: {first:?} and {second:?} have {contrast:.2}:1 for {vision:?}, \
                             {channels:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn the_states_of_track_are_told_apart_in_every_vision() {
    let states = [
        TrackState::Free,
        TrackState::TrainRoute,
        TrackState::ShuntingRoute,
        TrackState::Occupied,
        TrackState::Unknown,
        TrackState::ShortCircuit,
    ];
    assert_distinct(&states, |painter, kit, state| {
        paint_track(painter, kit, ENDS, state);
    });
}

#[test]
fn every_aspect_and_status_has_a_form_of_its_own() {
    let theme = spwk_theme::api::dark().unwrap();
    let aspects = [
        SignalAspect::Stop,
        SignalAspect::Proceed,
        SignalAspect::Caution,
        SignalAspect::Shunting,
        SignalAspect::Unknown,
    ];
    let aspects = aspects.map(|aspect| {
        look(&theme, |ui, kit| {
            paint_signal(ui.painter(), kit, CENTRE, aspect);
        })
    });
    assert_own_forms(&aspects);
    let statuses = [Status::Error, Status::Warning, Status::Information];
    let statuses = statuses.map(|status| {
        look(&theme, |ui, kit| {
            paint_status(ui.painter(), kit, CENTRE, status);
        })
    });
    assert_own_forms(&statuses);
}

#[test]
fn the_controls_of_throttle_and_safety_show_state_and_focus_without_colour() {
    let labels = TrackPowerLabels {
        off: "Off",
        on: "On",
        switching_on: "Switching on",
        partly_on: "Partly on",
        unknown: "Unknown",
    };
    let powers = [
        TrackPower::Off,
        TrackPower::On,
        TrackPower::SwitchingOn,
        TrackPower::PartlyOn,
        TrackPower::Unknown,
    ];
    assert_states(&powers, |ui, kit, state| {
        TrackPowerControl::new("power", "Track power", labels, state).show(ui, kit);
    });
    assert_states(
        &[StopState::Idle, StopState::Triggered],
        |ui, kit, state| {
            let _pressed = StopControl::new("stop", "Stop", state).show(ui, kit);
        },
    );
    assert_states(&[Marked::No, Marked::Yes], |ui, kit, state| {
        ToggleButton::new("light", "Light").show(ui, kit, state);
    });
    assert_states(&[Marked::No, Marked::Yes], |ui, kit, state| {
        Switch::new("wheel", "Wheel").show(ui, kit, state);
    });
    assert_states(&[0.0, 50.0], |ui, kit, speed| {
        let slider = Slider::new("speed", "Speed", "50 %").range(0.0..=100.0, 1.0);
        slider.show(ui, kit, speed);
    });
}

/// Fails where the component that `show` adds needs colour to tell one of `states` from another, or
/// whether it has the focus.
fn assert_states<S: Copy>(states: &[S], mut show: impl FnMut(&mut Ui, &Kit, S)) {
    let kit = test_kit::kit(Platform::Windows);
    let mut looks = Vec::new();
    for kit in [kit.clone(), kit.posed(Pose::Focused)] {
        for state in states {
            looks.push(look_with(kit.clone(), &mut |ui, kit| show(ui, kit, *state)));
        }
    }
    assert_own_forms(&looks);
}

fn assert_own_forms(looks: &[Look]) {
    for (place, look) in looks.iter().enumerate() {
        let mut others = looks[place + 1..].iter();
        let twin = others.position(|other| other.form == look.form);
        assert_eq!(twin, None, "state {place}: {:?}", look.form);
    }
}

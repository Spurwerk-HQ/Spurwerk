// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The keys and the mouse wheel of a throttle, which work wherever in it the focus is.

use eframe::egui::Event;
use eframe::egui::EventFilter;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::MouseWheelUnit;
use eframe::egui::Rect;
use eframe::egui::Ui;
use eframe::egui::Vec2;

use crate::focus;
use crate::keys;
use crate::throttle::driving::ThrottleControl;
use crate::throttle::driving::ThrottleDirection;
use crate::throttle::driving::ThrottleInput;
use crate::throttle::driving::ThrottleState;

/// The arrow keys, which would otherwise move the focus.
const ARROWS: EventFilter = EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: false,
};

/// The keys of the functions F0 to F9.
const DIGITS: [Key; 10] = [
    Key::Num0,
    Key::Num1,
    Key::Num2,
    Key::Num3,
    Key::Num4,
    Key::Num5,
    Key::Num6,
    Key::Num7,
    Key::Num8,
    Key::Num9,
];

/// Page Up and Page Down go one of these parts of the range.
const LARGE_PARTS: u8 = 10;

/// Where the parts of a throttle were in the pass before.
#[derive(Clone, Copy, Debug)]
pub(super) struct Areas {
    pub(super) throttle: Rect,
    /// The speed control.
    pub(super) speed: Rect,
    /// The buttons that keep the space bar for themselves.
    pub(super) buttons: Rect,
    /// The part of a speed step that the wheel has turned.
    pub(super) turned: f32,
}

/// What the keys and the wheel asked for.
pub(super) struct Steered {
    pub(super) input: Option<ThrottleInput>,
    /// The part of a speed step that the wheel has turned.
    pub(super) turned: f32,
}

impl Areas {
    /// Takes the input for a throttle that has the focus.
    pub(super) fn take_input(self, ui: &Ui, state: ThrottleState, functions: usize) -> Steered {
        let nothing = Steered {
            input: None,
            turned: 0.0,
        };
        let Some(focused) = focus::focused(ui) else {
            return nothing;
        };
        let element = ui.read_response(focused);
        let element = element.filter(|element| {
            element.layer_id == ui.layer_id() && self.throttle.contains_rect(element.rect)
        });
        let Some(element) = element.filter(|_| ui.is_enabled()) else {
            return nothing;
        };
        focus::hold(ui, focused, ARROWS);
        let is_stopped = !self.buttons.contains_rect(element.rect) && keys::take(ui, Key::Space);
        let speed = take_speed(ui, state);
        let turn = take_direction(ui, state);
        let function = take_function(ui).filter(|function| *function < functions);
        let (steps, turned) = self.take_wheel(ui);
        if is_stopped && state.control != ThrottleControl::None {
            return Steered {
                input: Some(ThrottleInput::Stop),
                turned: 0.0,
            };
        }
        if state.control != ThrottleControl::Full {
            return nothing;
        }
        let wheel = (steps != 0).then(|| {
            let wanted = i32::from(state.speed).saturating_add(steps);
            let wanted = wanted.clamp(0, i32::from(state.last_speed));
            u8::try_from(wanted).unwrap_or(state.speed)
        });
        let speed = speed.or(wheel).filter(|speed| *speed != state.speed);
        Steered {
            input: speed
                .map(ThrottleInput::Speed)
                .or(turn.map(ThrottleInput::Turn))
                .or(function.map(ThrottleInput::Function)),
            turned,
        }
    }

    /// Takes the wheel while the pointer is over the speed control, so that nothing scrolls, and
    /// returns the whole speed steps with the part that is left.
    fn take_wheel(self, ui: &Ui) -> (i32, f32) {
        if !ui.rect_contains_pointer(self.speed) {
            return (0, 0.0);
        }
        let points = ui.options(|options| options.input_options.line_scroll_speed);
        let turned = ui.input_mut(|input| {
            input.smooth_scroll_delta = Vec2::ZERO;
            let turned = input.events.iter().filter_map(|event| {
                let Event::MouseWheel {
                    unit,
                    delta,
                    modifiers: Modifiers::NONE,
                    ..
                } = event
                else {
                    return None;
                };
                Some(match unit {
                    MouseWheelUnit::Line | MouseWheelUnit::Page => delta.y,
                    MouseWheelUnit::Point => delta.y / points,
                })
            });
            turned.sum::<f32>()
        });
        let turned = self.turned + turned;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the wheel turns a few steps in a frame"
        )]
        let steps = turned.trunc() as i32;
        (steps, turned.fract())
    }
}

/// Takes the keys of the speed. End is taken too and does nothing, so that full speed is never one
/// key away.
fn take_speed(ui: &Ui, state: ThrottleState) -> Option<u8> {
    let last = state.last_speed;
    let large = last.div_ceil(LARGE_PARTS);
    let up = |by: u8| state.speed.saturating_add(by).min(last);
    let down = |by: u8| state.speed.saturating_sub(by);
    let mut speed = None;
    for (key, to) in [
        (Key::End, None),
        (Key::ArrowUp, Some(up(1))),
        (Key::PageUp, Some(up(large))),
        (Key::ArrowDown, Some(down(1))),
        (Key::PageDown, Some(down(large))),
        (Key::Home, Some(0)),
    ] {
        if keys::take(ui, key) {
            speed = to.or(speed);
        }
    }
    speed
}

fn take_direction(ui: &Ui, state: ThrottleState) -> Option<ThrottleDirection> {
    let mut direction = None;
    for (key, to) in [
        (Key::ArrowLeft, ThrottleDirection::Reverse),
        (Key::ArrowRight, ThrottleDirection::Forward),
    ] {
        if keys::take(ui, key) {
            direction = Some(to);
        }
    }
    direction.filter(|direction| Some(*direction) != state.direction)
}

/// Takes the digits by where they are on the keyboard, whatever its layout writes there. A key that
/// is held switches once.
fn take_function(ui: &Ui) -> Option<usize> {
    let mut function = None;
    ui.input_mut(|input| {
        input.events.retain(|event| {
            let Event::Key {
                key,
                physical_key,
                pressed: true,
                repeat,
                modifiers,
            } = event
            else {
                return true;
            };
            let pressed = physical_key.unwrap_or(*key);
            let digit = DIGITS.iter().position(|digit| *digit == pressed);
            let digit = digit.filter(|_| modifiers.is_none());
            if !repeat {
                function = digit.or(function);
            }
            digit.is_none()
        });
    });
    function
}

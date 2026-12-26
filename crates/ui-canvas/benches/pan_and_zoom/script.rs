// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user does in the script: a fixed number of frames per part, so that every run shows
//! the same views however fast it draws.

use eframe::egui::Event;
use eframe::egui::Modifiers;
use eframe::egui::PointerButton;
use eframe::egui::Pos2;
use eframe::egui::Vec2;

/// Frames before the script begins, in which the window finds its size.
pub(crate) const WARM_UP: u32 = 120;

/// One movement, spread evenly over its frames.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Part {
    pub(crate) name: &'static str,
    frames: u32,
    movement: Movement,
}

#[derive(Clone, Copy, Debug)]
enum Movement {
    /// The middle button pushes the plan by this far on the screen.
    Push(Vec2),
    /// A pinch zooms by this factor at the middle of the window.
    Zoom(f32),
}

const fn push(name: &'static str, frames: u32, x: f32, y: f32) -> Part {
    let movement = Movement::Push(Vec2::new(x, y));
    Part {
        name,
        frames,
        movement,
    }
}

const fn zoom(name: &'static str, frames: u32, factor: f32) -> Part {
    let movement = Movement::Zoom(factor);
    Part {
        name,
        frames,
        movement,
    }
}

/// From the whole layout down to its sleepers and back, and then quickly in and out.
pub(crate) const PARTS: [Part; 14] = [
    push("push the whole layout", 240, 300.0, 100.0),
    zoom("zoom to the sleepers", 360, 26.0),
    push("push at the sleepers", 480, -5_600.0, 0.0),
    zoom("zoom out to the rails", 300, 0.15),
    push("push at the rails", 600, -1_400.0, 900.0),
    zoom("zoom to a station", 240, 2.5),
    push("push at a station", 360, 3_600.0, -1_800.0),
    zoom("zoom out to the whole", 300, 0.102_56),
    zoom("quick zoom", 60, 13.0),
    zoom("quick zoom", 60, 0.076_923),
    zoom("quick zoom", 60, 13.0),
    zoom("quick zoom", 60, 0.076_923),
    zoom("quick zoom", 60, 13.0),
    zoom("quick zoom", 60, 0.076_923),
];

/// The part that `frame` of the script belongs to and its place in it.
pub(crate) fn part_at(frame: u32) -> Option<(&'static Part, u32)> {
    let mut place = frame;
    for part in &PARTS {
        if place < part.frames {
            return Some((part, place));
        }
        place -= part.frames;
    }
    None
}

impl Part {
    /// The input of the frame at `place` in a window with this `middle`.
    pub(crate) fn input(&self, place: u32, middle: Pos2) -> Vec<Event> {
        #[expect(
            clippy::cast_precision_loss,
            reason = "a part has far fewer frames than single precision can count"
        )]
        let share = |frames: u32| frames as f32 / self.frames as f32;
        match self.movement {
            Movement::Zoom(factor) => vec![
                Event::PointerMoved(middle),
                Event::Zoom(factor.powf(share(1))),
            ],
            Movement::Push(way) => {
                let from = middle + way * share(place);
                let to = middle + way * share(place + 1);
                let button = |pos, pressed| Event::PointerButton {
                    pos,
                    button: PointerButton::Middle,
                    pressed,
                    modifiers: Modifiers::NONE,
                };
                let mut events = Vec::new();
                if place == 0 {
                    events.extend([Event::PointerMoved(from), button(from, true)]);
                }
                events.push(Event::PointerMoved(to));
                if place + 1 == self.frames {
                    events.push(button(to, false));
                }
                events
            }
        }
    }
}

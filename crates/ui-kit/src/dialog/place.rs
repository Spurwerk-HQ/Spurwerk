// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where a dialog lies beside the safety controls (design system 16 §2).

use eframe::egui::Align2;
use eframe::egui::Area;
use eframe::egui::Rect;
use eframe::egui::Vec2;
use eframe::egui::vec2;

/// How many times the height of a safety control a dialog needs to be usable.
const LEAST_PROPORTION: f32 = 5.0;

/// The place of a dialog in its window; the distances count from the top edge of the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Place {
    /// In the middle.
    Middle,
    /// This far down, below what stands above every dialog.
    Below(f32),
    /// At the top edge, with what the dialog holds beginning this far down.
    Under(f32),
}

/// The window that a dialog opens in.
#[derive(Clone, Copy, Debug)]
pub(super) struct Room {
    pub(super) window: Rect,
    /// What stands above every dialog.
    pub(super) occupied: Option<Rect>,
    /// The distance that a dialog keeps from both.
    pub(super) distance: f32,
    /// The least height of a safety control.
    pub(super) control: f32,
}

impl Room {
    /// The place of a dialog that was `size` large.
    pub(super) fn place(&self, size: Vec2) -> Place {
        let occupied = self.occupied.map(|rect| rect.expand(self.distance));
        let middle = Rect::from_center_size(self.window.center(), size);
        let Some(occupied) = occupied.filter(|rect| rect.intersects(middle)) else {
            return Place::Middle;
        };
        let top = occupied.bottom() - self.window.top();
        let free = self.window.height() - self.distance - top;
        if free >= size.y.min(LEAST_PROPORTION * self.control) {
            Place::Below(top)
        } else {
            Place::Under(top)
        }
    }

    /// How high a dialog at `place` may be.
    pub(super) fn most_height(&self, place: Place) -> f32 {
        self.window.height() - self.top(place) - self.distance
    }

    /// How far down the content of a dialog at `place` begins, from the top edge of the dialog.
    pub(super) fn inset(&self, place: Place) -> f32 {
        match place {
            Place::Middle | Place::Below(_) => 0.0,
            Place::Under(start) => start - self.top(place),
        }
    }

    /// Puts `area`, which stands in the middle, at `place`.
    pub(super) fn arrange(&self, area: Area, place: Place) -> Area {
        match place {
            Place::Middle => area,
            Place::Below(_) | Place::Under(_) => {
                area.anchor(Align2::CENTER_TOP, vec2(0.0, self.top(place)))
            }
        }
    }

    /// The highest top edge of a dialog at `place`.
    const fn top(&self, place: Place) -> f32 {
        match place {
            Place::Below(top) => top,
            Place::Middle | Place::Under(_) => self.distance,
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;

    use super::*;

    const DISTANCE: f32 = 8.0;
    const BELOW: f32 = 60.0;

    fn room(height: f32) -> Room {
        Room {
            window: Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, height)),
            occupied: Some(Rect::from_min_max(pos2(500.0, 4.0), pos2(800.0, 52.0))),
            distance: DISTANCE,
            control: 48.0,
        }
    }

    fn is_close(one: f32, other: f32) -> bool {
        (one - other).abs() < f32::EPSILON * other.abs()
    }

    #[test]
    fn a_dialog_that_reaches_nothing_stays_in_the_middle() {
        assert_eq!(room(600.0).place(vec2(700.0, 300.0)), Place::Middle);
        assert_eq!(room(600.0).place(vec2(180.0, 580.0)), Place::Middle);
        let free = Room {
            occupied: None,
            ..room(600.0)
        };
        assert_eq!(free.place(vec2(800.0, 600.0)), Place::Middle);
    }

    #[test]
    fn a_dialog_goes_below_what_it_would_reach() {
        let room = room(600.0);
        assert_eq!(room.place(vec2(700.0, 500.0)), Place::Below(BELOW));
        let place = room.place(vec2(700.0, 2000.0));
        assert_eq!(place, Place::Below(BELOW));
        let height = room.most_height(place);
        assert!(is_close(height, 600.0 - BELOW - DISTANCE), "{height}");
        assert_eq!(room.place(vec2(700.0, height)), place, "it stays there");
    }

    #[test]
    fn a_low_window_gives_the_dialog_its_whole_height() {
        let room = room(300.0);
        let place = room.place(vec2(700.0, 2000.0));
        assert_eq!(place, Place::Under(BELOW));
        assert!(is_close(room.inset(place), BELOW - DISTANCE));
        let height = room.most_height(place);
        assert!(is_close(height, 300.0 - 2.0 * DISTANCE), "{height}");
        assert_eq!(room.place(vec2(700.0, height)), place, "it stays there");
        assert_eq!(room.place(vec2(700.0, 230.0)), Place::Below(BELOW));
    }
}

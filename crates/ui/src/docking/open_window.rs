// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What a window has to know about its place while it is open.

use eframe::egui::Context;
use eframe::egui::Pos2;
use eframe::egui::Vec2;
use eframe::egui::ViewportBuilder;
use eframe::egui::ViewportCommand;
use spwk_theme::api::Dip;
use spwk_theme::api::MIN_PANEL_WINDOW;

use crate::docking::arrangement::FloatingWindow;
use crate::docking::arrangement::WindowPlace;
use crate::docking::full_screen::FullScreen;
use crate::docking::monitor::Monitor;

/// The seconds in which the desktop puts a new window where it wants it.
const SETTLING: f64 = 1.0;

/// Tells when the user moves a window or changes its size.
#[derive(Clone, Debug)]
pub(crate) struct PlaceWatch {
    opened: f64,
    last: Option<WindowPlace>,
}

impl PlaceWatch {
    /// Watches a window that opens at `time`.
    pub(crate) const fn new(time: f64) -> Self {
        Self {
            opened: time,
            last: None,
        }
    }

    /// The place at `time`, once the user has changed it.
    pub(crate) fn follow(&mut self, place: WindowPlace, time: f64) -> Option<WindowPlace> {
        let before = self.last.replace(place);
        let is_moved = before.is_some_and(|before| before != place);
        (is_moved && time > self.opened + SETTLING).then_some(place)
    }

    /// The place of the window that `context` draws, once the user has changed it.
    pub(crate) fn follow_window(&mut self, context: &Context) -> Option<WindowPlace> {
        let place = present_place(context)?;
        self.follow(place, context.input(|input| input.time))
    }
}

/// A floating window while it is open.
#[derive(Clone, Debug)]
pub(crate) struct OpenWindow {
    /// Where and how large the window was asked to open. Both stay the same, because egui moves a
    /// window whose wanted place changes.
    position: Option<Pos2>,
    size: Vec2,
    /// The wanted corner in pixels, until the window is there.
    corner: Option<Pos2>,
    watch: PlaceWatch,
    screen: FullScreen,
}

impl OpenWindow {
    /// Opens `window` at its place, or where the desktop puts it when nobody would see it there.
    pub(crate) fn new(window: &FloatingWindow, monitors: &[Monitor], context: &Context) -> Self {
        let place = &window.place;
        let corner = place.visible_corner(monitors).map(Pos2::from);
        let scale = context.pixels_per_point();
        Self {
            position: corner.map(|corner| corner / scale),
            size: Vec2::from(place.fitting_size(monitors, context.zoom_factor())),
            corner,
            watch: PlaceWatch::new(context.input(|input| input.time)),
            screen: FullScreen::new(window.full_screen),
        }
    }

    /// Brings the window into full screen and out of it.
    pub(crate) const fn screen(&mut self) -> &mut FullScreen {
        &mut self.screen
    }

    /// What the window is asked to be.
    pub(crate) fn builder(&self, context: &Context, title: &str) -> ViewportBuilder {
        let smallest = Vec2::from(MIN_PANEL_WINDOW.map(Dip::get));
        let mut builder = ViewportBuilder::default()
            .with_title(title)
            .with_inner_size(self.size)
            .with_min_inner_size(smallest / context.zoom_factor());
        builder.position = self.position;
        builder
    }

    /// Brings the window that `context` draws to its place and returns where the user put it.
    pub(crate) fn follow(&mut self, context: &Context) -> Option<WindowPlace> {
        let outer = context.input(|input| input.viewport().outer_rect);
        if let Some((corner, outer)) = self.corner.zip(outer) {
            self.corner = None;
            // Monitors with different scales leave the asked position in points ambiguous.
            let scale = context.pixels_per_point();
            if (outer.min * scale).distance(corner) > 1.0 {
                let position = corner / scale;
                context.send_viewport_cmd(ViewportCommand::OuterPosition(position));
            }
        }
        self.watch.follow_window(context)
    }
}

/// The place of the window that `context` draws, unless it is minimised or fills the screen.
fn present_place(context: &Context) -> Option<WindowPlace> {
    let size = context.content_rect().size();
    context.input(|input| {
        let window = input.viewport();
        let states = [window.minimized, window.maximized, window.fullscreen];
        let is_normal = !states.contains(&Some(true));
        is_normal.then(|| WindowPlace {
            position: window.outer_rect.map(|outer| outer.min.into()),
            size: window.inner_rect.map_or(size, |inner| inner.size()).into(),
            scale: input.pixels_per_point,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLACE: WindowPlace = WindowPlace {
        position: Some([10.0, 20.0]),
        size: [400.0, 300.0],
        scale: 1.0,
    };

    #[test]
    fn only_what_the_user_changes_counts() {
        let other = WindowPlace {
            position: Some([50.0, 20.0]),
            ..PLACE
        };
        let mut watch = PlaceWatch::new(10.0);
        for (place, time, expected) in [
            (PLACE, 10.0, None),
            (other, 10.5, None),
            (other, 12.0, None),
            (PLACE, 12.5, Some(PLACE)),
            (PLACE, 13.0, None),
        ] {
            assert_eq!(watch.follow(place, time), expected, "{time}");
        }
    }
}

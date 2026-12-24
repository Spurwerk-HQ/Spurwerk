// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Where the panels of a workspace are (ADR-0033 rule 6).

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use crate::docking::area::Area;
use crate::docking::area::Direction;
use crate::docking::area::Part;
use crate::docking::area::Side;
use crate::docking::monitor::ChosenMonitor;
use crate::docking::panel::Panel;
use crate::workspace::Workspace;

/// The width of a main view compared with that of its tools.
const VIEW_SHARE: f32 = 3.0;
/// The same for a main view that is a list and has another list beside it.
const LIST_SHARE: f32 = 1.5;

/// The arrangements that the user made, by workspace.
pub type Arrangements = BTreeMap<Workspace, Arrangement>;

/// The panels of a workspace in the main window and in windows of their own.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Arrangement {
    /// The panels in the main window, or `None` when all of them float.
    pub main: Option<Area>,
    /// The floating panel windows.
    pub floating: Vec<FloatingWindow>,
}

/// A window of its own for some panels.
#[derive(Clone, Debug, PartialEq)]
pub struct FloatingWindow {
    /// Tells the window from the others while it is open.
    pub key: WindowKey,
    /// The panels.
    pub area: Area,
    /// Where the window is while it does not fill a monitor.
    pub place: WindowPlace,
    /// The monitor that the window fills.
    pub full_screen: Option<ChosenMonitor>,
}

/// Tells the floating windows of an arrangement apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WindowKey(pub u32);

/// Where a window is and how large it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowPlace {
    /// The outer corner at the top left in points of the desktop, where the platform reports it.
    pub position: Option<[f32; 2]>,
    /// The width and height of the content in points.
    pub size: [f32; 2],
    /// The pixels of a point.
    pub scale: f32,
}

/// One of the windows that hold panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum DockWindow {
    Main,
    Floating(WindowKey),
}

/// Where a panel is moved to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Destination {
    /// In front of the first group of a window.
    Window(DockWindow),
    /// At a side of another panel, wherever that one is.
    Beside(Panel, Side),
}

impl Arrangement {
    /// The arrangement of a workspace that the user has not changed: its main view beside its
    /// tools.
    pub(crate) fn initial(workspace: Workspace) -> Self {
        let (views, tools) = Panel::of(workspace).split_at(1);
        let leading = tools.iter().filter(|tool| tool.companion().is_none());
        let tools = leading.filter_map(|tool| {
            let others = tools.iter().filter(|one| one.companion() == Some(*tool));
            let group = [tool].into_iter().chain(others).copied();
            Some(Part {
                share: 1.0,
                area: Area::group(group.collect(), 0)?,
            })
        });
        let tools = Area::split(Direction::Column, tools.collect());
        let views_share = if workspace == Workspace::Build {
            LIST_SHARE
        } else {
            VIEW_SHARE
        };
        let parts = [(views_share, Area::group(views.to_vec(), 0)), (1.0, tools)];
        let parts = parts
            .into_iter()
            .filter_map(|(share, area)| Some(Part { share, area: area? }));
        Self {
            main: Area::split(Direction::Row, parts.collect()),
            floating: Vec::new(),
        }
    }

    /// Holds each of `panels` once: others and repeated ones go, missing ones come to the front
    /// beside their companion or in the main window.
    pub(crate) fn complete(self, panels: &[Panel]) -> Self {
        let mut missing: BTreeSet<_> = panels.iter().copied().collect();
        let mut arrangement = self.retain(|panel| missing.remove(&panel));
        for panel in panels {
            if missing.contains(panel) {
                let companion = panel.companion();
                let companion = companion.filter(|one| arrangement.window_of(*one).is_some());
                let destination = companion
                    .map_or(Destination::Window(DockWindow::Main), |companion| {
                        Destination::Beside(companion, Side::Same)
                    });
                arrangement.add(*panel, destination);
            }
        }
        arrangement
    }

    /// The panels of `window`, if it is there and holds any.
    pub(crate) fn area(&self, window: DockWindow) -> Option<&Area> {
        match window {
            DockWindow::Main => self.main.as_ref(),
            DockWindow::Floating(key) => {
                let mut windows = self.floating.iter();
                windows.find(|one| one.key == key).map(|one| &one.area)
            }
        }
    }

    /// Lets the panels of `window` share its space as in `area`.
    pub(crate) fn set_area(&mut self, window: DockWindow, area: Area) {
        match window {
            DockWindow::Main => self.main = Some(area),
            DockWindow::Floating(key) => {
                if let Some(window) = self.floating_mut(key) {
                    window.area = area;
                }
            }
        }
    }

    /// The floating window with this key.
    pub(crate) fn floating_mut(&mut self, key: WindowKey) -> Option<&mut FloatingWindow> {
        self.floating.iter_mut().find(|window| window.key == key)
    }

    /// The main window and every floating one.
    pub(crate) fn windows(&self) -> impl Iterator<Item = DockWindow> {
        let floating = self.floating.iter();
        [DockWindow::Main]
            .into_iter()
            .chain(floating.map(|window| DockWindow::Floating(window.key)))
    }

    /// The window that holds `panel`.
    pub(crate) fn window_of(&self, panel: Panel) -> Option<DockWindow> {
        self.windows().find(|window| {
            let area = self.area(*window);
            area.is_some_and(|area| area.group_of(panel).is_some())
        })
    }

    /// Gives `panel` a window of its own at `place`.
    pub(crate) fn float(&mut self, panel: Panel, place: WindowPlace) {
        let Some(area) = Area::group(vec![panel], 0) else {
            return;
        };
        // Counted before the panel leaves, so that no new window looks like the one it closes.
        let highest = self.floating.iter().map(|window| window.key.0).max();
        self.take(panel);
        let key = WindowKey(highest.map_or(0, |key| key.wrapping_add(1)));
        self.floating.push(FloatingWindow {
            key,
            area,
            place,
            full_screen: None,
        });
    }

    /// Moves `panel`; a floating window that it leaves empty closes.
    ///
    /// Nothing changes when the destination is not there or is the panel itself.
    pub(crate) fn move_to(&mut self, panel: Panel, destination: Destination) {
        let is_there = match destination {
            Destination::Window(DockWindow::Main) => true,
            Destination::Window(window) => self.area(window).is_some_and(|area| {
                let mut others = area.panels().into_iter();
                others.any(|other| other != panel)
            }),
            Destination::Beside(target, _) => target != panel && self.window_of(target).is_some(),
        };
        if is_there {
            self.take(panel);
            self.add(panel, destination);
        }
    }

    /// Closes a floating window and brings its panels back into the main window.
    pub(crate) fn dock_back(&mut self, key: WindowKey) {
        let area = self.area(DockWindow::Floating(key));
        for panel in area.map_or_else(Vec::new, Area::panels) {
            self.move_to(panel, Destination::Window(DockWindow::Main));
        }
    }

    fn take(&mut self, panel: Panel) {
        *self = std::mem::take(self).retain(|one| one != panel);
    }

    fn retain(self, mut keep: impl FnMut(Panel) -> bool) -> Self {
        let main = self.main.and_then(|area| area.retain(&mut keep));
        let floating = self.floating.into_iter().filter_map(|window| {
            let area = window.area.retain(&mut keep)?;
            Some(FloatingWindow { area, ..window })
        });
        Self {
            main,
            floating: floating.collect(),
        }
    }

    /// Puts a panel that is nowhere yet to its destination.
    fn add(&mut self, panel: Panel, destination: Destination) {
        let change = |area: Area| match destination {
            Destination::Window(_) => area.with_first(panel),
            Destination::Beside(target, side) => area.with(panel, target, side),
        };
        let window = match destination {
            Destination::Window(window) => Some(window),
            Destination::Beside(target, _) => self.window_of(target),
        };
        match window {
            Some(DockWindow::Main) => {
                let main = self.main.take();
                self.main =
                    main.map_or_else(|| Area::group(vec![panel], 0), |area| Some(change(area)));
            }
            Some(DockWindow::Floating(key)) => {
                let windows = std::mem::take(&mut self.floating).into_iter();
                let windows = windows.map(|window| {
                    if window.key == key {
                        let area = change(window.area);
                        FloatingWindow { area, ..window }
                    } else {
                        window
                    }
                });
                self.floating = windows.collect();
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests;

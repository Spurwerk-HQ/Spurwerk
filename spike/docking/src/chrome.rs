// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What every window of the spike carries around its docking layout: the toolbar with stand-ins
//! for track power and the emergency stop at its trailing end (design system 16 §2), the notice
//! band while a stop is active, Shift+Escape, and a status bar with the window's geometry.

use eframe::egui::{self, Align, Color32, Key, Layout, Modifiers, Rect, RichText, Ui, Vec2};

use eframe::egui::accesskit::Live;

use crate::a11y::{self, StopLive};
use crate::dock::WindowKey;

/// What the platform reports about a window.
#[derive(Clone, Copy, Default)]
pub struct Geometry {
    /// The frame's rectangle on the desktop, in points; `None` on Wayland.
    pub outer: Option<Rect>,
    /// The content's rectangle on the desktop, in points; `None` on Wayland.
    pub inner: Option<Rect>,
    pub pixels_per_point: f32,
    pub native_pixels_per_point: Option<f32>,
    /// Size of the monitor the window is on, in points.
    pub monitor: Option<Vec2>,
    /// Refresh rate of that monitor, in Hz.
    pub refresh_hz: Option<f32>,
    pub fullscreen: Option<bool>,
    pub maximized: Option<bool>,
    pub focused: Option<bool>,
}

impl Geometry {
    /// Reads the geometry of the viewport that `ctx` is drawing.
    pub fn observe(ctx: &egui::Context) -> Self {
        ctx.input(|i| {
            let v = i.viewport();
            Self {
                outer: v.outer_rect,
                inner: v.inner_rect,
                pixels_per_point: i.pixels_per_point,
                native_pixels_per_point: v.native_pixels_per_point,
                monitor: v.monitor_size,
                refresh_hz: v.monitor_refresh_rate,
                fullscreen: v.fullscreen,
                maximized: v.maximized,
                focused: v.focused,
            }
        })
    }

    /// One line for the log and the status bar.
    pub fn describe(&self) -> String {
        let rect = |r: Option<Rect>| match r {
            Some(r) => format!(
                "({:.0}, {:.0}) {:.0} x {:.0}",
                r.min.x,
                r.min.y,
                r.width(),
                r.height()
            ),
            None => String::from("unknown"),
        };
        let monitor = match self.monitor {
            Some(m) => format!("{:.0} x {:.0}", m.x, m.y),
            None => String::from("unknown"),
        };
        format!(
            "outer {} inner {} pt, {} px/pt (native {:?}), monitor {monitor} pt at {:?} Hz, \
             fullscreen {:?} maximized {:?} focused {:?}",
            rect(self.outer),
            rect(self.inner),
            self.pixels_per_point,
            self.native_pixels_per_point,
            self.refresh_hz,
            self.fullscreen,
            self.maximized,
            self.focused,
        )
    }
}

/// Monitors offered in the full-screen menu, by position in winit's list.
const MENU_MONITORS: usize = 3;

/// The layout-wide safety state, a stand-in for ADR-0011's latch.
pub struct Safety {
    pub stop_active: bool,
    pub track_power: bool,
    /// The latest announcement and the window whose button asked for it.
    pub announcement: Option<(WindowKey, u32)>,
    pub stop_live: StopLive,
}

/// What the user did in a window's chrome.
pub enum ChromeEvent {
    Stop {
        window: WindowKey,
        by: &'static str,
    },
    Release {
        window: WindowKey,
    },
    SaveLayout,
    LogGeometry,
    /// Full screen on the monitor at this position in winit's list, or `None` to leave it.
    FullScreen {
        window: WindowKey,
        monitor: Option<usize>,
    },
}

const STOP_FILL: Color32 = Color32::from_rgb(196, 24, 24);

/// Shift+Escape in the window that has focus.
pub fn shortcut(ctx: &egui::Context, window: WindowKey, events: &mut Vec<ChromeEvent>) {
    if ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Escape)) {
        events.push(ChromeEvent::Stop {
            window,
            by: "Shift+Escape",
        });
    }
}

/// The toolbar, the notice band and the status bar around a window's content.
pub fn frame(
    ui: &mut Ui,
    window: WindowKey,
    safety: &mut Safety,
    geometry: &Geometry,
    events: &mut Vec<ChromeEvent>,
) {
    egui::Panel::top(("spike-toolbar", window)).show(ui, |ui| {
        ui.horizontal(|ui| {
            if window == crate::dock::MAIN {
                if ui.button("Save layout").clicked() {
                    events.push(ChromeEvent::SaveLayout);
                }
                if ui.button("Log geometry").clicked() {
                    events.push(ChromeEvent::LogGeometry);
                }
            }
            if ui.button("Announce").clicked() {
                let count = safety.announcement.map_or(0, |(_, count)| count);
                safety.announcement = Some((window, count + 1));
            }
            ui.menu_button("Full screen", |ui| {
                for index in 0..MENU_MONITORS {
                    if ui.button(format!("On monitor {index}")).clicked() {
                        events.push(ChromeEvent::FullScreen {
                            window,
                            monitor: Some(index),
                        });
                    }
                }
                if ui.button("Leave full screen").clicked() {
                    events.push(ChromeEvent::FullScreen {
                        window,
                        monitor: None,
                    });
                }
            });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if safety.stop_active {
                    "Emergency stop active"
                } else {
                    "Emergency stop"
                };
                let stop = egui::Button::new(RichText::new(label).strong().color(Color32::WHITE))
                    .fill(STOP_FILL)
                    .min_size(egui::vec2(132.0, 32.0));
                if ui.add(stop).is_pointer_button_down_on() {
                    events.push(ChromeEvent::Stop {
                        window,
                        by: "button",
                    });
                }
                ui.add_space(16.0);
                let power = if safety.track_power && !safety.stop_active {
                    "Track power: on"
                } else {
                    "Track power: off"
                };
                if ui.button(power).clicked() {
                    safety.track_power = !safety.track_power;
                }
            });
        });
    });
    if safety.stop_active {
        egui::Panel::top(("spike-notice", window)).show(ui, |ui| {
            ui.horizontal(|ui| {
                let live = match safety.stop_live {
                    StopLive::Focused if geometry.focused != Some(true) => Live::Off,
                    StopLive::All | StopLive::Focused => Live::Assertive,
                };
                a11y::live_label(
                    ui,
                    window,
                    "stop",
                    "Emergency stop. All locomotives stopped.",
                    live,
                );
                if ui.button("Release emergency stop").clicked() {
                    events.push(ChromeEvent::Release { window });
                }
            });
        });
    }
    egui::Panel::bottom(("spike-status", window)).show(ui, |ui| {
        let text = match safety.announcement {
            Some((from, count)) if from == window => {
                format!("Announcement {count} from window {window}")
            }
            _ => String::from("No announcement"),
        };
        a11y::live_label(ui, window, "status", &text, Live::Polite);
        ui.label(RichText::new(geometry.describe()).small());
    });
}

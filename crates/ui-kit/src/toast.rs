// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A short message about a minor result that goes by itself (design system 12 §10).

use std::time::Duration;

use eframe::egui::Align2;
use eframe::egui::Area;
use eframe::egui::EventFilter;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Margin;
use eframe::egui::Order;
use eframe::egui::Ui;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::DurationToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::container::Container;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::text;

/// The widest toast in dips.
const MAX_WIDTH: f32 = 360.0;

/// A message at the trailing bottom corner of the window, which waits while it is used.
#[derive(Clone, Debug)]
pub struct Toast {
    text: String,
    /// How long it was shown without being used, in seconds.
    age: f32,
    /// The time of the last frame that showed it.
    last: Option<f64>,
    is_focus_awaited: bool,
}

/// Whether the toast is still there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastOutcome {
    /// It is shown.
    Shown,
    /// Its time is up, or the user closed it.
    Gone,
}

impl Toast {
    /// A toast that says `text`, a sentence.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self {
            text,
            age: 0.0,
            last: None,
            is_focus_awaited: false,
        }
    }

    /// Lets the close button of the shown toast take the focus in the next frame.
    pub const fn await_focus(&mut self) {
        self.is_focus_awaited = true;
    }

    /// Shows the toast in the window of `ui`, with a button labelled `close`.
    pub fn show(&mut self, ui: &mut Ui, kit: &Kit, close: &str) -> ToastOutcome {
        let id = Id::unique(("toast", ui.viewport_id()));
        let slide = kit.seconds(DurationToken::MotionNormal);
        let hidden = if self.age < slide {
            ui.request_repaint();
            1.0 - self.age / slide
        } else {
            0.0
        };
        let margin = kit.length(LengthToken::Space4);
        let area = Area::new(id)
            .order(Order::Foreground)
            .movable(false)
            .fade_in(false)
            .anchor(
                Align2::RIGHT_BOTTOM,
                vec2(-margin, margin * (2.0 * hidden - 1.0)),
            )
            .show(ui, |ui| self.content(ui, kit, id, close));
        let (is_closed, is_focused) = area.inner;
        self.grow_older(ui, area.response.contains_pointer() || is_focused);
        let stay = kit.seconds(DurationToken::DelayToast);
        if is_closed || self.age >= stay {
            if is_focused {
                focus::return_to_or_drop(ui, None);
            }
            return ToastOutcome::Gone;
        }
        ui.request_repaint_after(Duration::from_secs_f32(stay - self.age));
        ToastOutcome::Shown
    }

    /// Counts the time since the last frame unless the toast is in use.
    fn grow_older(&mut self, ui: &Ui, is_used: bool) {
        let now = ui.input(|input| input.time);
        if !is_used && let Some(last) = self.last {
            #[expect(
                clippy::cast_possible_truncation,
                reason = "the time between two frames needs no more digits"
            )]
            let since = (now - last) as f32;
            self.age += since;
        }
        self.last = Some(now);
    }

    /// Returns whether the user closes the toast and whether it has the focus.
    fn content(&mut self, ui: &mut Ui, kit: &Kit, id: Id, close: &str) -> (bool, bool) {
        let gap = kit.length(LengthToken::Space2);
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::SurfaceRaised))
            .stroke(kit.transient_border(ColourToken::BorderControl))
            .corner_radius(kit.radius(LengthToken::RadiusControl))
            .inner_margin(Margin::from(gap));
        let status = Container {
            id,
            role: Role::Status,
            name: &self.text,
        };
        let room = ui.content_rect().width() - 2.0 * kit.length(LengthToken::Space4);
        let width = MAX_WIDTH.min(room) - 2.0 * gap;
        let is_awaited = std::mem::take(&mut self.is_focus_awaited);
        let shown = frame.show(ui, |ui| {
            ui.set_width(width);
            status.show(ui, |ui| {
                let status = ui.unique_id();
                ui.accesskit_node_builder(status, |node| node.set_live(Live::Polite));
                ui.spacing_mut().item_spacing = vec2(gap, gap);
                let button = Button::new("close", close);
                let text_width = width - gap - button.width(ui, kit);
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(text_width);
                        let style = (TextToken::Body, ColourToken::TextPrimary);
                        text::paragraph(ui, kit, id.with("text"), &self.text, style);
                    });
                    if is_awaited {
                        focus::move_to(ui, button.id(ui));
                    }
                    button.show(ui, kit)
                })
                .inner
            })
        });
        let button = shown.inner;
        // Otherwise egui takes the focus away with Escape before the toast sees the key.
        let escape = EventFilter {
            escape: true,
            ..EventFilter::default()
        };
        if button.has_focus() {
            focus::hold(ui, button.id, escape);
        }
        let is_cancelled = button.has_focus() && keys::take_cancel(ui, kit);
        (button.clicked() || is_cancelled, button.has_focus())
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit::focused;
    use crate::test_kit::harness;

    const TEXT: &str = "It is done.";

    fn open(toast: Toast) -> Harness<'static, Option<Toast>> {
        harness(Platform::Windows, Some(toast), |ui, kit, toast| {
            if let Some(shown) = toast
                && shown.show(ui, kit, "Close") == ToastOutcome::Gone
            {
                *toast = None;
            }
        })
    }

    /// Lets `seconds` pass.
    fn wait(harness: &mut Harness<'_, Option<Toast>>, seconds: f64) {
        let now = harness.ctx.input(|input| input.time);
        harness.input_mut().time = Some(now + seconds);
        harness.step();
        harness.input_mut().time = None;
        harness.step();
    }

    #[test]
    fn announces_its_text_and_goes_after_its_time() {
        let mut harness = open(Toast::new(TEXT.to_owned()));
        let status = harness.get_by_role_and_label(Role::Status, TEXT);
        assert_eq!(status.accesskit_node().live(), Live::Polite);
        wait(&mut harness, 1.0);
        assert!(harness.state().is_some());
        wait(&mut harness, 5.0);
        assert!(harness.state().is_none());
    }

    #[test]
    fn waits_while_it_has_the_focus_and_closes_with_escape() {
        let mut harness = open(Toast::new(TEXT.to_owned()));
        harness.state_mut().as_mut().unwrap().await_focus();
        harness.step();
        harness.step();
        assert_eq!(focused(&harness).as_deref(), Some("Close"));
        wait(&mut harness, 60.0);
        assert!(harness.state().is_some());
        harness.key_press(Key::Escape);
        harness.step();
        assert!(harness.state().is_none());
    }

    #[test]
    fn waits_under_the_pointer_and_closes_with_its_button() {
        let mut harness = open(Toast::new(TEXT.to_owned()));
        let place = harness.get_by_label("Close").rect().center();
        harness.hover_at(place);
        harness.step();
        wait(&mut harness, 60.0);
        assert!(harness.state().is_some());
        harness.get_by_label("Close").click();
        harness.step();
        harness.step();
        assert!(harness.state().is_none());
    }
}

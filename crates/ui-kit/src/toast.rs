// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A message at the corner of the window that goes by itself (design system 12 §10).

use std::time::Duration;

use eframe::egui::Align2;
use eframe::egui::Area;
use eframe::egui::AsIdSalt;
use eframe::egui::EventFilter;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Margin;
use eframe::egui::Order;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Live;
use eframe::egui::accesskit::Role;
use spwk_theme::api::ColourToken;
use spwk_theme::api::DurationToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MAX_TOAST_WIDTH;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::motion;
use crate::state;
use crate::text;

/// Reports finished work for a while.
#[derive(Clone, Copy, Debug)]
#[must_use = "a toast does nothing until it is shown"]
pub struct Toast<'a> {
    id: Id,
    text: &'a str,
    close: &'a str,
    focus: ToastFocus,
}

/// Whether the toast takes the focus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ToastFocus {
    Left,
    Taken,
}

/// Whether a toast is still there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use = "a toast that is gone is not shown again"]
pub enum ToastState {
    /// It waits for its time to pass.
    Shown,
    /// Its time has passed, or the user closed it.
    Gone,
}

/// What a toast remembers while it is shown.
#[derive(Clone, Copy)]
struct Stay {
    opened_at: f64,
    /// When the time was last counted.
    seen_at: f64,
    /// How long it has been shown, without the time in which the user attended to it.
    passed: f64,
    /// What had the focus before the toast took it.
    origin: Option<Id>,
}

impl<'a> Toast<'a> {
    /// A toast that says `text`, with a key that is unique in the program and the label of the
    /// button that closes it.
    pub fn new(key: impl AsIdSalt, text: &'a str, close: &'a str) -> Self {
        Self {
            id: Id::unique(key),
            text,
            close,
            focus: ToastFocus::Left,
        }
    }

    /// Puts the focus into the toast.
    pub const fn focused(mut self) -> Self {
        self.focus = ToastFocus::Taken;
        self
    }

    /// Shows the toast over the window of `ui`, in every frame until it is gone.
    pub fn show(self, ui: &Ui, kit: &Kit) -> ToastState {
        let now = ui.input(|input| input.time);
        let mut stay = state::take(ui, self.id).unwrap_or(Stay {
            opened_at: now,
            seen_at: now,
            passed: 0.0,
            origin: None,
        });
        if self.focus == ToastFocus::Taken {
            stay.origin = focus::focused(ui);
        }
        let entrance = motion::entrance(ui, kit, stay.opened_at);
        let margin = kit.length(LengthToken::Space4);
        let slide = Vec2::Y * margin * (1.0 - entrance);
        let area = Area::new(self.id)
            .order(Order::Middle)
            .fade_in(false)
            .anchor(Align2::RIGHT_BOTTOM, slide - Vec2::splat(margin));
        let shown = area.show(ui, |ui| {
            ui.set_opacity(entrance);
            self.surface(ui, kit)
        });

        let (is_closed, has_focus) = shown.inner;
        let is_cancelled = has_focus && keys::take_cancel(ui, kit);
        let is_attended = has_focus || shown.response.contains_pointer();
        if !is_attended {
            stay.passed += now - stay.seen_at;
        }
        stay.seen_at = now;
        let duration = f64::from(kit.seconds(DurationToken::DelayToast));
        if is_closed || is_cancelled || stay.passed >= duration {
            if has_focus {
                focus::return_to_or_drop(ui, stay.origin);
            }
            ui.request_repaint();
            return ToastState::Gone;
        }
        if !is_attended {
            let left = Duration::try_from_secs_f64(duration - stay.passed);
            ui.request_repaint_after(left.unwrap_or_default());
        }
        state::keep(ui, self.id, stay);
        ToastState::Shown
    }

    /// Draws the box; returns whether the user closed it and whether it has the focus.
    fn surface(&self, ui: &mut Ui, kit: &Kit) -> (bool, bool) {
        let gap = kit.length(LengthToken::Space2);
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::ToastFill))
            .stroke(kit.transient_border(ColourToken::ToastBorder))
            .inner_margin(Margin::from(kit.length(LengthToken::Space3)));
        let shown = frame.show(ui, |ui| {
            ui.set_max_width(MAX_TOAST_WIDTH.get() - frame.total_margin().sum().x);
            ui.spacing_mut().item_spacing.y = gap;
            let message = self.id.with("text");
            let style = (TextToken::Body, ColourToken::ToastText);
            text::paragraph(ui, kit, message, self.text, style);
            ui.accesskit_node_builder(message, |node| {
                node.set_role(Role::Status);
                node.set_live(Live::Polite);
            });
            let close = Button::new("close", self.close);
            let id = close.id(ui);
            if self.focus == ToastFocus::Taken {
                focus::move_to(ui, id);
            }
            let response = close.show(ui, kit);
            if response.has_focus() {
                // egui drops the focus on Escape before the toast could tell where it was.
                let escape = EventFilter {
                    escape: true,
                    ..EventFilter::default()
                };
                focus::hold(ui, id, escape);
            }
            (response.clicked(), response.has_focus())
        });
        shown.inner
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use eframe::egui::pos2;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::platform::Platform;
    use crate::test_kit::focused;
    use crate::test_kit::harness;

    const TEXT: &str = "Parts.csv is exported.";

    struct Shown {
        state: ToastState,
        focus: ToastFocus,
    }

    /// A button with a toast over it, until the toast is gone.
    fn open() -> Harness<'static, Shown> {
        let shown = Shown {
            state: ToastState::Shown,
            focus: ToastFocus::Left,
        };
        harness(Platform::Windows, shown, |ui, kit, shown| {
            Button::new("behind", "Behind").show(ui, kit);
            if shown.state == ToastState::Gone {
                return;
            }
            let toast = Toast {
                focus: std::mem::replace(&mut shown.focus, ToastFocus::Left),
                ..Toast::new("toast", TEXT, "Close")
            };
            shown.state = toast.show(ui, kit);
        })
    }

    /// Lets `seconds` pass and shows whether the toast is still there.
    fn is_shown_after(harness: &mut Harness<'_, Shown>, seconds: f32) -> bool {
        let passed = harness.input().time.unwrap_or_default() + f64::from(seconds);
        harness.input_mut().time = Some(passed);
        harness.step();
        harness.query_by_value(TEXT).is_some() && harness.state().state == ToastState::Shown
    }

    #[test]
    fn is_announced_and_goes_by_itself() {
        let mut harness = open();
        let text = harness.get_by_role(Role::Status);
        assert_eq!(text.accesskit_node().live(), Live::Polite);
        assert_eq!(text.accesskit_node().value().as_deref(), Some(TEXT));
        assert_eq!(focused(&harness), None);
        assert!(is_shown_after(&mut harness, 4.0));
        assert!(!is_shown_after(&mut harness, 4.0));
    }

    #[test]
    fn waits_while_the_pointer_is_over_it() {
        let mut harness = open();
        let place = harness.get_by_role(Role::Status).rect().center();
        harness.hover_at(place);
        harness.step();
        assert!(is_shown_after(&mut harness, 60.0));
        harness.hover_at(pos2(1.0, 1.0));
        harness.step();
        assert!(!is_shown_after(&mut harness, 7.0));
    }

    #[test]
    fn keeps_the_focus_until_escape_gives_it_back() {
        let mut harness = open();
        harness.get_by_label("Behind").focus();
        harness.step();
        harness.state_mut().focus = ToastFocus::Taken;
        harness.step();
        harness.step();
        assert_eq!(focused(&harness).as_deref(), Some("Close"));
        assert!(is_shown_after(&mut harness, 60.0));
        harness.key_press(Key::Escape);
        harness.run_steps(3);
        assert_eq!(harness.state().state, ToastState::Gone);
        assert_eq!(focused(&harness).as_deref(), Some("Behind"));
    }

    #[test]
    fn closes_with_its_button() {
        let mut harness = open();
        harness.get_by_label("Close").click();
        harness.run_steps(3);
        assert_eq!(harness.state().state, ToastState::Gone);
    }
}

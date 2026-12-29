// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A message at the corner of the window that goes by itself (design system 12 §10).

use eframe::egui::Id;
use eframe::egui::Ui;
use flieder_egui::status;
use spwk_theme::api::DurationToken;

use crate::kit::Kit;

/// Localised messages for one viewport.
#[derive(Debug, Default)]
pub struct Toast {
    queue: status::Queue,
    pending: usize,
}

/// Whether a message still needs the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum ToastState {
    /// A message is visible or waiting.
    Shown,
    /// All messages have been dismissed or have expired.
    Gone,
}

impl Toast {
    /// Creates a stream with one localised message.
    #[must_use]
    pub fn new(text: String) -> Self {
        let mut stream = Self::default();
        stream.push(text);
        stream
    }

    /// Enqueues a separate announcement even for an identical message.
    pub fn push(&mut self, text: String) {
        self.queue.push(text);
        self.pending += 1;
    }

    /// Whether there is no message to reach by keyboard.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.pending == 0
    }

    /// Directs keyboard focus to the close action.
    pub fn await_focus(&mut self) {
        self.queue.focus_toast();
    }

    /// Shows the first message and pauses its timer during focus or pointer contact.
    pub fn show(&mut self, ui: &Ui, kit: &Kit, close: &str) -> ToastState {
        let id = Id::unique(("toast", ui.viewport_id()));
        let delay = kit.theme().duration(DurationToken::DelayToast);
        let outcome = self.queue.show_toast(ui, id, close, delay);
        if matches!(
            outcome,
            Some(status::ToastOutcome::Dismissed | status::ToastOutcome::Expired)
        ) {
            self.pending -= 1;
        }
        if self.is_empty() {
            ToastState::Gone
        } else {
            ToastState::Shown
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use eframe::egui::accesskit::Live;
    use eframe::egui::accesskit::Role;
    use eframe::egui::pos2;
    use egui_kittest::Harness;
    use egui_kittest::kittest::NodeT;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::button::Button;
    use crate::platform::Platform;
    use crate::test_kit::focused;
    use crate::test_kit::harness;

    const TEXT: &str = "Parts.csv is exported.";

    fn open() -> Harness<'static, Toast> {
        harness(
            Platform::Windows,
            Toast::new(TEXT.to_owned()),
            |ui, kit, toast| {
                Button::new("behind", "Behind").show(ui, kit);
                let _state = toast.show(ui, kit, "Close");
            },
        )
    }

    /// Lets `seconds` pass and shows whether the toast is still there.
    fn is_shown_after(harness: &mut Harness<'_, Toast>, seconds: f32) -> bool {
        let passed = harness.ctx.input(|input| input.time) + f64::from(seconds);
        harness.input_mut().time = Some(passed);
        harness.step();
        harness
            .query_by_role_and_label(Role::Status, TEXT)
            .is_some()
            && !harness.state().is_empty()
    }

    #[test]
    fn is_announced_and_goes_by_itself() {
        let mut harness = open();
        let text = harness.get_by_role(Role::Status);
        assert_eq!(text.accesskit_node().live(), Live::Polite);
        assert_eq!(text.accesskit_node().label().as_deref(), Some(TEXT));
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
        harness.state_mut().await_focus();
        harness.step();
        harness.step();
        assert_eq!(focused(&harness).as_deref(), Some("Close"));
        assert!(is_shown_after(&mut harness, 60.0));
        harness.key_press(Key::Escape);
        harness.run_steps(3);
        assert!(harness.state().is_empty());
        assert_eq!(focused(&harness).as_deref(), Some("Behind"));
    }

    #[test]
    fn closes_with_its_button() {
        let mut harness = open();
        harness.get_by_label("Close").click();
        harness.run_steps(3);
        assert!(harness.state().is_empty());
    }

    #[test]
    fn closing_one_of_two_identical_messages_keeps_the_other() {
        let mut harness = open();
        harness.state_mut().push(TEXT.to_owned());
        harness.get_by_label("Close").click();
        harness.run_steps(3);
        harness.hover_at(pos2(1.0, 1.0));
        assert!(is_shown_after(&mut harness, 1.0));
        assert!(!is_shown_after(&mut harness, 6.0));
    }
}

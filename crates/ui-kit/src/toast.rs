// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A short message about a minor result that goes by itself (design system 12 §10).

use eframe::egui::Id;
use eframe::egui::Ui;
use flieder_egui::status;
use spwk_theme::api::DurationToken;

use crate::kit::Kit;

/// Localised messages for one viewport.
#[derive(Debug, Default)]
pub struct Toast {
    queue: status::Queue,
}

/// Whether a message still needs the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum ToastOutcome {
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
    }

    /// Whether there is no message to reach by keyboard.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Directs keyboard focus to the close action.
    pub fn await_focus(&mut self) {
        self.queue.focus_toast();
    }

    /// Shows the first message and pauses its timer during focus or pointer contact.
    pub fn show(&mut self, ui: &Ui, kit: &Kit, close: &str) -> ToastOutcome {
        let id = Id::unique(("toast", ui.viewport_id()));
        let delay = kit.theme().duration(DurationToken::DelayToast);
        let _ = self.queue.show_toast(ui, id, close, delay);
        if self.is_empty() {
            ToastOutcome::Gone
        } else {
            ToastOutcome::Shown
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::Key;
    use eframe::egui::accesskit::Live;
    use eframe::egui::accesskit::Role;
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
    fn closing_one_of_two_identical_messages_keeps_the_other() {
        let mut toast = Toast::new(TEXT.to_owned());
        toast.push(TEXT.to_owned());
        let mut harness = open(toast);
        harness.state_mut().as_mut().unwrap().await_focus();
        harness.run_steps(2);
        harness.key_press(Key::Escape);
        harness.run_steps(3);
        assert!(
            harness
                .query_by_role_and_label(Role::Status, TEXT)
                .is_some()
        );
        assert!(!harness.state().as_ref().unwrap().is_empty());
        wait(&mut harness, 6.0);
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

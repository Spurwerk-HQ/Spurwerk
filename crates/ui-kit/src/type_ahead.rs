// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Typing the beginning of a text to jump to it in a list.

use std::borrow::Cow;

use eframe::egui::Event;
use eframe::egui::Ui;

/// The seconds after which typing starts a new search.
const TYPING_PAUSE: f64 = 1.0;

/// What the user has typed without a pause.
#[derive(Clone, Debug, Default)]
pub(crate) struct TypeAhead {
    typed: String,
    typed_at: f64,
}

impl TypeAhead {
    /// Whether more typing at `now` continues the search.
    pub(crate) fn is_running(&self, now: f64) -> bool {
        !self.typed.is_empty() && now - self.typed_at <= TYPING_PAUSE
    }

    /// Takes what was typed in this pass and returns the next of `count` entries whose text starts
    /// with it, looking from the entry `current` on and then from the first.
    pub(crate) fn follow<'a>(
        &mut self,
        ui: &Ui,
        current: usize,
        count: usize,
        text_of: impl Fn(usize) -> Cow<'a, str>,
    ) -> Option<usize> {
        let (now, typed) = ui.input_mut(|input| {
            let mut typed = String::new();
            input.events.retain(|event| {
                if let Event::Text(text) = event {
                    typed.push_str(text);
                }
                !matches!(event, Event::Text(_))
            });
            (input.time, typed)
        });
        if !self.is_running(now) {
            self.typed.clear();
        }
        if typed.is_empty() || (self.typed.is_empty() && typed.trim().is_empty()) {
            return None;
        }
        self.typed_at = now;
        self.typed.push_str(&typed.to_lowercase());

        let skipped = usize::from(self.typed.chars().count() == 1);
        (0..count)
            .cycle()
            .skip(current + skipped)
            .take(count)
            .find(|index| text_of(*index).to_lowercase().starts_with(&self.typed))
    }
}

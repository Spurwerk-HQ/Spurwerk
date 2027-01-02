// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The keys of the emergency stop, taken before anything else sees them (ADR-0011 rule 6).

use std::collections::BTreeSet;
use std::sync::Arc;

use eframe::egui::Context;
use eframe::egui::Event;
use eframe::egui::Key;
use eframe::egui::Modifiers;
use eframe::egui::Plugin;
use eframe::egui::RawInput;
use eframe::egui::ViewportId;
use spwk_emergency_stop::api::StopInput;

use crate::stop_desk::StopTrigger;

/// Triggers the emergency stop with Shift+Escape and Pause in every window, wherever the focus is.
#[derive(Debug)]
pub(crate) struct StopKeys {
    trigger: Arc<dyn StopTrigger>,
    /// The keys that triggered a stop and are still down, whose repetitions mean nothing.
    held: BTreeSet<(ViewportId, Key)>,
}

impl StopKeys {
    pub(crate) const fn new(trigger: Arc<dyn StopTrigger>) -> Self {
        Self {
            trigger,
            held: BTreeSet::new(),
        }
    }

    /// Returns whether the window behind may see `event`.
    fn lets_pass(&mut self, window: ViewportId, event: &Event) -> bool {
        let Event::Key {
            key,
            pressed,
            modifiers,
            ..
        } = event
        else {
            return true;
        };
        if !pressed {
            return !self.held.remove(&(window, *key));
        }
        if !is_stop(*key, *modifiers) {
            return !self.held.contains(&(window, *key));
        }
        if self.held.insert((window, *key)) {
            self.trigger.trigger(StopInput::Shortcut);
        }
        false
    }
}

/// Whether `key` stops the layout. Pause does so whatever else is held.
const fn is_stop(key: Key, held: Modifiers) -> bool {
    let is_shift_alone = held.shift && !held.alt && !held.ctrl && !held.command;
    matches!(key, Key::Pause) || (matches!(key, Key::Escape) && is_shift_alone)
}

impl Plugin for StopKeys {
    fn debug_name(&self) -> &'static str {
        "emergency-stop-keys"
    }

    fn input_hook(&mut self, _context: &Context, input: &mut RawInput) {
        let window = input.viewport_id;
        if !input.focused {
            self.held.retain(|(holder, _)| *holder != window);
        }
        input.events.retain(|event| self.lets_pass(window, event));
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;
    use std::sync::atomic::Ordering;

    use super::*;

    #[derive(Debug, Default)]
    struct Counter(AtomicUsize);

    impl StopTrigger for Counter {
        fn trigger(&self, input: StopInput) {
            assert_eq!(input, StopInput::Shortcut);
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    const fn event(key: Key, modifiers: Modifiers, pressed: bool) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }
    }

    /// The keys that pass and how often the stop was triggered.
    fn press(events: &[Event]) -> (Vec<Event>, usize) {
        let counter = Arc::new(Counter::default());
        let trigger: Arc<dyn StopTrigger> = Arc::<Counter>::clone(&counter);
        let mut keys = StopKeys::new(trigger);
        let mut passed = Vec::new();
        for event in events {
            let mut input = RawInput {
                events: vec![event.clone()],
                ..RawInput::default()
            };
            keys.input_hook(&Context::default(), &mut input);
            passed.extend(input.events);
        }
        (passed, counter.0.load(Ordering::SeqCst))
    }

    #[test]
    fn each_press_triggers_once_and_reaches_nothing_else() {
        for (key, held) in [
            (Key::Escape, Modifiers::SHIFT),
            (Key::Pause, Modifiers::NONE),
            (Key::Pause, Modifiers::CTRL),
        ] {
            let (down, up) = (event(key, held, true), event(key, Modifiers::NONE, false));
            // The second one is a repetition; Shift may be up before the last one.
            let events = [
                down.clone(),
                down.clone(),
                event(key, Modifiers::NONE, true),
                up.clone(),
                down,
                up,
            ];
            assert_eq!(press(&events), (Vec::new(), 2), "{key:?}");
        }
    }

    #[test]
    fn escape_without_shift_keeps_its_meaning() {
        let events = [
            event(Key::Escape, Modifiers::NONE, true),
            event(Key::Escape, Modifiers::NONE, false),
            event(Key::Escape, Modifiers::ALT, true),
        ];
        assert_eq!(press(&events), (events.to_vec(), 0));
    }
}

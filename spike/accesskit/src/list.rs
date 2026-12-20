// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The keyboard around the article list as `ui-kit` handles it (design system 11 §5), the start
//! focus, and the key log that shows which keys reached the app.

use std::time::Instant;

use eframe::egui::{self, Event, Id, Key, Modifiers};

use crate::app::{ARTICLES, SpikeApp};
use crate::combo::{self, ComboList, ListChange, OPTION_KEYS};

impl SpikeApp {
    /// Logs every key press that reached the app in this frame.
    pub(crate) fn log_keys(&mut self, ctx: &egui::Context) {
        let pressed: Vec<String> = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        modifiers,
                        ..
                    } => Some(format!("{modifiers:?}+{key:?}")),
                    _ => None,
                })
                .collect()
        });
        for key in pressed {
            let state = self.ui_state(ctx);
            self.log.line(format!("key {key}; {state}"));
        }
    }

    /// Opens the article list on Alt+Down while its field has the focus, as `ui-kit` does.
    pub(crate) fn list_shortcut(&mut self, ctx: &egui::Context) {
        if self.combo_list != ComboList::UiKit {
            return;
        }
        let Some(&field) = self.ids.get("insp.article") else {
            return;
        };
        if ctx.memory(|m| m.focused()) != Some(field) || egui::ComboBox::is_open(ctx, field) {
            return;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::ArrowDown)) {
            egui::Popup::open_id(ctx, combo::popup_id(field));
            self.log
                .line("inspector: article list opened with Alt+Down");
        }
    }

    /// Focuses the widget named by `--focus` once its time has come.
    pub(crate) fn drive_start_focus(&mut self, ctx: &egui::Context) {
        let Some((key, at)) = &self.start_focus else {
            return;
        };
        if Instant::now() < *at {
            ctx.request_repaint_after(at.saturating_duration_since(Instant::now()));
            return;
        }
        match self.ids.get(key.as_str()) {
            Some(id) => {
                ctx.memory_mut(|m| m.request_focus(*id));
                self.log.line(format!("start focus on {key}"));
            }
            None => self
                .log
                .line(format!("start focus: no widget registered as {key}")),
        }
        self.start_focus = None;
    }

    /// Applies the `ui-kit` behaviour after the article combo box `field` and logs what changed.
    ///
    /// `open` tells whether its list was shown in this frame, `options` holds its options' ids
    /// then, and `before` is the choice before this frame.
    pub(crate) fn follow_article_list(
        &mut self,
        ctx: &egui::Context,
        field: Id,
        open: bool,
        options: Vec<Id>,
        before: usize,
    ) {
        for (key, id) in OPTION_KEYS.iter().zip(&options) {
            self.ids.insert(key, *id);
        }
        combo::mark_list(ctx, field, "Article", open);
        let change =
            self.list_follow
                .follow(ctx, field, open, options, before, self.combo_open_focus);
        if let Some(change) = change {
            let state = self.ui_state(ctx);
            let text = match change {
                ListChange::Opened => "article list opened".to_owned(),
                ListChange::FocusedChoice => "focus moved to the current choice".to_owned(),
                ListChange::Closed { focus_returned } => {
                    format!("article list closed, focus returned to the field {focus_returned}")
                }
            };
            self.log.line(format!("inspector: {text}; {state}"));
        }
        if self.inspector.article != before {
            let article = ARTICLES
                .get(self.inspector.article)
                .copied()
                .unwrap_or_default();
            self.log
                .line(format!("inspector: article {article} chosen"));
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The actions of a dialog and their platform order.

use eframe::egui::InnerResponse;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::vec2;
use spwk_theme::api::LengthToken;

use super::ActionKind;
use super::Answer;
use super::Dialog;
use super::InitialFocus;
use super::activation;
use crate::button::Button;
use crate::button::ButtonVariant;
use crate::kit::Kit;
use crate::platform::Platform;

impl<'a, A> Dialog<'a, A> {
    /// Draws the actions in platform order and gives Cancel any pending initial focus.
    pub(super) fn buttons(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        focus: InitialFocus,
    ) -> InnerResponse<Option<Answer>> {
        let gap = kit.length(LengthToken::Space2);
        ui.spacing_mut().item_spacing = vec2(gap, gap);
        let row = self.button_row(kit.platform());
        let widths = row.iter().map(|(_, button)| button.width(ui, kit) + gap);
        let free = ui.available_width() + gap - widths.sum::<f32>();
        let actions = UiBuilder::new().scope_id(self.id.with("actions"));
        ui.scope_builder(actions, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.add_space(free.max(0.0));
                let mut answer = None;
                for (place, button) in row {
                    if place == Answer::Cancel && focus == InitialFocus::Pending {
                        let id = button.id(ui);
                        ui.memory_mut(|memory| memory.request_focus(id));
                    }
                    if let Answer::Action(index) = place {
                        activation::remember(ui, self.id, index, button.id(ui));
                    }
                    let response = button.show_fixed(ui, kit);
                    if response.has_focus()
                        && !ui.clip_rect().y_range().contains(response.rect.center().y)
                    {
                        response.scroll_to_me(None);
                    }
                    if response.clicked() {
                        answer = Some(place);
                    }
                }
                answer
            })
        })
        .inner
    }

    /// Windows puts the action first and Cancel last, the others the other way round.
    pub(super) fn button_row(&self, platform: Platform) -> Vec<(Answer, Button<'a>)> {
        let mut row: Vec<_> = self
            .actions
            .iter()
            .enumerate()
            .map(|(index, action)| {
                let button = Button::new(("action", index), action.label);
                let button = match action.kind {
                    ActionKind::Default => button.variant(ButtonVariant::Primary).answers_enter(),
                    ActionKind::Standard => button,
                    ActionKind::Destructive => button.variant(ButtonVariant::Destructive),
                };
                (Answer::Action(index), button)
            })
            .collect();
        row.sort_by_key(|(answer, _)| !self.is_default(*answer));
        row.push((Answer::Cancel, Button::new("cancel", self.cancel)));
        if platform != Platform::Windows {
            row.reverse();
        }
        row
    }

    fn is_default(&self, answer: Answer) -> bool {
        let Answer::Action(index) = answer else {
            return false;
        };
        self.actions
            .get(index)
            .is_some_and(|action| action.kind == ActionKind::Default)
    }
}

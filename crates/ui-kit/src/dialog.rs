// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The modal dialog (design system 12 §3, 13 §3 and §6).

use eframe::egui::AsIdSalt;
use eframe::egui::Color32;
use eframe::egui::FocusDirection;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::Margin;
use eframe::egui::Modal;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use flieder_egui::inputs::EditResponse;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MIN_DIALOG_WIDTH;
use spwk_theme::api::PAGES_DIALOG_HEIGHT;
use spwk_theme::api::PAGES_DIALOG_WIDTH;
use spwk_theme::api::PREVIEW_DIALOG_WIDTH;
use spwk_theme::api::TABLE_DIALOG_WIDTH;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::button::ButtonVariant;
use crate::container::Container;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::motion;
use crate::platform::Platform;
use crate::state;
use crate::text;

/// What a dialog asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DialogKind {
    /// Input or a decision; the focus starts on the first field.
    #[default]
    Input,
    /// A choice from a table, which has more width; the focus starts on the table.
    List,
    /// Choices beside a preview, which has much more width; the focus starts on the first field.
    Preview,
    /// Pages of settings, listed beside them; its size stays the same from page to page, and the
    /// focus starts on the first field.
    Pages,
    /// Consent to something that undo cannot reverse; the focus starts on Cancel.
    Confirmation,
}

/// What an action of a dialog stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ActionKind {
    /// The safe and likely action, which also answers Enter; at most one in a dialog.
    Default,
    /// Another action.
    Standard,
    /// An action that destroys something.
    Destructive,
}

/// What the user did with a dialog in this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogOutcome<A> {
    /// The dialog waits.
    Open,
    /// The user went back; close the dialog.
    Cancelled,
    /// The user chose an action; close the dialog and do it.
    Chosen(A),
}

/// A decision or an input that the user gives before going on.
#[derive(Clone, Debug)]
#[must_use = "a dialog does nothing until it is shown"]
pub struct Dialog<'a, A> {
    id: Id,
    title: &'a str,
    description: Option<&'a str>,
    kind: DialogKind,
    cancel: &'a str,
    actions: Vec<Action<'a, A>>,
}

#[derive(Clone, Debug)]
struct Action<'a, A> {
    kind: ActionKind,
    label: &'a str,
    value: A,
}

/// What an open dialog remembers.
#[derive(Clone, Copy)]
struct Opened {
    /// What had the focus before.
    origin: Option<Id>,
    at: f64,
    focus: InitialFocus,
    /// The height of the margins, the title, the description and the buttons.
    frame_height: f32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum InitialFocus {
    Pending,
    Given,
}

/// The button that was activated.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Answer {
    Cancel,
    Action(usize),
}

impl<'a, A> Dialog<'a, A> {
    /// A dialog with a key that is unique in the program, and the label of the button that goes
    /// back without doing anything.
    pub fn new(key: impl AsIdSalt, title: &'a str, cancel: &'a str) -> Self {
        Self {
            id: Id::unique(key),
            title,
            description: None,
            kind: DialogKind::Input,
            cancel,
            actions: Vec::new(),
        }
    }

    /// Explains the dialog in its first paragraph.
    pub const fn description(mut self, description: &'a str) -> Self {
        self.description = Some(description);
        self
    }

    /// Sets what the dialog asks for.
    pub const fn kind(mut self, kind: DialogKind) -> Self {
        self.kind = kind;
        self
    }

    /// Adds a button that answers with `value`.
    pub fn action(mut self, kind: ActionKind, label: &'a str, value: A) -> Self {
        self.actions.push(Action { kind, label, value });
        self
    }

    /// Shows the dialog over the window of `ui`, with `content` below the description.
    ///
    /// Call it in every frame until it answers. The focus then returns to where it was.
    pub fn show(self, ui: &Ui, kit: &Kit, content: impl FnOnce(&mut Ui)) -> DialogOutcome<A> {
        self.show_with_editor(ui, kit, |ui| {
            content(ui);
            EditResponse::default()
        })
    }

    /// Routes a submitted Flieder editor to the default action of the top modal.
    pub fn show_with_editor(
        self,
        ui: &Ui,
        kit: &Kit,
        content: impl FnOnce(&mut Ui) -> EditResponse,
    ) -> DialogOutcome<A> {
        let mut decision = EditResponse::default();
        let mut opened = state::take(ui, self.id).unwrap_or_else(|| {
            let origin = focus::focused(ui);
            if let Some(origin) = origin {
                ui.memory_mut(|memory| memory.surrender_focus(origin));
            }
            Opened {
                origin,
                at: ui.input(|input| input.time),
                focus: InitialFocus::Pending,
                frame_height: 0.0,
            }
        });
        let area = Modal::default_area(self.id)
            .fade_in(false)
            .role(Role::GenericContainer);
        let modal = Modal::new(self.id)
            .area(area)
            .backdrop_color(Color32::TRANSPARENT)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                ui.set_opacity(motion::entrance(ui, kit, opened.at));
                self.surface(ui, kit, &mut opened, |ui| decision = content(ui))
            });

        let mut answer = modal.inner;
        if modal.is_top_modal && answer.is_none() {
            answer = self.answer_by_key(ui, kit, decision);
        }
        let Some(answer) = answer else {
            state::keep(ui, self.id, opened);
            return DialogOutcome::Open;
        };
        focus::return_to_or_drop(ui, opened.origin);
        let chosen = match answer {
            Answer::Cancel => None,
            Answer::Action(index) => self.actions.into_iter().nth(index),
        };
        chosen.map_or(DialogOutcome::Cancelled, |action| {
            DialogOutcome::Chosen(action.value)
        })
    }

    fn answer_by_key(&self, ui: &Ui, kit: &Kit, decision: EditResponse) -> Option<Answer> {
        if keys::take_cancel(ui, kit) {
            return Some(Answer::Cancel);
        }
        let default = self
            .actions
            .iter()
            .position(|action| action.kind == ActionKind::Default)?;
        (decision.submitted || keys::take(ui, Key::Enter)).then_some(Answer::Action(default))
    }

    fn surface(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        opened: &mut Opened,
        content: impl FnOnce(&mut Ui),
    ) -> Option<Answer> {
        let role = match self.kind {
            DialogKind::Input | DialogKind::List | DialogKind::Preview | DialogKind::Pages => {
                Role::Dialog
            }
            DialogKind::Confirmation => Role::AlertDialog,
        };
        let place = Container {
            id: self.id,
            role,
            name: self.title,
        };
        let frame = Frame::NONE
            .fill(kit.colour(ColourToken::DialogFill))
            .stroke(kit.transient_border(ColourToken::DialogBorder))
            .inner_margin(Margin::from(kit.length(LengthToken::Space6)));
        place.show(ui, |ui| {
            ui.accesskit_node_builder(ui.unique_id(), |node| {
                node.set_modal();
                if let Some(description) = self.description {
                    node.set_description(description);
                }
            });
            frame
                .show(ui, |ui| {
                    ui.set_width(self.width(ui, kit) - frame.total_margin().sum().x);
                    ui.set_max_height(ui.content_rect().height());
                    let answer = self.body(ui, kit, opened, content);
                    opened.frame_height += frame.total_margin().sum().y;
                    answer
                })
                .inner
        })
    }

    /// The width that shows all buttons in one row, and a table or a preview well, where the
    /// window is wide enough; all but the smallest width grow with the text.
    fn width(&self, ui: &Ui, kit: &Kit) -> f32 {
        let gap = kit.length(LengthToken::Space2);
        let row = self.button_row(kit.platform());
        let widths = row
            .iter()
            .map(|(_, button)| button.action_width(ui, kit) + gap);
        let buttons = widths.sum::<f32>() + 2.0 * kit.length(LengthToken::Space6);
        let content = match self.kind {
            DialogKind::List => TABLE_DIALOG_WIDTH.get(),
            DialogKind::Preview => PREVIEW_DIALOG_WIDTH.get(),
            DialogKind::Pages => PAGES_DIALOG_WIDTH.get(),
            DialogKind::Input | DialogKind::Confirmation => MIN_DIALOG_WIDTH.get(),
        };
        buttons
            .max(content * kit.text_growth())
            .min(ui.content_rect().width())
            .max(MIN_DIALOG_WIDTH.get())
    }

    fn body(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        opened: &mut Opened,
        content: impl FnOnce(&mut Ui),
    ) -> Option<Answer> {
        ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space4);
        let gives_focus = opened.focus == InitialFocus::Pending && !ui.is_sizing_pass();
        if gives_focus {
            opened.focus = InitialFocus::Given;
        }
        if gives_focus && self.kind != DialogKind::Confirmation {
            ui.memory_mut(|memory| memory.move_focus(FocusDirection::Next));
        }

        let title = (TextToken::Subtitle, ColourToken::TextPrimary);
        text::paragraph(ui, kit, self.id.with("title"), self.title, title);
        if let Some(description) = self.description {
            let style = (TextToken::Body, ColourToken::TextPrimary);
            let id = self.id.with("description");
            text::paragraph(ui, kit, id, description, style);
        }
        let distance = 2.0 * kit.length(LengthToken::Space2);
        let free = ui.content_rect().height() - distance - opened.frame_height;
        let free = free.max(kit.length(LengthToken::SizeControl));
        let least = match self.kind {
            DialogKind::Pages => {
                let density_scale =
                    kit.density.target() / flieder_egui::Density::Comfortable.target();
                free.min(PAGES_DIALOG_HEIGHT.get() * kit.text_growth() * density_scale.max(1.0))
            }
            DialogKind::Input
            | DialogKind::List
            | DialogKind::Preview
            | DialogKind::Confirmation => 0.0,
        };
        let scrolled = ScrollArea::vertical()
            .animated(self.kind != DialogKind::Pages)
            .auto_shrink([false, true])
            .max_height(free)
            .min_scrolled_height(least)
            .show(ui, |ui| {
                ui.set_min_height(least);
                content(ui);
            });
        let cancel_focus = if self.kind == DialogKind::Confirmation && gives_focus {
            InitialFocus::Pending
        } else {
            InitialFocus::Given
        };
        let answer = self.buttons(ui, kit, cancel_focus);
        opened.frame_height = ui.min_rect().height() - scrolled.inner_rect.height();
        answer
    }

    /// Draws the buttons in the platform's order; Cancel takes the focus where it is pending.
    fn buttons(&self, ui: &mut Ui, kit: &Kit, focus: InitialFocus) -> Option<Answer> {
        let gap = kit.length(LengthToken::Space2);
        ui.spacing_mut().item_spacing = vec2(gap, gap);
        let row = self.button_row(kit.platform());
        let widths = row
            .iter()
            .map(|(_, button)| button.action_width(ui, kit) + gap);
        let free = ui.available_width() + gap - widths.sum::<f32>();
        ui.horizontal_wrapped(|ui| {
            ui.add_space(free.max(0.0));
            let mut answer = None;
            for (place, button) in row {
                let response = button.show(ui, kit);
                if place == Answer::Cancel && focus == InitialFocus::Pending {
                    response.request_focus();
                }
                if response.clicked() {
                    answer = Some(place);
                }
            }
            answer
        })
        .inner
    }

    /// Windows puts the action first and Cancel last, the others the other way round.
    fn button_row(&self, platform: Platform) -> Vec<(Answer, Button<'a>)> {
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

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The modal dialog (design system 12 §3, 13 §3 and §6).

pub(crate) mod activation;
mod place;

use std::time::Duration;

use eframe::egui::AsIdSalt;
use eframe::egui::Color32;
use eframe::egui::FocusDirection;
use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::InnerResponse;
use eframe::egui::Key;
use eframe::egui::Margin;
use eframe::egui::Modal;
use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::DurationToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MIN_DIALOG_WIDTH;
use spwk_theme::api::TextToken;

use crate::button::Button;
use crate::button::ButtonVariant;
use crate::container::Container;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::platform::Platform;
use crate::safety_row;
use crate::state;
use crate::text;

use self::place::Place;
use self::place::Room;

/// What a dialog asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DialogKind {
    /// Input or a decision; the focus starts on the first field.
    #[default]
    Input,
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
    buttons_height: f32,
    size: Vec2,
    place: Place,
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
                buttons_height: 0.0,
                size: Vec2::ZERO,
                place: Place::Middle,
            }
        });
        let room = room(ui, kit);
        opened.place = room.place(opened.size);
        let area = Modal::default_area(self.id)
            .fade_in(false)
            .role(Role::GenericContainer);
        let area = room.arrange(area, opened.place);
        let modal = Modal::new(self.id)
            .area(area)
            .backdrop_color(Color32::TRANSPARENT)
            .frame(Frame::NONE)
            .show(ui, |ui| {
                ui.set_opacity(opacity(ui, kit, opened.at));
                self.surface(ui, kit, &mut opened, content)
            });
        opened.size = modal.response.rect.size();
        if room.place(opened.size) != opened.place {
            ui.request_discard("dialog-moves");
        }

        let mut answer = modal.inner;
        if modal.is_top_modal && answer.is_none() {
            answer = self.answer_by_key(ui, kit);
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

    fn answer_by_key(&self, ui: &Ui, kit: &Kit) -> Option<Answer> {
        if keys::take_cancel(ui, kit) {
            return Some(Answer::Cancel);
        }
        let default = self
            .actions
            .iter()
            .position(|action| action.kind == ActionKind::Default)?;
        keys::take(ui, Key::Enter).then_some(Answer::Action(default))
    }

    fn surface(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        opened: &mut Opened,
        content: impl FnOnce(&mut Ui),
    ) -> Option<Answer> {
        let role = match self.kind {
            DialogKind::Input => Role::Dialog,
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
                    let answer = self.body(ui, kit, opened, content);
                    opened.frame_height += frame.total_margin().sum().y;
                    answer
                })
                .inner
        })
    }

    /// The width that shows all buttons in one row, where the window is wide enough.
    fn width(&self, ui: &Ui, kit: &Kit) -> f32 {
        let gap = kit.length(LengthToken::Space2);
        let row = self.button_row(kit.platform());
        let widths = row.iter().map(|(_, button)| button.width(ui, kit) + gap);
        let buttons = widths.sum::<f32>() + 2.0 * kit.length(LengthToken::Space6);
        buttons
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
        if gives_focus && self.kind == DialogKind::Input {
            ui.memory_mut(|memory| memory.move_focus(FocusDirection::Next));
        }

        let room = room(ui, kit);
        let inset = room.inset(opened.place) - kit.length(LengthToken::Space6);
        let scrolls_whole = matches!(opened.place, Place::Under(_));
        if !scrolls_whole {
            self.head(ui, kit);
        }
        let least = kit.length(LengthToken::SizeControl);
        let margins = 2.0 * kit.length(LengthToken::Space6) + kit.length(LengthToken::Space4);
        let above = room.most_height(opened.place) - margins - opened.buttons_height;
        let buttons_scroll = scrolls_whole && above < inset.max(0.0) + least;
        let cancel_focus = if self.kind == DialogKind::Confirmation && gives_focus {
            InitialFocus::Pending
        } else {
            InitialFocus::Given
        };
        let free = room.most_height(opened.place) - opened.frame_height;
        let scrolled = ScrollArea::vertical()
            .auto_shrink([false, true])
            .max_height(free.max(least))
            .show(ui, |ui| {
                if scrolls_whole {
                    ui.add_space(inset.max(0.0));
                    self.head(ui, kit);
                }
                content(ui);
                buttons_scroll.then(|| self.buttons(ui, kit, cancel_focus))
            });
        let buttons = scrolled
            .inner
            .unwrap_or_else(|| self.buttons(ui, kit, cancel_focus));
        opened.buttons_height = buttons.response.rect.height();
        opened.frame_height = ui.min_rect().height() - scrolled.inner_rect.height();
        buttons.inner
    }

    /// Draws the title and the description.
    fn head(&self, ui: &mut Ui, kit: &Kit) {
        let title = (TextToken::Subtitle, ColourToken::TextPrimary);
        text::paragraph(ui, kit, self.id.with("title"), self.title, title);
        if let Some(description) = self.description {
            let style = (TextToken::Body, ColourToken::TextPrimary);
            let id = self.id.with("description");
            text::paragraph(ui, kit, id, description, style);
        }
    }

    /// Draws the buttons in the platform's order; Cancel takes the focus where it is pending.
    fn buttons(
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
                if button.show(ui, kit).clicked() {
                    answer = Some(place);
                }
            }
            answer
        })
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

fn room(ui: &Ui, kit: &Kit) -> Room {
    Room {
        window: ui.content_rect(),
        occupied: safety_row::occupied(ui),
        distance: kit.length(LengthToken::Space2),
        control: kit.length(LengthToken::SizeSafetyMin),
    }
}

/// How far the dialog has faded in since `opened_at`, from 0 to 1.
fn opacity(ui: &Ui, kit: &Kit, opened_at: f64) -> f32 {
    let duration = kit.theme().duration(DurationToken::MotionNormal);
    let elapsed = ui.input(|input| input.time) - opened_at;
    let elapsed = Duration::try_from_secs_f64(elapsed).unwrap_or(duration);
    if elapsed >= duration {
        return 1.0;
    }
    ui.request_repaint();
    elapsed.div_duration_f32(duration)
}

#[cfg(test)]
mod tests;

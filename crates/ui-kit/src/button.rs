// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The button (design system 10 §1).

use std::sync::Arc;

use eframe::egui::AsIdSalt;
use eframe::egui::Galley;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use flieder_egui::Action;
use flieder_egui::ControlLayout;
use flieder_egui::ViewTheme;
use flieder_egui::design::ControlRole;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::text;

/// What a button stands for beside the others.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    /// One action among others.
    #[default]
    Standard,
    /// The one likely action of its context.
    Primary,
    /// An action that destroys something.
    Destructive,
}

/// Starts a command where it sits.
#[derive(Clone, Copy, Debug)]
#[must_use = "a button does nothing until it is shown"]
pub struct Button<'a> {
    key: IdSalt,
    label: &'a str,
    variant: ButtonVariant,
    role: Role,
    shortcut: Option<&'a str>,
}

/// How the pointer and the program's state change the look of a button.
#[derive(Clone, Copy)]
pub(crate) enum Condition {
    Rest,
    Hover,
    Pressed,
    Disabled,
}

impl<'a> Button<'a> {
    /// A button with a key that is unique among the elements beside it and the same in every
    /// frame.
    pub fn new(key: impl AsIdSalt, label: &'a str) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            variant: ButtonVariant::Standard,
            role: Role::Button,
            shortcut: None,
        }
    }

    /// Sets what the button stands for.
    pub const fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Names the shortcut of the command to assistive technology.
    pub const fn shortcut(mut self, shortcut: &'a str) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Marks the button that answers Enter in a dialog.
    pub(crate) const fn answers_enter(mut self) -> Self {
        self.role = Role::DefaultButton;
        self
    }

    /// Stable identity for the action scope or the fixed caption.
    pub(crate) fn id(&self, ui: &Ui) -> Id {
        ui.make_persistent_id(self.key)
    }

    /// Measures the action with the same profile used to draw it.
    pub(crate) fn action_width(&self, ui: &Ui, kit: &Kit) -> f32 {
        self.action(ui, kit)
            .map_or_else(|| self.width(ui, kit), |action| action.width(ui))
    }

    /// Measures a fixed caption.
    pub(crate) fn width(&self, ui: &Ui, kit: &Kit) -> f32 {
        let font = ControlLayout::new(ui, ControlRole::Action).font;
        let label = text::line(ui, self.label, font, f32::INFINITY);
        (label.size().x + 2.0 * kit.length(LengthToken::Space3))
            .max(kit.length(LengthToken::SizeTargetMin))
    }

    fn action(&self, ui: &Ui, kit: &Kit) -> Option<Action<'a>> {
        let view = action_view(kit)?;
        let id = self.id(ui);
        let action = match self.variant {
            ButtonVariant::Standard => Action::new(id, self.label),
            ButtonVariant::Primary => Action::primary(id, self.label, &view.palette),
            ButtonVariant::Destructive => Action::destructive(id, self.label),
        };
        let action = if self.role == Role::DefaultButton {
            action.default_button()
        } else {
            action
        };
        Some(match self.shortcut {
            Some(caption) => action.shortcut(caption),
            None => action,
        })
    }

    /// Adds the button to `ui`; the response tells when it was activated.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Response {
        if let Some(action) = self.action(ui, kit) {
            let response = ui.add(action);
            activate(ui, &response);
            focus::reveal_input(ui, &response);
            return response;
        }
        self.show_fixed(ui, kit)
    }

    /// Preserves the measured caption and focus identity in a fixed row.
    pub(crate) fn show_fixed(self, ui: &mut Ui, kit: &Kit) -> Response {
        self.show_caption(ui, kit, self.label)
    }

    /// Draws a shorter caption while retaining the complete name for assistive technology.
    pub(crate) fn show_caption(self, ui: &mut Ui, kit: &Kit, caption: &str) -> Response {
        let id = self.id(ui);
        let (response, label) = place(ui, kit, id, caption);
        self.expose(ui, &response);
        let condition = Condition::of(kit, &response);
        paint(ui, kit, &response, label, self.face(condition));
        response
    }

    fn expose(&self, ui: &Ui, response: &Response) {
        response.widget_info(|| WidgetInfo::labeled(self.role, ui.is_enabled(), self.label));
        if let Some(shortcut) = self.shortcut {
            ui.accesskit_node_builder(response.id, |node| node.set_keyboard_shortcut(shortcut));
        }
    }

    /// The colours in this condition.
    pub(crate) fn face(&self, condition: Condition) -> Face {
        use ColourToken as Token;
        let (border, content) = match self.variant {
            ButtonVariant::Standard => (Token::ButtonBorderRest, Token::ButtonLabelRest),
            ButtonVariant::Primary => (
                Token::ButtonPrimaryBorderRest,
                Token::ButtonPrimaryLabelRest,
            ),
            ButtonVariant::Destructive => (
                Token::ButtonDestructiveBorderRest,
                Token::ButtonDestructiveLabelRest,
            ),
        };
        let (fill, border, content) = match (condition, self.variant) {
            (Condition::Disabled, _) => (
                Token::ButtonFillRest,
                Token::ButtonBorderDisabled,
                Token::ButtonLabelDisabled,
            ),
            (Condition::Rest, ButtonVariant::Primary) => {
                (Token::ButtonPrimaryFillRest, border, content)
            }
            (Condition::Hover | Condition::Pressed, ButtonVariant::Primary) => (
                Token::ButtonPrimaryFillRest,
                Token::ButtonPrimaryBorderHover,
                content,
            ),
            (Condition::Rest, _) => (Token::ButtonFillRest, border, content),
            (Condition::Hover, _) => (Token::ButtonFillHover, border, content),
            (Condition::Pressed, _) => (Token::ButtonFillPressed, border, content),
        };
        Face {
            fill,
            border,
            content,
        }
    }
}

/// The colours of a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Face {
    pub(crate) fill: ColourToken,
    pub(crate) border: ColourToken,
    /// The label.
    pub(crate) content: ColourToken,
}

/// Takes the room of the button `id` and follows what the user does with it.
pub(crate) fn place(ui: &mut Ui, kit: &Kit, id: Id, label: &str) -> (Response, Arc<Galley>) {
    let layout = ControlLayout::new(ui, ControlRole::Action);
    let label = text::line(ui, label, layout.font, f32::INFINITY);
    let padding = kit.length(LengthToken::Space3);
    let height = kit.length(LengthToken::SizeControl).max(layout.minimum.y);
    let (_, rect) = ui.allocate_space(vec2(
        (label.size().x + 2.0 * padding).max(kit.length(LengthToken::SizeTargetMin)),
        height,
    ));
    let response = ui.interact(rect, id, Sense::click());
    activate(ui, &response);
    (response, label)
}

pub(crate) fn action_view(kit: &Kit) -> Option<ViewTheme> {
    crate::style::view(kit)
}

pub(crate) fn activate(ui: &Ui, response: &Response) {
    if response.clicked() {
        response.request_focus();
        keys::take_activation(ui);
    }
}

/// Draws a button and what the pointer and the focus add to it.
pub(crate) fn paint(ui: &Ui, kit: &Kit, response: &Response, label: Arc<Galley>, face: Face) {
    let rect = response.rect;
    ui.painter().rect(
        rect,
        kit.radius(LengthToken::RadiusControl),
        kit.colour(face.fill),
        kit.stroke(LengthToken::StrokeControl, face.border),
        StrokeKind::Inside,
    );
    let place = rect.shrink2(vec2(kit.length(LengthToken::Space3), 0.0));
    text::paint_line(ui, place, label, kit.colour(face.content));
    if kit.shows_hover(response) || kit.shows_press(response) {
        crate::hover::paint_outline(ui, kit, rect);
    }
    if kit.shows_focus(ui, response) {
        focus::paint_ring(ui, kit, rect);
    }
}

impl Condition {
    pub(crate) fn of(kit: &Kit, response: &Response) -> Self {
        if !response.enabled() {
            Self::Disabled
        } else if kit.shows_press(response) {
            Self::Pressed
        } else if kit.shows_hover(response) {
            Self::Hover
        } else {
            Self::Rest
        }
    }
}

#[cfg(test)]
mod tests;

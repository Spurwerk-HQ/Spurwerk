// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The button (design system 10 §1).

use eframe::egui::AsIdSalt;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::StrokeKind;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::focus;
use crate::hover;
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
enum Condition {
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

    /// The id of the button when it is shown in `ui`.
    pub(crate) fn id(&self, ui: &Ui) -> Id {
        ui.make_persistent_id(self.key)
    }

    /// The width of the button when it is shown.
    pub(crate) fn width(&self, ui: &Ui, kit: &Kit) -> f32 {
        let font = kit.font(TextToken::Body);
        let label = text::line(ui, self.label, font, f32::INFINITY);
        label.size().x + 2.0 * kit.length(LengthToken::Space3)
    }

    /// Adds the button to `ui`; the response tells when it was activated.
    pub fn show(self, ui: &mut Ui, kit: &Kit) -> Response {
        let id = self.id(ui);
        let label = text::line(ui, self.label, kit.font(TextToken::Body), f32::INFINITY);
        let padding = kit.length(LengthToken::Space3);
        let height = kit.length(LengthToken::SizeControl);
        let (_, rect) = ui.allocate_space(vec2(label.size().x + 2.0 * padding, height));
        let response = ui.interact(rect, id, Sense::click());
        if response.clicked() {
            response.request_focus();
            keys::take_activation(ui);
        }
        self.expose(ui, &response);

        let condition = Condition::of(&response);
        let (fill, border, content) = self.colours(condition);
        ui.painter().rect(
            rect,
            kit.radius(LengthToken::RadiusControl),
            kit.colour(fill),
            kit.stroke(LengthToken::StrokeControl, border),
            StrokeKind::Inside,
        );
        if matches!(condition, Condition::Hover | Condition::Pressed) {
            hover::paint_outline(ui, kit, rect);
        }
        text::paint_line(
            ui,
            rect.shrink2(vec2(padding, 0.0)),
            label,
            kit.colour(content),
        );
        if response.has_focus() && focus::is_visible(ui) {
            focus::paint_ring(ui, kit, rect);
        }
        response
    }

    fn expose(&self, ui: &Ui, response: &Response) {
        response.widget_info(|| WidgetInfo::labeled(self.role, ui.is_enabled(), self.label));
        if let Some(shortcut) = self.shortcut {
            ui.accesskit_node_builder(response.id, |node| node.set_keyboard_shortcut(shortcut));
        }
    }

    /// Fill, border and label.
    fn colours(&self, condition: Condition) -> (ColourToken, ColourToken, ColourToken) {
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
        match (condition, self.variant) {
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
        }
    }
}

impl Condition {
    fn of(response: &Response) -> Self {
        if !response.enabled() {
            Self::Disabled
        } else if response.is_pointer_button_down_on() && response.contains_pointer() {
            Self::Pressed
        } else if response.hovered() {
            Self::Hover
        } else {
            Self::Rest
        }
    }
}

#[cfg(test)]
mod tests;

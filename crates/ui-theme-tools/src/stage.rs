// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How the pages lay out their examples.

use std::borrow::Cow;

use eframe::egui::Rect;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::Vec2;
use eframe::egui::vec2;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::Pose;
use spwk_ui_kit::api::Section;

/// The width of an example in font sizes, so that it grows with the text.
const CELL_WIDTH: f32 = 12.0;

/// The same for a safety control.
const SAFETY_CELL_WIDTH: f32 = 23.0;

/// The look and the language of the examples.
#[derive(Clone, Copy)]
pub(crate) struct Stage<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
}

/// The state in which an example stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum ExampleState {
    Rest,
    Posed(Pose),
    Unavailable,
}

impl ExampleState {
    const ALL: [Self; 5] = [
        Self::Rest,
        Self::Posed(Pose::Hovered),
        Self::Posed(Pose::Pressed),
        Self::Posed(Pose::Focused),
        Self::Unavailable,
    ];

    const POSES: [Self; 4] = [
        Self::Rest,
        Self::Posed(Pose::Hovered),
        Self::Posed(Pose::Pressed),
        Self::Posed(Pose::Focused),
    ];

    const fn name(self) -> MessageId {
        match self {
            Self::Rest => MessageId::new("gallery-state-rest"),
            Self::Posed(Pose::Hovered) => MessageId::new("gallery-state-hovered"),
            Self::Posed(Pose::Pressed) => MessageId::new("gallery-state-pressed"),
            Self::Posed(Pose::Focused) => MessageId::new("gallery-state-focused"),
            Self::Unavailable => MessageId::new("gallery-state-unavailable"),
        }
    }
}

impl<'a> Stage<'a> {
    pub(crate) fn text(self, id: MessageId) -> Cow<'a, str> {
        self.translator.text(id)
    }

    /// Adds `content` below a heading.
    pub(crate) fn section(self, ui: &mut Ui, title: MessageId, content: impl FnOnce(&mut Ui)) {
        let heading = self.text(title);
        Section::new(title.as_str(), &heading).show(ui, self.kit, content);
    }

    /// Shows a component below a heading in each state of a control.
    ///
    /// `show` draws it with the given kit and the name of the state as its label.
    pub(crate) fn states(
        self,
        ui: &mut Ui,
        title: MessageId,
        show: impl FnMut(&mut Ui, &Kit, &str),
    ) {
        self.examples(ui, title, (&ExampleState::ALL, CELL_WIDTH), show);
    }

    /// The same for what is never unavailable as a whole.
    pub(crate) fn poses(
        self,
        ui: &mut Ui,
        title: MessageId,
        show: impl FnMut(&mut Ui, &Kit, &str),
    ) {
        self.examples(ui, title, (&ExampleState::POSES, CELL_WIDTH), show);
    }

    /// The same for a safety control, which has a larger text that is never cut.
    pub(crate) fn safety_poses(
        self,
        ui: &mut Ui,
        title: MessageId,
        show: impl FnMut(&mut Ui, &Kit, &str),
    ) {
        self.examples(ui, title, (&ExampleState::POSES, SAFETY_CELL_WIDTH), show);
    }

    fn examples(
        self,
        ui: &mut Ui,
        title: MessageId,
        (states, width): (&[ExampleState], f32),
        mut show: impl FnMut(&mut Ui, &Kit, &str),
    ) {
        self.section(ui, title, |ui| {
            self.cells_of(ui, width, states, |ui, state| {
                let name = self.text(state.name());
                match state {
                    ExampleState::Rest => show(ui, self.kit, &name),
                    ExampleState::Posed(pose) => show(ui, &self.kit.posed(pose), &name),
                    ExampleState::Unavailable => {
                        ui.disable();
                        show(ui, self.kit, &name);
                    }
                }
            });
        });
    }

    /// Shows an example of each of `items`, side by side as far as the width allows.
    pub(crate) fn cells<Item: Copy>(
        self,
        ui: &mut Ui,
        items: &[Item],
        show: impl FnMut(&mut Ui, Item),
    ) {
        self.cells_of(ui, CELL_WIDTH, items, show);
    }

    /// The same with cells that are this many font sizes wide.
    fn cells_of<Item: Copy>(
        self,
        ui: &mut Ui,
        width: f32,
        items: &[Item],
        mut show: impl FnMut(&mut Ui, Item),
    ) {
        let gap = self.kit.length(LengthToken::Space4);
        let room = ui.available_width();
        let width = (width * self.kit.font(TextToken::Body).size).min(room);
        ui.spacing_mut().item_spacing = Vec2::splat(gap);
        let mut places = items.iter().copied().enumerate().peekable();
        while places.peek().is_some() {
            ui.horizontal_top(|ui| {
                let mut used = 0.0;
                while used + width <= room
                    && let Some((place, item)) = places.next()
                {
                    ui.push_id(place, |ui| {
                        ui.vertical(|ui| {
                            ui.set_width(width);
                            ui.spacing_mut().item_spacing.y = self.kit.length(LengthToken::Space2);
                            show(ui, item);
                        });
                    });
                    used += width + gap;
                }
            });
        }
    }
    /// Shows a text above or below an example.
    pub(crate) fn caption(self, ui: &mut Ui, id: MessageId) {
        Paragraph::new(id.as_str(), &self.text(id)).show(ui, self.kit);
    }

    /// Gives `content`, which fills its space, the width of `ui` and this many controls of height.
    pub(crate) fn boxed(self, ui: &mut Ui, controls: f32, content: impl FnOnce(&mut Ui)) {
        let rect = self.space(ui, controls);
        ui.scope_builder(UiBuilder::new().max_rect(rect), content);
    }

    /// Takes the width of `ui` and this many controls of height.
    pub(crate) fn space(self, ui: &mut Ui, controls: f32) -> Rect {
        let height = controls * self.kit.length(LengthToken::SizeControl);
        let size = vec2(ui.available_width(), height);
        ui.allocate_exact_size(size, Sense::hover()).0
    }
}

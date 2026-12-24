// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog with its pages.

use eframe::egui::Ui;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::LengthUnit;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::PageList;

use crate::containers;
use crate::control_panel;
use crate::controls;
use crate::fields;
use crate::overlays::Overlays;
use crate::plan::PlanPage;
use crate::safety::SafetyPage;
use crate::samples::Samples;
use crate::stage::Stage;
use crate::throttle::ThrottlePage;
use crate::tokens;

/// The names that the user picks from, and the one in use.
#[derive(Clone, Copy, Debug)]
pub struct Choices<'a> {
    /// The names.
    pub names: &'a [&'a str],
    /// The place of the one in use; `None` if it is not among them.
    pub selected: Option<usize>,
}

/// What the gallery draws with.
#[derive(Clone, Copy, Debug)]
pub struct GalleryView<'a> {
    /// The look that is judged.
    pub kit: &'a Kit,
    /// The language.
    pub translator: &'a Translator,
    /// The themes.
    pub themes: Choices<'a>,
    /// The scales of the program.
    pub scales: Choices<'a>,
    /// The unit in which the plan gives lengths.
    pub lengths: LengthUnit,
}

/// What the user did with the gallery.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GalleryAnswer {
    /// Nothing beyond it.
    Open,
    /// It closes.
    Closed,
    /// It goes on with the theme at this place.
    Theme(usize),
    /// It goes on with the scale at this place.
    Scale(usize),
}

/// The gallery with what the user tries out in it.
#[derive(Debug, Default)]
pub struct Gallery {
    page: Page,
    samples: Samples,
    overlays: Overlays,
    plan: PlanPage,
    throttle: ThrottlePage,
    safety: SafetyPage,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Controls,
    Fields,
    Containers,
    Plan,
    Throttle,
    Safety,
    ControlPanel,
    Tokens,
}

impl Page {
    const ALL: [Self; 8] = [
        Self::Controls,
        Self::Fields,
        Self::Containers,
        Self::Plan,
        Self::Throttle,
        Self::Safety,
        Self::ControlPanel,
        Self::Tokens,
    ];

    const fn title(self) -> MessageId {
        match self {
            Self::Controls => MessageId::new("gallery-controls"),
            Self::Fields => MessageId::new("gallery-fields"),
            Self::Containers => MessageId::new("gallery-containers"),
            Self::Plan => MessageId::new("gallery-plan"),
            Self::Throttle => MessageId::new("gallery-throttle"),
            Self::Safety => MessageId::new("gallery-safety"),
            Self::ControlPanel => MessageId::new("gallery-control-panel"),
            Self::Tokens => MessageId::new("gallery-tokens"),
        }
    }
}

impl Gallery {
    /// Shows the gallery over the window of `ui`, in every frame until it closes.
    pub fn show(&mut self, ui: &Ui, view: &GalleryView<'_>) -> GalleryAnswer {
        let stage = Stage {
            kit: view.kit,
            translator: view.translator,
        };
        let title = stage.text(MessageId::new("gallery-title"));
        let close = stage.text(MessageId::new("dialog-close"));
        let dialog = Dialog::<()>::new("gallery", &title, &close).kind(DialogKind::Preview);
        let mut answer = GalleryAnswer::Open;
        let outcome = dialog.show(ui, view.kit, |ui| {
            answer = look_fields(ui, stage, view);
            self.pages(ui, stage, view.lengths);
        });
        self.overlays.show(ui, stage);
        match outcome {
            DialogOutcome::Open => answer,
            DialogOutcome::Cancelled | DialogOutcome::Chosen(()) => GalleryAnswer::Closed,
        }
    }

    fn pages(&mut self, ui: &mut Ui, stage: Stage<'_>, lengths: LengthUnit) {
        let label = stage.text(MessageId::new("gallery-pages"));
        let names = Page::ALL.map(|page| stage.text(page.title()));
        let names = names.each_ref().map(AsRef::as_ref);
        let selected = Page::ALL.iter().position(|page| *page == self.page);
        let page = self.page;
        let list = PageList::new("pages", &label, &names);
        let chosen = list.show(
            ui,
            stage.kit,
            selected.unwrap_or_default(),
            |ui| match page {
                Page::Controls => controls::show(ui, stage, &mut self.samples),
                Page::Fields => fields::show(ui, stage, &mut self.samples),
                Page::Containers => {
                    containers::show(ui, stage, &mut self.samples);
                    self.overlays.buttons(ui, stage);
                }
                Page::Plan => self.plan.show(ui, stage, lengths),
                Page::Throttle => self.throttle.show(ui, stage),
                Page::Safety => self.safety.show(ui, stage),
                Page::ControlPanel => control_panel::show(ui, stage),
                Page::Tokens => tokens::show(ui, stage),
            },
        );
        if let Some(page) = chosen.and_then(|index| Page::ALL.get(index)) {
            self.page = *page;
        }
    }
}

/// The fields for the theme and the scale.
fn look_fields(ui: &mut Ui, stage: Stage<'_>, view: &GalleryView<'_>) -> GalleryAnswer {
    let hint = stage.text(MessageId::new("gallery-hint"));
    let label = stage.text(MessageId::new("settings-theme"));
    let system = stage.text(MessageId::new("gallery-system-theme"));
    let field = DropDown::new("theme", &label, view.themes.names)
        .hint(&hint)
        .no_choice(&system);
    let theme = field.show(ui, stage.kit, view.themes.selected.unwrap_or(usize::MAX));
    let label = stage.text(MessageId::new("settings-scale"));
    let field = DropDown::new("scale", &label, view.scales.names);
    let scale = field.show(ui, stage.kit, view.scales.selected.unwrap_or(usize::MAX));
    let theme = theme.map(GalleryAnswer::Theme);
    theme
        .or_else(|| scale.map(GalleryAnswer::Scale))
        .unwrap_or(GalleryAnswer::Open)
}

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What stands over the window for a while.

use eframe::egui::Ui;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::ContextMenu;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::MenuOutcome;
use spwk_ui_kit::api::MenuPlace;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::Toast;
use spwk_ui_kit::api::ToastState;

use crate::containers;
use crate::stage::Stage;

/// The example that is open.
#[derive(Debug, Default)]
pub(crate) enum Overlays {
    #[default]
    None,
    Dialog(DialogKind),
    Toast(Toast),
    Menu(MenuPlace),
}

impl Overlays {
    /// Adds the buttons that open the examples.
    pub(crate) fn buttons(&mut self, ui: &mut Ui, stage: Stage<'_>) {
        stage.section(ui, MessageId::new("gallery-overlays"), |ui| {
            let examples = [
                (
                    MessageId::new("gallery-open-dialog"),
                    Some(DialogKind::Input),
                ),
                (
                    MessageId::new("gallery-open-confirmation"),
                    Some(DialogKind::Confirmation),
                ),
                (MessageId::new("gallery-open-toast"), None),
            ];
            stage.cells(ui, &examples, |ui, (label, example)| {
                let button = Button::new("open", &stage.text(label)).show(ui, stage.kit);
                if button.clicked() {
                    *self = match example {
                        Some(kind) => Self::Dialog(kind),
                        None => Self::Toast(Toast::new(
                            stage.text(MessageId::new("gallery-toast")).into_owned(),
                        )),
                    };
                }
            });
            let label = stage.text(MessageId::new("gallery-context-menu"));
            let button = Button::new("menu", &label).show(ui, stage.kit);
            if let Some(place) = MenuPlace::asked(ui, &button, Some(button.rect)) {
                *self = Self::Menu(place);
            }
            let hint = stage.text(MessageId::new("gallery-context-menu-hint"));
            let hint = Paragraph::new("menu-hint", &hint).kind(ParagraphKind::Hint);
            hint.show(ui, stage.kit);
        });
    }

    /// Shows the open example.
    pub(crate) fn show(&mut self, ui: &Ui, stage: Stage<'_>) {
        let close = stage.text(MessageId::new("dialog-close"));
        let is_open = match *self {
            Self::None => false,
            Self::Menu(place) => {
                let menu = containers::menu(stage);
                let explain = stage.text(MessageId::new("menu-explain"));
                let dismiss = stage.text(MessageId::new("menu-dismiss-explanation"));
                ContextMenu::new(place, &menu, &explain, &dismiss).show(ui) == MenuOutcome::Open
            }
            Self::Dialog(kind) => dialog(ui, stage, kind),
            Self::Toast(ref mut toast) => toast.show(ui, stage.kit, &close) == ToastState::Shown,
        };
        if !is_open {
            *self = Self::None;
        }
    }
}

/// Shows a dialog with every kind of button; returns whether it stays open.
fn dialog(ui: &Ui, stage: Stage<'_>, kind: DialogKind) -> bool {
    let text = |id| stage.text(id);
    let title = text(MessageId::new("gallery-dialog"));
    let description = text(MessageId::new("gallery-dialog-text"));
    let cancel = text(MessageId::new("dialog-close"));
    let default = text(MessageId::new("gallery-dialog-default"));
    let standard = text(MessageId::new("gallery-dialog-standard"));
    let destructive = text(MessageId::new("gallery-dialog-destructive"));
    let mut dialog = Dialog::new("gallery-example", &title, &cancel)
        .kind(kind)
        .description(&description)
        .action(ActionKind::Standard, &standard, ())
        .action(ActionKind::Destructive, &destructive, ());
    if kind != DialogKind::Confirmation {
        dialog = dialog.action(ActionKind::Default, &default, ());
    }
    dialog.show(ui, stage.kit, |_| {}) == DialogOutcome::Open
}

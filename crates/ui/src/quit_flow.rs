// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Quitting while the layout may run, which stops it first (ADR-0011 rule 11, design system 16 §8).

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_emergency_stop::api::StopInput;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogKind;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::is_action_activated;

use crate::project_flow::Closing;
use crate::project_flow::ProjectFlow;
use crate::safety::Safety;
use crate::safety::SafetyView;
use crate::safety::StopNeed;

/// The key of the question whether the layout may be stopped.
const QUESTION: &str = "quit-stops-layout";
/// The number of its only action.
const STOP: usize = 0;

/// How far quitting has come.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum QuitFlow {
    #[default]
    Idle,
    /// Asks whether the layout may be stopped.
    Asking,
    /// The user has just agreed, and the layout is stopped; the question closes in this frame.
    Agreed,
    /// The layout is stopped or stands, and the Project is put away.
    Settling,
    /// Waits until every command station has confirmed the stop or counts as lost.
    Stopping,
    /// The window may close.
    Leaving,
}

/// Whether the user still wants to quit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum QuitChoice {
    Unchanged,
    /// The user goes on with the program.
    Stay,
}

impl QuitFlow {
    /// Whether the window waits for the user or for the stop.
    pub(crate) const fn is_modal(self) -> bool {
        !matches!(self, Self::Idle | Self::Leaving)
    }

    /// Stops the layout as soon as the user agrees to it.
    ///
    /// Call it before anything of the frame is drawn, which the stop must not wait for.
    pub(crate) fn hear(&mut self, context: &Context, safety: &Safety) {
        if *self == Self::Asking && is_action_activated(context, QUESTION, STOP) {
            safety.trigger(StopInput::Quit);
            *self = Self::Agreed;
        }
    }

    /// Keeps the window open while closing it would leave a layout running or lose something.
    ///
    /// The layout comes first: neither a file that hangs nor a question about the Project holds the
    /// stop up.
    pub(crate) fn guard(
        &mut self,
        context: &Context,
        project: &mut ProjectFlow,
        safety: &SafetyView,
    ) {
        let need = safety.need_before_quitting();
        let is_closing = context.input(|input| input.viewport().close_requested());
        if is_closing && *self != Self::Leaving {
            *self = if need == StopNeed::Trigger {
                Self::Asking
            } else {
                Self::Settling
            };
        }
        if *self == Self::Settling {
            *self = match project.prepare_to_close(context) {
                // The Project closes the window again once it is ready.
                Closing::Held => Self::Idle,
                Closing::Free => Self::Stopping,
            };
        }
        if *self == Self::Stopping {
            match need {
                StopNeed::Await => {}
                // The user has released the stop before it was in effect everywhere.
                StopNeed::Trigger => *self = Self::Asking,
                StopNeed::None => *self = Self::Leaving,
            }
            if *self == Self::Leaving && !is_closing {
                context.send_viewport_cmd(ViewportCommand::Close);
            }
        }
        if is_closing && *self != Self::Leaving {
            context.send_viewport_cmd(ViewportCommand::CancelClose);
            context.request_repaint();
        }
    }

    /// Shows the question while it is open.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        safety: &SafetyView,
    ) -> QuitChoice {
        let has_agreed = *self == Self::Agreed;
        if !has_agreed && *self != Self::Asking {
            return QuitChoice::Unchanged;
        }
        let title = translator.text(MessageId::new("quit-stops-title"));
        let description = translator.text(MessageId::new("quit-stops-layout"));
        let stop = translator.text(MessageId::new("quit-stop"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let outcome = Dialog::new(QUESTION, &title, &cancel)
            .kind(DialogKind::Confirmation)
            .description(&description)
            .action(ActionKind::Standard, &stop, ())
            .show(ui, kit, |_| ());
        match outcome {
            DialogOutcome::Open if !has_agreed => QuitChoice::Unchanged,
            DialogOutcome::Cancelled if !has_agreed => {
                *self = Self::Idle;
                QuitChoice::Stay
            }
            DialogOutcome::Open | DialogOutcome::Cancelled | DialogOutcome::Chosen(()) => {
                if !has_agreed {
                    safety.trigger(StopInput::Quit);
                }
                *self = Self::Settling;
                ui.request_repaint();
                QuitChoice::Unchanged
            }
        }
    }
}

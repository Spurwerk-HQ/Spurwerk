// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A window that fills a monitor of the user's choice (R-UI-30, ADR-0040 rule 4).

use std::mem;

use eframe::egui::Context;
use eframe::egui::Ui;
use eframe::egui::ViewportCommand;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;

use crate::docking::monitor::ChosenMonitor;
use crate::docking::monitor::Monitor;
use crate::docking::monitor_dialog::MonitorDialog;

/// Whether a window fills a monitor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScreenState {
    Normal,
    Full,
}

impl ScreenState {
    /// The state of the window that `context` draws.
    pub(crate) fn of(context: &Context) -> Self {
        match context.input(|input| input.viewport().fullscreen) {
            Some(true) => Self::Full,
            Some(false) | None => Self::Normal,
        }
    }

    /// The label of the command that changes the state.
    pub(crate) fn command_label(self, translator: &Translator) -> String {
        let state = match self {
            Self::Normal => "normal",
            Self::Full => "full",
        };
        let state = Arguments::new().text("state", state);
        translator.text_with(MessageId::new("command-full-screen"), &state)
    }
}

/// What the user did, which the window repeats after a restart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ScreenChange {
    Entered(ChosenMonitor),
    Left,
}

impl ScreenChange {
    /// The monitor that the window fills from now on.
    pub(crate) const fn monitor(self) -> Option<ChosenMonitor> {
        match self {
            Self::Entered(monitor) => Some(monitor),
            Self::Left => None,
        }
    }
}

/// How far the window has come on its way to a monitor.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Progress {
    /// The window has just opened and goes back to its monitor.
    Returning(ChosenMonitor),
    Normal,
    /// The window was told to fill a monitor.
    Entering,
    Full,
}

/// Brings a window into full screen and out of it.
#[derive(Clone, Debug)]
pub(crate) struct FullScreen {
    progress: Progress,
    dialog: Option<MonitorDialog>,
}

impl FullScreen {
    /// Starts a window that filled `chosen` when it was last open.
    pub(crate) fn new(chosen: Option<ChosenMonitor>) -> Self {
        Self {
            progress: chosen.map_or(Progress::Normal, Progress::Returning),
            dialog: None,
        }
    }

    pub(crate) const fn has_dialog(&self) -> bool {
        self.dialog.is_some()
    }

    /// Leaves full screen, or fills the only monitor of `monitors`, or asks for one of them.
    pub(crate) fn toggle(
        &mut self,
        context: &Context,
        monitors: &[Monitor],
    ) -> Option<ScreenChange> {
        context.request_repaint();
        if ScreenState::of(context) == ScreenState::Full {
            context.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            return None;
        }
        match monitors {
            // The desktop fills the monitor that shows the window, whichever that is.
            [] => context.send_viewport_cmd(ViewportCommand::Fullscreen(true)),
            [monitor] => return Some(self.enter(context, ChosenMonitor::new(0, monitor))),
            _ => self.dialog = Some(MonitorDialog::new(monitors, context)),
        }
        None
    }

    fn enter(&mut self, context: &Context, chosen: ChosenMonitor) -> ScreenChange {
        self.progress = Progress::Entering;
        context.send_viewport_cmd(ViewportCommand::SetMonitor(chosen.index.into()));
        context.request_repaint();
        ScreenChange::Entered(chosen)
    }

    /// Follows the window of `ui` and shows its dialog over it.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        monitors: &dyn Fn() -> Vec<Monitor>,
    ) -> Option<ScreenChange> {
        let followed = self.follow(ui, monitors);
        let Some(mut dialog) = self.dialog.take() else {
            return followed;
        };
        match dialog.show(ui, kit, translator) {
            DialogOutcome::Open => self.dialog = Some(dialog),
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(chosen) => return Some(self.enter(ui, chosen)),
        }
        followed
    }

    /// Goes back to the monitor of the last time and tells when full screen ends.
    fn follow(
        &mut self,
        context: &Context,
        monitors: &dyn Fn() -> Vec<Monitor>,
    ) -> Option<ScreenChange> {
        let state = ScreenState::of(context);
        let next = match (self.progress, state) {
            (Progress::Returning(chosen), _) if chosen.is_in(&monitors()) => {
                self.enter(context, chosen);
                return None;
            }
            (Progress::Entering | Progress::Full, ScreenState::Full) => Progress::Full,
            (Progress::Entering, ScreenState::Normal) => Progress::Entering,
            (Progress::Returning(_) | Progress::Normal, _)
            | (Progress::Full, ScreenState::Normal) => Progress::Normal,
        };
        let before = mem::replace(&mut self.progress, next);
        (before == Progress::Full && next == Progress::Normal).then_some(ScreenChange::Left)
    }
}

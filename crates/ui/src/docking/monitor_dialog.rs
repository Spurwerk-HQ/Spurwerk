// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog in which the user chooses the monitor that a window fills (design system 12 §1).

use eframe::egui::Context;
use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

use crate::docking::monitor::ChosenMonitor;
use crate::docking::monitor::Monitor;

/// Asks which monitor a window fills.
#[derive(Clone, Debug)]
pub(crate) struct MonitorDialog {
    /// The monitors from left to right and from top to bottom, with their places in the list of
    /// the platform.
    monitors: Vec<(u16, Monitor)>,
    /// The monitor that shows the window, by its place in `monitors`.
    here: Option<usize>,
    selected: usize,
}

impl MonitorDialog {
    /// Asks for one of `monitors`, starting with the one that shows the window of `context`.
    pub(crate) fn new(monitors: &[Monitor], context: &Context) -> Self {
        let mut monitors: Vec<_> = (0..).zip(monitors.iter().copied()).collect();
        monitors.sort_by(|(_, one), (_, other)| {
            let [left, top] = one.position;
            let [other_left, other_top] = other.position;
            left.total_cmp(&other_left).then(top.total_cmp(&other_top))
        });
        let centre = context.input(|input| {
            let outer = input.viewport().outer_rect?;
            Some(outer.center() * input.pixels_per_point)
        });
        let here = centre.and_then(|centre| {
            let mut present = monitors.iter();
            present.position(|(_, monitor)| monitor.contains(centre.into()))
        });
        Self {
            monitors,
            here,
            selected: here.unwrap_or_default(),
        }
    }

    /// Shows the dialog over the window of `ui`.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
    ) -> DialogOutcome<ChosenMonitor> {
        let title = translator.text(MessageId::new("full-screen-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let mut dialog = Dialog::new("full-screen", &title, &cancel);
        if let Some((index, monitor)) = self.monitors.get(self.selected) {
            let chosen = ChosenMonitor::new(*index, monitor);
            dialog = dialog.action(ActionKind::Default, &title, chosen);
        }
        let names: Vec<_> = (0..self.monitors.len())
            .map(|place| self.name(translator, place))
            .collect();
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        dialog.show(ui, kit, |ui| {
            let label = translator.text(MessageId::new("full-screen-monitor"));
            let list = DropDown::new("monitor", &label, &names);
            if let Some(selected) = list.show(ui, kit, self.selected) {
                self.selected = selected;
            }
            let order = translator.text(MessageId::new("full-screen-order"));
            Paragraph::new("order", &order).show(ui, kit);
        })
    }

    /// What the list calls the monitor at `place`.
    fn name(&self, translator: &Translator, place: usize) -> String {
        let size = self.monitors.get(place).map(|(_, monitor)| monitor.size);
        let [width, height] = size.unwrap_or_default().map(|length| length.to_string());
        let number = (place + 1).to_string();
        let arguments = Arguments::new()
            .text("number", &number)
            .text("width", &width)
            .text("height", &height);
        let id = if self.here == Some(place) {
            MessageId::new("monitor-name-here")
        } else {
            MessageId::new("monitor-name")
        };
        translator.text_with(id, &arguments)
    }
}

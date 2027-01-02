// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog in which the user says where a panel goes (design system 12 §1).

use std::borrow::Cow;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::DropDown;
use spwk_ui_kit::api::Kit;

use crate::docking::area::Area;
use crate::docking::area::Side;
use crate::docking::arrangement::Arrangement;
use crate::docking::arrangement::Destination;
use crate::docking::arrangement::DockWindow;
use crate::docking::panel::Panel;

/// Asks where a panel goes.
#[derive(Clone, Copy, Debug)]
pub(crate) struct MoveDialog {
    panel: Panel,
    /// The window that shows the dialog.
    host: DockWindow,
    /// The window that the panel goes to.
    window: DockWindow,
    /// The panel in that window that it goes beside.
    beside: Option<Panel>,
    side: Side,
}

impl MoveDialog {
    /// Asks in the window `host` where `panel` goes.
    pub(crate) const fn new(panel: Panel, host: DockWindow) -> Self {
        Self {
            panel,
            host,
            window: host,
            beside: None,
            side: Side::Same,
        }
    }

    pub(crate) const fn panel(&self) -> Panel {
        self.panel
    }

    pub(crate) const fn host(&self) -> DockWindow {
        self.host
    }

    /// Shows the dialog over the window of `ui`.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        kit: &Kit,
        translator: &Translator,
        arrangement: &Arrangement,
    ) -> DialogOutcome<Destination> {
        let others = |window| other_panels(arrangement, window, self.panel);
        let windows = arrangement.windows();
        let windows: Vec<_> = windows
            .filter(|window| *window == DockWindow::Main || !others(*window).is_empty())
            .collect();
        if !windows.contains(&self.window) {
            self.window = DockWindow::Main;
        }
        let panels = others(self.window);
        if !self.beside.is_some_and(|panel| panels.contains(&panel)) {
            self.beside = panels.first().copied();
        }
        let destination = match self.beside {
            Some(panel) => Destination::Beside(panel, self.side),
            None => Destination::Window(self.window),
        };

        let title = translator.text(self.panel.title());
        let title = Arguments::new().text("panel", &title);
        let title = translator.text_with(MessageId::new("panel-move-title"), &title);
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let confirm = translator.text(MessageId::new("panel-move-confirm"));
        let dialog = Dialog::new("move-panel", &title, &cancel);
        let dialog = dialog.action(ActionKind::Default, &confirm, destination);
        dialog.show(ui, kit, |ui| {
            let names: Vec<_> = windows
                .iter()
                .map(|window| window_name(translator, arrangement, *window))
                .collect();
            let label = translator.text(MessageId::new("panel-move-window"));
            let field = ("window", label.as_ref());
            if let Some(window) = choose(ui, kit, field, &windows, &names, self.window) {
                self.window = window;
            }

            let Some(beside) = self.beside else {
                return;
            };
            let names: Vec<_> = panels
                .iter()
                .map(|panel| translator.text(panel.title()))
                .collect();
            let label = translator.text(MessageId::new("panel-move-beside"));
            let field = ("beside", label.as_ref());
            if let Some(panel) = choose(ui, kit, field, &panels, &names, beside) {
                self.beside = Some(panel);
            }

            let names = Side::ALL.map(|side| translator.text(side_name(side)));
            let label = translator.text(MessageId::new("panel-move-side"));
            let field = ("side", label.as_ref());
            if let Some(side) = choose(ui, kit, field, &Side::ALL, &names, self.side) {
                self.side = side;
            }
        })
    }
}

/// The panels of `window` without `panel`.
fn other_panels(arrangement: &Arrangement, window: DockWindow, panel: Panel) -> Vec<Panel> {
    let mut panels = arrangement.area(window).map_or_else(Vec::new, Area::panels);
    panels.retain(|other| *other != panel);
    panels
}

/// Shows a drop-down list with a key and a label; returns another value once the user chooses it.
fn choose<T: Copy + PartialEq>(
    ui: &mut Ui,
    kit: &Kit,
    (key, label): (&str, &str),
    values: &[T],
    names: &[Cow<'_, str>],
    current: T,
) -> Option<T> {
    let names: Vec<_> = names.iter().map(AsRef::as_ref).collect();
    let selected = values.iter().position(|value| *value == current);
    let list = DropDown::new(key, label, &names);
    let chosen = list.show(ui, kit, selected.unwrap_or_default())?;
    values.get(chosen).copied()
}

const fn side_name(side: Side) -> MessageId {
    match side {
        Side::Same => MessageId::new("panel-side-same"),
        Side::Left => MessageId::new("panel-side-left"),
        Side::Right => MessageId::new("panel-side-right"),
        Side::Above => MessageId::new("panel-side-above"),
        Side::Below => MessageId::new("panel-side-below"),
    }
}

/// What the user calls `window`: a floating one goes by the names of its panels.
pub(crate) fn window_name<'a>(
    translator: &'a Translator,
    arrangement: &Arrangement,
    window: DockWindow,
) -> Cow<'a, str> {
    let floating = match window {
        DockWindow::Main => None,
        DockWindow::Floating(_) => arrangement.area(window),
    };
    let Some(area) = floating else {
        return translator.text(MessageId::new("main-window"));
    };
    let titles = area.panels().into_iter();
    let titles = titles.map(|panel| translator.text(panel.title()));
    let names = titles.reduce(|names, title| {
        let both = Arguments::new()
            .text("panels", &names)
            .text("panel", &title);
        translator
            .text_with(MessageId::new("panel-list"), &both)
            .into()
    });
    names.unwrap_or_default()
}

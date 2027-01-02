// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panels of the workspace that is shown, in the main window and in floating ones (ADR-0033).

use std::collections::BTreeMap;

use eframe::egui::CentralPanel;
use eframe::egui::Context;
use eframe::egui::Id;
use eframe::egui::Pos2;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::ViewportCommand;
use eframe::egui::ViewportId;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Availability;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::Dip;
use spwk_theme::api::LengthToken;
use spwk_theme::api::NEW_PANEL_WINDOW;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::Paragraph;

use crate::command::Command;
use crate::docking::arrangement::Arrangement;
use crate::docking::arrangement::Destination;
use crate::docking::arrangement::DockWindow;
use crate::docking::arrangement::WindowKey;
use crate::docking::arrangement::WindowPlace;
use crate::docking::dock_view::DockInput;
use crate::docking::dock_view::DockView;
use crate::docking::dock_view::PanelContent;
use crate::docking::focus_cycle::Cycle;
use crate::docking::focus_cycle::Stop;
use crate::docking::full_screen::ScreenChange;
use crate::docking::full_screen::ScreenState;
use crate::docking::monitor::Monitor;
use crate::docking::move_dialog;
use crate::docking::move_dialog::MoveDialog;
use crate::docking::open_window::OpenWindow;
use crate::docking::panel::Panel;
use crate::docking::panel_menu::PanelCommand;
use crate::docking::released_panel::ReleasedPanel;
use crate::docking::window_frames::WindowFrames;
use crate::key_map::KeyMap;
use crate::look::TouchStart;
use crate::workspace::Workspace;

/// What the panels are shown with.
#[derive(Clone, Copy)]
pub(crate) struct DockContext<'a> {
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) keys: DockKeys<'a>,
    /// The parts of the main window beside its panels that F6 goes to, in its order.
    pub(crate) stops: &'a [Stop],
    /// Lists the monitors of the desktop, as far as it tells them.
    pub(crate) monitors: &'a dyn Fn() -> Vec<Monitor>,
}

/// Whether keys start commands.
#[derive(Clone, Copy)]
pub(crate) enum DockKeys<'a> {
    /// They start the commands of this map.
    Commands(&'a KeyMap),
    /// The menu bar of the platform starts the commands by its shortcuts.
    Platform,
    /// A dialog over the main window keeps them.
    Held,
}

/// What came of the panels in this frame, beyond the panels themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct DockEvents {
    /// First contact in any floating window.
    pub(crate) touch: Option<TouchStart>,
    /// A command that the user started in a floating window.
    pub(crate) command: Option<Command>,
    /// Whether the arrangement differs from the one before.
    pub(crate) is_changed: bool,
    /// Whether a panel began to float.
    pub(crate) has_floated: bool,
    /// The part beside the panels that is to take the focus.
    pub(crate) entered: Option<Stop>,
    /// Whether the user types text in a floating window.
    pub(crate) is_typing: bool,
}

/// The panels of one workspace and the windows they are in.
#[derive(Debug)]
pub(crate) struct Docks {
    workspace: Workspace,
    arrangement: Arrangement,
    windows: BTreeMap<WindowKey, OpenWindow>,
    frames: WindowFrames,
    /// A panel that was released outside its window at a place that is not known yet.
    released: Option<ReleasedPanel>,
    /// Where the user last worked.
    current: Option<Stop>,
    /// The panel in which the user worked last, once they went into one.
    entered: Option<Panel>,
    /// The panel that gets the focus when its window is drawn next.
    awaited: Option<Panel>,
    dialog: Option<MoveDialog>,
    events: DockEvents,
}

impl Docks {
    /// Shows `workspace` as the user arranged it, or in its first arrangement.
    pub(crate) fn new(workspace: Workspace, arranged: Option<&Arrangement>) -> Self {
        let panels = Panel::of(workspace);
        let arrangement = arranged.map_or_else(
            || Arrangement::initial(workspace),
            |arranged| arranged.clone().complete(panels),
        );
        Self {
            workspace,
            arrangement,
            windows: BTreeMap::new(),
            frames: WindowFrames::default(),
            released: None,
            current: panels.first().copied().map(Stop::Panel),
            entered: None,
            awaited: None,
            dialog: None,
            events: DockEvents::default(),
        }
    }

    pub(crate) const fn workspace(&self) -> Workspace {
        self.workspace
    }

    pub(crate) const fn arrangement(&self) -> &Arrangement {
        &self.arrangement
    }

    /// Whether a dialog about a panel is open over the main window.
    pub(crate) fn has_dialog(&self) -> bool {
        let dialog = self.dialog.as_ref();
        dialog.is_some_and(|dialog| dialog.host() == DockWindow::Main)
    }

    /// The panel in which the user worked last, or `None` before they went into one.
    pub(crate) const fn entered_panel(&self) -> Option<Panel> {
        self.entered
    }

    /// Shows `panel` in its window and gives it the focus.
    pub(crate) fn enter(&mut self, context: &Context, panel: Panel) {
        let Some(window) = self.arrangement.window_of(panel) else {
            return;
        };
        if let Some(mut area) = self.arrangement.area(window).cloned() {
            area.activate(panel);
            self.arrangement.set_area(window, area);
        }
        self.moved(context, panel);
    }

    /// Fills `ui` with the panels of the main window and shows every floating window.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        context: DockContext<'_>,
        fill: &mut PanelContent<'_>,
    ) -> DockEvents {
        self.events = DockEvents::default();
        self.show_window(ui, context, DockWindow::Main, fill);

        let keys: Vec<_> = self
            .arrangement
            .floating
            .iter()
            .map(|one| one.key)
            .collect();
        self.windows.retain(|key, _| keys.contains(key));
        for key in keys {
            self.show_floating(ui, context, key, fill);
        }
        if let Some(lost) = self.released.take_if(|released| released.is_lost(ui)) {
            self.float(ui, lost.panel(), None);
        }
        self.events
    }

    fn show_floating(
        &mut self,
        ui: &Ui,
        context: DockContext<'_>,
        key: WindowKey,
        fill: &mut PanelContent<'_>,
    ) {
        let window = DockWindow::Floating(key);
        let Some(floating) = self.arrangement.floating_mut(key) else {
            return;
        };
        let open = self.windows.entry(key);
        let open = open.or_insert_with(|| OpenWindow::new(floating, &(context.monitors)(), ui));
        let has_dialog = self.dialog.is_some() || open.screen().has_dialog();
        let context = DockContext {
            keys: if has_dialog {
                DockKeys::Held
            } else {
                context.keys
            },
            ..context
        };
        let names = move_dialog::window_name(context.translator, &self.arrangement, window);
        let names = Arguments::new().text("panels", &names);
        let title = MessageId::new("panel-window-title");
        let title = context.translator.text_with(title, &names);
        let builder = open.builder(ui, &title);
        let id = ViewportId::from_hash_of(("panel-window", self.workspace, key));
        ui.show_viewport_immediate(id, builder, |ui, _class| {
            spwk_ui_kit::api::name_window(ui, &title);
            CentralPanel::default().show(ui, |ui| {
                if let DockKeys::Commands(key_map) = context.keys {
                    let command = key_map.take_command(ui, context.kit);

                    if command == Some(Command::FullScreen) {
                        self.toggle_full_screen(ui, context, key);
                    } else {
                        self.events.command = self.events.command.or(command);
                    }
                }
                self.show_window(ui, context, window, fill);
                self.events.is_typing |= ui.text_edit_focused();
                self.show_full_screen(ui, context, key);
            });
            self.follow_floating(ui, key);
            self.events.touch = self.events.touch.or_else(|| TouchStart::in_viewport(ui));
        });
    }

    fn toggle_full_screen(&mut self, ui: &Ui, context: DockContext<'_>, key: WindowKey) {
        if let Some(open) = self.windows.get_mut(&key) {
            let change = open.screen().toggle(ui, &(context.monitors)());
            self.note_screen(key, change);
        }
    }

    /// Shows the dialog about the monitor and follows whether the window fills one.
    fn show_full_screen(&mut self, ui: &Ui, context: DockContext<'_>, key: WindowKey) {
        if let Some(open) = self.windows.get_mut(&key) {
            let screen = open.screen();
            let change = screen.show(ui, context.kit, context.translator, context.monitors);
            self.note_screen(key, change);
        }
    }

    fn note_screen(&mut self, key: WindowKey, change: Option<ScreenChange>) {
        if let Some((change, window)) = change.zip(self.arrangement.floating_mut(key)) {
            window.full_screen = change.monitor();
            self.events.is_changed = true;
        }
    }

    /// Notes where the user put a floating window, and docks its panels when the user closed it.
    fn follow_floating(&mut self, context: &Context, key: WindowKey) {
        let open = self.windows.get_mut(&key);
        let place = open.and_then(|open| open.follow(context));
        if let Some((place, window)) = place.zip(self.arrangement.floating_mut(key)) {
            window.place = place;
            self.events.is_changed = true;
        }
        if context.input(|input| input.viewport().close_requested()) {
            self.arrangement.dock_back(key);
            self.frames.forget(DockWindow::Floating(key));
            self.events.is_changed = true;
        }
    }

    /// Fills `ui` with the panels of `window` and does what the user asks of them.
    fn show_window(
        &mut self,
        ui: &mut Ui,
        context: DockContext<'_>,
        window: DockWindow,
        fill: &mut PanelContent<'_>,
    ) {
        self.frames.follow(ui, window);
        if self.dialog.is_none()
            && !matches!(context.keys, DockKeys::Held)
            && let Some(cycle) = Cycle::take(ui, context.kit)
            && let Some(next) = cycle.next(&self.stops(window, context.stops), self.current)
        {
            self.current = Some(next);
            self.entered = next.panel();
            self.awaited = next.panel();
            self.events.entered = next.panel().is_none().then_some(next);
        }
        self.give_focus(ui, window);

        let Some(area) = self.arrangement.area(window) else {
            let text = context.translator.text(MessageId::new("panels-all-float"));
            Paragraph::new("all-float", &text).show(ui, context.kit);
            return;
        };
        let is_alone = window != DockWindow::Main && area.panels().len() == 1;
        let view = DockView {
            id: Id::unique(("dock", self.workspace, window)),
            kit: context.kit,
            translator: context.translator,
            area,
            current: self.current.and_then(Stop::panel),
            float: if is_alone {
                Availability::Unavailable
            } else {
                Availability::Available
            },
            screen: match window {
                DockWindow::Main => None,
                DockWindow::Floating(_) => Some(ScreenState::of(ui)),
            },
        };
        let input = view.show(ui, fill);
        if let (Some((_, PanelCommand::FullScreen)), DockWindow::Floating(key)) =
            (input.command, window)
        {
            self.toggle_full_screen(ui, context, key);
        }
        self.follow_input(ui, context.kit, window, input);
        if let Some(released) = self.released.filter(|one| one.is_over(ui, window)) {
            self.move_to(ui, released.panel(), Destination::Window(window));
        }
        self.show_dialog(ui, context, window);
    }

    fn follow_input(&mut self, ui: &Ui, kit: &Kit, window: DockWindow, input: DockInput) {
        if self.arrangement.area(window) != Some(&input.area) {
            self.arrangement.set_area(window, input.area);
            self.events.is_changed = true;
        }
        self.current = input.entered.map(Stop::Panel).or(self.current);
        self.entered = input.entered.or(self.entered);
        if let Some((panel, position)) = input.dropped {
            self.drop_outside(ui, window, panel, position);
        }
        match input.command {
            Some((panel, PanelCommand::Move)) => {
                self.dialog = Some(MoveDialog::new(panel, window));
                ui.request_repaint();
            }
            Some((panel, PanelCommand::Float)) => {
                let offset = Vec2::splat(kit.length(LengthToken::Space8));
                let corner = self.frames.corner(window);
                let corner = corner.map(|corner| corner + offset * ui.pixels_per_point());
                self.float(ui, panel, corner);
            }
            Some((_, PanelCommand::FullScreen)) | None => {}
        }
    }

    /// Shows the dialog about a panel when it belongs to `window`.
    fn show_dialog(&mut self, ui: &Ui, context: DockContext<'_>, window: DockWindow) {
        let Some(mut dialog) = self.dialog.take_if(|dialog| dialog.host() == window) else {
            return;
        };
        let outcome = dialog.show(ui, context.kit, context.translator, &self.arrangement);
        match outcome {
            DialogOutcome::Open => self.dialog = Some(dialog),
            DialogOutcome::Cancelled => {}
            DialogOutcome::Chosen(destination) => self.move_to(ui, dialog.panel(), destination),
        }
    }

    /// Docks a panel that was released outside `host` into the window at that place, or gives it
    /// a window there. Without a known place, the window that reports the pointer next gets it.
    fn drop_outside(&mut self, ui: &Ui, host: DockWindow, panel: Panel, position: Pos2) {
        let inner = ui.input(|input| input.viewport().inner_rect);
        let place = inner.map(|inner| inner.min + position.to_vec2());
        let Some(place) = place.map(|place| place * ui.pixels_per_point()) else {
            self.released = Some(ReleasedPanel::new(ui, panel, host));
            return;
        };
        match self.frames.window_at(place, host) {
            Some(window) => self.move_to(ui, panel, Destination::Window(window)),
            None => self.float(ui, panel, Some(place)),
        }
    }

    fn move_to(&mut self, context: &Context, panel: Panel, destination: Destination) {
        self.arrangement.move_to(panel, destination);
        self.moved(context, panel);
    }

    /// Gives `panel` a window with its corner at `corner`, in pixels of the desktop.
    fn float(&mut self, context: &Context, panel: Panel, corner: Option<Pos2>) {
        let scale = context.pixels_per_point();
        let place = WindowPlace {
            position: corner.map(|corner| (corner / scale).into()),
            size: NEW_PANEL_WINDOW.map(Dip::get),
            scale,
        };
        self.arrangement.float(panel, place);
        self.moved(context, panel);
        self.events.has_floated = true;
    }

    fn moved(&mut self, context: &Context, panel: Panel) {
        self.released = None;
        self.current = Some(Stop::Panel(panel));
        self.entered = Some(panel);
        self.awaited = Some(panel);
        self.events.is_changed = true;
        context.request_repaint_of(ViewportId::ROOT);
    }

    /// Moves the focus to the awaited panel once it is in `window`.
    fn give_focus(&mut self, context: &Context, window: DockWindow) {
        let is_here = |panel: &mut Panel| self.arrangement.window_of(*panel) == Some(window);
        let Some(panel) = self.awaited.take_if(is_here) else {
            return;
        };
        spwk_ui_kit::api::focus_panel(context, panel.id());
        if context.input(|input| input.viewport().focused) == Some(false) {
            context.send_viewport_cmd(ViewportCommand::Focus);
        }
    }

    /// The parts of `window` that F6 goes through: the active panel of each group and, in
    /// the main window, `others`.
    fn stops(&self, window: DockWindow, others: &[Stop]) -> Vec<Stop> {
        let area = self.arrangement.area(window);
        let groups = area.map_or_else(Vec::new, |area| area.groups());
        let panels = groups.iter().filter_map(|group| group.active());
        let others = others.iter().filter(|_| window == DockWindow::Main);
        panels.map(Stop::Panel).chain(others.copied()).collect()
    }
}

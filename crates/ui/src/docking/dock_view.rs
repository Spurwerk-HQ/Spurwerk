// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The panels of one window as the user sees and arranges them (design system 12 §1).

use std::borrow::Cow;

use eframe::egui::Color32;
use eframe::egui::Context;
use eframe::egui::HighlightState;
use eframe::egui::Id;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Stroke;
use eframe::egui::Style;
use eframe::egui::Ui;
use eframe::egui::Visuals;
use eframe::egui::WidgetText;
use egui_tiles::Behavior;
use egui_tiles::SimplificationOptions;
use egui_tiles::Tabs;
use egui_tiles::TileId;
use egui_tiles::Tiles;
use egui_tiles::UiResponse;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Availability;
use spwk_shared_kernel::api::MessageId;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::MIN_PANEL_LENGTH;
use spwk_ui_kit::api::Kit;
use spwk_ui_kit::api::PanelGroup;
use spwk_ui_kit::api::PanelInput;
use spwk_ui_kit::api::PanelState;
use spwk_ui_kit::api::PanelTab;
use spwk_ui_kit::api::Separator;
use spwk_ui_kit::api::SeparatorLine;

use crate::docking::area::Area;
use crate::docking::area::Direction;
use crate::docking::area::Group;
use crate::docking::dock_tree::DockTree;
use crate::docking::dock_tree::Gap;
use crate::docking::full_screen::ScreenState;
use crate::docking::panel::Panel;
use crate::docking::panel_menu;
use crate::docking::panel_menu::PanelCommand;

/// Fills a panel with what it holds.
pub(crate) type PanelContent<'a> = dyn FnMut(&mut Ui, Panel) + 'a;

/// The panels of a window.
#[derive(Clone, Copy)]
pub(crate) struct DockView<'a> {
    /// Unique in the program and the same in every frame.
    pub(crate) id: Id,
    pub(crate) kit: &'a Kit,
    pub(crate) translator: &'a Translator,
    pub(crate) area: &'a Area,
    /// The panel that the user last worked in.
    pub(crate) current: Option<Panel>,
    /// Whether a panel can get a window of its own.
    pub(crate) float: Availability,
    /// Whether the floating window fills a monitor; `None` in the main window.
    pub(crate) screen: Option<ScreenState>,
}

/// What the user did with the panels of a window in this frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DockInput {
    /// How the panels share the window from now on.
    pub(crate) area: Area,
    /// The panel in which the user began to work.
    pub(crate) entered: Option<Panel>,
    pub(crate) command: Option<(Panel, PanelCommand)>,
    /// A panel that was released outside the window, at this point of it.
    pub(crate) dropped: Option<(Panel, Pos2)>,
}

/// Draws the groups in the tiles and gathers what the user does with them.
struct Panes<'a, 'c> {
    view: DockView<'a>,
    clip: Rect,
    content: &'a mut PanelContent<'c>,
    /// The ID that a drag of each panel has in egui.
    drag_ids: Vec<(Panel, Id)>,
    is_pointer_outside: bool,
    selected: Option<Panel>,
    entered: Option<Panel>,
    command: Option<(Panel, PanelCommand)>,
}

impl DockView<'_> {
    /// Fills the space of `ui` with the panels.
    pub(crate) fn show(self, ui: &mut Ui, content: &mut PanelContent<'_>) -> DockInput {
        let mut tree = DockTree::new(self.id, self.area);
        let dragged = tree.dragged(ui);
        let outside = pointer_outside(ui);
        let is_released = ui.input(|input| input.pointer.any_released());
        let dropped = dragged.zip(outside).filter(|_| is_released);

        let shown = self.area.panels().into_iter();
        let mut panes = Panes {
            view: self,
            clip: ui.clip_rect(),
            content,
            drag_ids: shown
                .filter_map(|panel| Some((panel, tree.drag_id(panel)?)))
                .collect(),
            is_pointer_outside: outside.is_some(),
            selected: None,
            entered: None,
            command: None,
        };
        tree.show(ui, &mut panes);

        // The tiles put a panel that was released outside back at the nearest place inside.
        let arranged = tree.area().filter(|_| dropped.is_none());
        let mut area = arranged.unwrap_or_else(|| self.area.clone());
        if let Some(panel) = panes.selected {
            area.activate(panel);
        }
        let line = self.moved_line(ui, &tree.gaps());
        if let Some((gap, distance)) = line.filter(|_| dragged.is_none()) {
            let limits = (distance, MIN_PANEL_LENGTH.get());
            area.move_line(&gap.path, gap.index, gap.lengths, limits);
        }
        DockInput {
            area,
            entered: panes.entered,
            command: panes.command,
            dropped,
        }
    }

    /// Draws the lines between the parts; returns the one that the user moved and how far.
    fn moved_line(&self, ui: &Ui, gaps: &[Gap]) -> Option<(Gap, f32)> {
        let mut moved = None;
        for gap in gaps {
            let line = match gap.direction {
                Direction::Row => SeparatorLine::Vertical,
                Direction::Column => SeparatorLine::Horizontal,
            };
            let [before, after] = gap.lengths;
            let share = before / (before + after);
            let name = self.line_name(gap);
            let separator = Separator::new((&gap.path, gap.index), &name, line, share);
            if let Some(distance) = separator.show(ui, self.kit, gap.rect) {
                moved = Some((gap.clone(), distance));
            }
        }
        moved
    }

    /// The name of a line, after the first panel that is seen in the part before it.
    fn line_name(&self, gap: &Gap) -> String {
        let part = self.area.at(&[gap.path.as_slice(), &[gap.index]].concat());
        let panel = part.and_then(|part| part.groups().first()?.active());
        let panel = panel.map(|panel| self.translator.text(panel.title()));
        let panel = Arguments::new().text("panel", panel.as_deref().unwrap_or_default());
        let name = MessageId::new("panel-separator");
        self.translator.text_with(name, &panel)
    }

    /// Fills `ui` with the header of `group` and its active panel.
    fn show_group(
        &self,
        ui: &mut Ui,
        group: &Group,
        active: Panel,
        content: &mut PanelContent<'_>,
    ) -> PanelInput {
        let translator = self.translator;
        let titles: Vec<Cow<'_, str>> = group
            .panels()
            .iter()
            .map(|panel| translator.text(panel.title()))
            .collect();
        let tabs: Vec<_> = group
            .panels()
            .iter()
            .zip(&titles)
            .map(|(panel, title)| PanelTab::new(panel.id(), title))
            .collect();
        let label = translator.text(MessageId::new("panel-titles"));
        let menu = panel_menu::describe(translator, active, self.float, self.screen);
        let state = if self.current == Some(active) {
            PanelState::Current
        } else {
            PanelState::Other
        };
        let group = PanelGroup::new(&label, &tabs, group.active_index(), &menu).state(state);
        group.show(ui, self.kit, |ui| content(ui, active))
    }
}

/// Where the pointer is, if that is outside the window.
fn pointer_outside(context: &Context) -> Option<Pos2> {
    let position = context.input(|input| input.pointer.interact_pos())?;
    (!context.content_rect().contains(position)).then_some(position)
}

impl Behavior<Panel> for Panes<'_, '_> {
    fn pane_ui(&mut self, ui: &mut Ui, _tile_id: TileId, pane: &mut Panel) -> UiResponse {
        ui.set_clip_rect(ui.clip_rect().intersect(self.clip));
        let active = *pane;
        let Some(group) = self.view.area.group_of(active) else {
            return UiResponse::None;
        };
        let input = self.view.show_group(ui, group, active, self.content);
        let panel_at = |index: usize| group.panels().get(index).copied();
        if input.entered {
            self.entered = Some(active);
        }
        if let Some(selected) = input.selected.and_then(panel_at) {
            self.selected = Some(selected);
            self.entered = Some(selected);
        }
        if let Some(dragged) = input.dragged.and_then(panel_at) {
            self.selected = Some(dragged);
            self.entered = Some(dragged);
            let mut ids = self.drag_ids.iter();
            if let Some((_, id)) = ids.find(|(panel, _)| *panel == dragged) {
                ui.set_dragged_id(*id);
            }
        }
        if let Some(command) = input.command.and_then(PanelCommand::from_id) {
            self.command = Some((active, command));
        }
        UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &Panel) -> WidgetText {
        self.view.translator.text(pane.title()).into_owned().into()
    }

    fn simplification_options(&self) -> SimplificationOptions {
        SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..SimplificationOptions::default()
        }
    }

    fn is_tab_bar_visible(&self, _tile_id: TileId, _tabs: &Tabs) -> bool {
        false
    }

    fn tab_bar_height(&self, _style: &Style) -> f32 {
        0.0
    }

    fn cycle_tabs_with_keyboard(&self) -> bool {
        false
    }

    fn is_container_resizable(&self, _tiles: &Tiles<Panel>, _tile_id: TileId) -> bool {
        false
    }

    fn resize_stroke(&self, _ui: &Ui, _line: Id, _state: HighlightState) -> Stroke {
        Stroke::NONE
    }

    fn gap_width(&self, _style: &Style) -> f32 {
        self.view.kit.length(LengthToken::StrokeHairline)
    }

    fn min_size(&self) -> f32 {
        MIN_PANEL_LENGTH.get()
    }

    fn drag_preview_stroke(&self, _visuals: &Visuals) -> Stroke {
        if self.is_pointer_outside {
            return Stroke::NONE;
        }
        let kit = self.view.kit;
        Stroke {
            width: kit.length(LengthToken::StrokeSelectionIndicator),
            color: kit.colour(ColourToken::SelectionIndicator),
        }
    }

    fn drag_preview_color(&self, _visuals: &Visuals) -> Color32 {
        Color32::TRANSPARENT
    }

    fn dragged_overlay_color(&self, _visuals: &Visuals) -> Color32 {
        Color32::TRANSPARENT
    }
}

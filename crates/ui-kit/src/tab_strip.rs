// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The row of tabs above the views it switches between (design system 12 §1 and §2).

use eframe::egui::EventFilter;
use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::state;
use crate::text;

/// Measures a title with the same density and weight as the tab that draws it.
pub(crate) fn label_width(ui: &Ui, kit: &Kit, style: TextToken, name: &str) -> f32 {
    let layout = ControlLayout::new(ui, ControlRole::TextSegment);
    let mut font = kit.font(style);
    font.size = layout.font.size;
    text::line(ui, name, font, f32::INFINITY).size().x
}

/// One tab with an id that is unique in the window.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tab<'a> {
    pub(crate) id: Id,
    pub(crate) name: &'a str,
}

/// A row of tabs, called `label` as a whole.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TabStrip<'a> {
    pub(crate) id: Id,
    pub(crate) label: &'a str,
    pub(crate) tabs: &'a [Tab<'a>],
    /// The text style of the selected tab.
    pub(crate) selected_style: TextToken,
    /// What the pointer does with a tab.
    pub(crate) pointer: TabPointer,
}

/// What the pointer does with a tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TabPointer {
    Click,
    ClickAndDrag,
}

/// What the user did with the tabs in this pass.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StripInput {
    /// The selected tab.
    pub(crate) current: usize,
    /// The tab that was clicked.
    pub(crate) clicked: Option<usize>,
    /// The tab that the pointer began to drag.
    pub(crate) dragged: Option<usize>,
}

impl TabStrip<'_> {
    /// Adds the row to `ui` with the tab at `selected` as the selected one.
    pub(crate) fn show(&self, ui: &mut Ui, kit: &Kit, selected: usize) -> StripInput {
        let current = self.follow_keys(ui, selected);
        let list = Container {
            id: self.id,
            role: Role::TabList,
            name: self.label,
        };
        list.show(ui, |ui| {
            ui.horizontal(|ui| self.row(ui, kit, current)).inner
        })
    }

    /// The tab that is selected after the keys pressed in this pass.
    fn follow_keys(&self, ui: &Ui, selected: usize) -> usize {
        let Some(tab) = self.tabs.get(selected) else {
            return selected;
        };
        if !ui.memory(|memory| memory.has_focus(tab.id)) {
            return selected;
        }

        focus::hold(
            ui,
            tab.id,
            EventFilter {
                horizontal_arrows: true,
                ..EventFilter::default()
            },
        );
        let count = self.tabs.len();
        let mut current = selected;
        if keys::take(ui, Key::ArrowRight) {
            current = (current + 1) % count;
        }
        if keys::take(ui, Key::ArrowLeft) {
            current = (current + count - 1) % count;
        }
        if keys::take(ui, Key::Home) {
            current = 0;
        }
        if keys::take(ui, Key::End) {
            current = count - 1;
        }
        if current != selected
            && let Some(tab) = self.tabs.get(current)
        {
            focus::move_to(ui, tab.id);
        }
        current
    }

    /// Draws the tabs and follows the pointer on them.
    fn row(&self, ui: &mut Ui, kit: &Kit, current: usize) -> StripInput {
        ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space2);
        let room = self.room(ui, kit, current);
        let mut input = StripInput {
            current,
            clicked: None,
            dragged: None,
        };
        let mut focused = None;
        let selection = self.id.with("scrolled-selection");
        let reveal = self.pointer == TabPointer::Click && kit.text_growth() > 1.0;
        let changed = reveal && state::look_up(ui, selection) != Some(current);
        if reveal {
            state::keep(ui, selection, current);
        }
        for (index, tab) in self.tabs.iter().enumerate() {
            let response = self.tab(ui, kit, *tab, room, index == current);
            if (changed && index == current) || (reveal && response.gained_focus()) {
                response.scroll_to_me(None);
            }
            if response.has_focus() {
                focused = Some(response.rect);
            }
            if response.drag_started() {
                input.dragged = Some(index);
            }
            if response.clicked() {
                keys::take_activation(ui);
                focus::move_to(ui, response.id);
                input.clicked = Some(index);
            }
        }
        if let Some(rect) = focused
            && focus::is_visible(ui)
        {
            focus::paint_ring(ui, kit, rect);
        }
        input
    }

    const fn style(&self, is_selected: bool) -> TextToken {
        if is_selected {
            self.selected_style
        } else {
            TextToken::Body
        }
    }

    /// The room of each tab, so that all of them fit.
    fn room(&self, ui: &Ui, kit: &Kit, current: usize) -> TabRoom {
        let gap = kit.length(LengthToken::Space2);
        let target = kit.length(LengthToken::SizeTargetMin);
        let available = self
            .tabs
            .iter()
            .skip(1)
            .fold(ui.available_width(), |rest, _| rest - gap);
        let least = target - 2.0 * gap;
        let width = |(index, tab): (usize, &Tab<'_>)| {
            label_width(ui, kit, self.style(index == current), tab.name).max(least)
        };
        let labels = self.tabs.iter().enumerate().map(width).collect();
        let paddings = [LengthToken::Space3, LengthToken::Space2].map(|token| kit.length(token));
        let mut room = TabRoom::share(available, labels, paddings);
        room.max_label = room.max_label.max(target - 2.0 * room.padding);
        room
    }

    fn tab(
        &self,
        ui: &mut Ui,
        kit: &Kit,
        Tab { id, name }: Tab<'_>,
        room: TabRoom,
        is_selected: bool,
    ) -> Response {
        let padding = room.padding;
        let layout = ControlLayout::new(ui, ControlRole::TextSegment);
        let mut font = kit.font(self.style(is_selected));
        font.size = layout.font.size;
        let label = text::line(ui, name, font, room.max_label);
        let is_cut = label.elided;
        let height = kit.length(LengthToken::SizeRowDense).max(layout.minimum.y);
        // The mark of a cut label can be wider than the room of the label.
        let width = label.size().x.min(room.max_label);
        let target = kit.length(LengthToken::SizeTargetMin);
        let (_, rect) = ui.allocate_space(vec2((width + 2.0 * padding).max(target), height));
        let sense = match self.pointer {
            TabPointer::Click => Sense::click(),
            TabPointer::ClickAndDrag => Sense::click_and_drag(),
        };
        let sense = if is_selected {
            sense
        } else {
            sense - Sense::FOCUSABLE
        };
        let response = ui.interact(rect, id, sense);
        let rect = layout.surface(rect);
        response.widget_info(|| WidgetInfo::labeled(Role::Tab, ui.is_enabled(), name));
        ui.accesskit_node_builder(id, |node| node.set_selected(is_selected));

        if response.hovered() && !is_selected {
            let fill = kit.colour(ColourToken::SurfaceHover);
            ui.painter().rect_filled(rect, 0.0, fill);
        }
        if kit.shows_hover(&response) || kit.shows_press(&response) {
            crate::hover::paint_outline(ui, kit, rect);
        }
        let content = if is_selected {
            ColourToken::TabLabelSelected
        } else {
            ColourToken::TabLabelRest
        };
        text::paint_line(
            ui,
            rect.shrink2(vec2(padding, 0.0)),
            label,
            kit.colour(content),
        );
        if is_selected {
            let mut bar = rect;
            bar.min.y = bar.max.y - kit.length(LengthToken::StrokeSelectionIndicator);
            let colour = kit.colour(ColourToken::TabBarSelected);
            ui.painter().rect_filled(bar, 0.0, colour);
        }
        if is_cut {
            response.on_hover_text(name)
        } else {
            response
        }
    }
}

/// The space that the tabs of a row get.
#[derive(Clone, Copy, Debug, PartialEq)]
struct TabRoom {
    /// The space on each side of a label.
    padding: f32,
    /// The width above which a label is cut.
    max_label: f32,
}
impl TabRoom {
    /// Shares `available` among `labels` with the first of `paddings` at which nothing is cut, or
    /// else with the last one, where the longest labels are cut to the same width.
    fn share(available: f32, mut labels: Vec<f32>, paddings: [f32; 2]) -> Self {
        labels.sort_by(f32::total_cmp);
        let mut room = Self {
            padding: 0.0,
            max_label: f32::INFINITY,
        };
        for padding in paddings {
            let mut rest = labels
                .iter()
                .fold(available, |rest, _| rest - 2.0 * padding);
            room.padding = padding;
            room.max_label = f32::INFINITY;
            let mut waiting = labels.iter().fold(0.0, |count, _| count + 1.0);
            for label in &labels {
                let share = rest / waiting;
                if *label > share {
                    room.max_label = share.max(0.0);
                    break;
                }
                rest -= label;
                waiting -= 1.0;
            }
            if room.max_label.is_infinite() {
                break;
            }
        }
        room
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_narrow_row_first_takes_padding_and_then_cuts_the_longest_labels() {
        let share = |available| TabRoom::share(available, vec![50.0, 10.0, 40.0], [12.0, 8.0]);
        for (available, padding, max_label) in [
            (172.0, 12.0, f32::INFINITY),
            (171.0, 8.0, f32::INFINITY),
            (148.0, 8.0, f32::INFINITY),
            (138.0, 8.0, 40.0),
            (118.0, 8.0, 30.0),
        ] {
            let room = TabRoom { padding, max_label };
            assert_eq!(share(available), room, "{available}");
        }
    }
}

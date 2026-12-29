// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The row of tabs above the views it switches between (design system 12 §1 and §2).

use eframe::egui::EventFilter;
use eframe::egui::Id;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::Vec2;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Orientation;
use eframe::egui::accesskit::Role;
use eframe::egui::emath::GuiRounding;
use eframe::egui::style::ScrollAnimation;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::focus;
use crate::hover;
use crate::keys;
use crate::kit::Kit;
use crate::text;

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
    pub(crate) line: StripLine,
}

/// How the tabs stand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum StripLine {
    /// Beside each other above the panel.
    Row,
    /// Below each other, all this wide, at the left of the panel.
    Column(f32),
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
            ui.accesskit_node_builder(ui.unique_id(), |node| {
                node.set_orientation(match self.line {
                    StripLine::Row => Orientation::Horizontal,
                    StripLine::Column(_) => Orientation::Vertical,
                });
            });
            match self.line {
                StripLine::Row => ui.horizontal(|ui| self.tabs(ui, kit, current)).inner,
                StripLine::Column(_) => ui.vertical(|ui| self.tabs(ui, kit, current)).inner,
            }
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
                horizontal_arrows: self.line == StripLine::Row,
                vertical_arrows: self.line != StripLine::Row,
                ..EventFilter::default()
            },
        );
        let (next, previous) = match self.line {
            StripLine::Row => (Key::ArrowRight, Key::ArrowLeft),
            StripLine::Column(_) => (Key::ArrowDown, Key::ArrowUp),
        };
        let count = self.tabs.len();
        let mut current = selected;
        if keys::take(ui, next) {
            current = (current + 1) % count;
        }
        if keys::take(ui, previous) {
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
    fn tabs(&self, ui: &mut Ui, kit: &Kit, current: usize) -> StripInput {
        ui.spacing_mut().item_spacing = Vec2::splat(kit.length(LengthToken::Space2));
        let room = match self.line {
            StripLine::Row => self.room(ui, kit, current),
            StripLine::Column(width) => {
                let padding = kit.length(LengthToken::Space3);
                TabRoom {
                    padding,
                    max_label: width - 2.0 * padding,
                }
            }
        };
        let mut input = StripInput {
            current,
            clicked: None,
            dragged: None,
        };
        let mut focused = None;
        // The scroll area snaps its content to physical pixels, while a dock edge can be fractional.
        let scale = ui.pixels_per_point();
        let visible = ui.clip_rect().round_to_pixels(scale).x_range();
        for (index, tab) in self.tabs.iter().enumerate() {
            let response = self.tab(ui, kit, *tab, room, index == current);
            let target = response.rect.round_to_pixels(scale);
            if response.has_focus()
                && (!visible.contains(target.left()) || !visible.contains(target.right()))
            {
                response.scroll_to_me_animation(None, ScrollAnimation::none());
            }
            if index == current && kit.shows_focus(ui, &response) {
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
        if let Some(rect) = focused {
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
        let layout = ControlLayout::new(ui, ControlRole::TextSegment);
        let width = |(index, tab): (usize, &Tab<'_>)| {
            let mut font = kit.font(self.style(index == current));
            font.size = layout.font.size;
            text::line(ui, tab.name, font, f32::INFINITY).size().x
        };
        let paddings = [LengthToken::Space3, LengthToken::Space1].map(|token| kit.length(token));
        let target = kit.length(LengthToken::SizeTargetMin);
        let gap = kit.length(LengthToken::Space2);
        let space = self
            .tabs
            .iter()
            .skip(1)
            .fold(ui.available_width(), |rest, _| rest - gap);
        let labels = self.tabs.iter().enumerate().map(width).collect();
        TabRoom::share(space, labels, paddings, target)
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
        let mut is_cut = label.elided;
        let height = kit.length(LengthToken::SizeRowDense).max(layout.minimum.y);
        let width = match self.line {
            StripLine::Row => (label.size().x.min(room.max_label) + 2.0 * padding)
                .max(kit.length(LengthToken::SizeTargetMin)),
            StripLine::Column(width) => width,
        };
        let (_, rect) = ui.allocate_space(vec2(width, height));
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

        if kit.shows_hover(&response) && !is_selected {
            let fill = kit.colour(ColourToken::SurfaceHover);
            ui.painter().rect_filled(rect, 0.0, fill);
            hover::paint_outline(ui, kit, rect);
        }
        let content = if is_selected {
            ColourToken::TabLabelSelected
        } else {
            ColourToken::TabLabelRest
        };
        let place = rect.shrink2(vec2(padding, 0.0)).intersect(ui.clip_rect());
        if place.width() >= kit.length(LengthToken::SizeIconSmall) {
            let visible = if label.size().x > place.width() {
                is_cut = true;
                text::line(ui, name, kit.font(self.style(is_selected)), place.width())
            } else {
                label
            };
            text::paint_line(ui, place, visible, kit.colour(content));
        } else {
            is_cut = true;
        }
        if is_selected {
            let mut bar = rect;
            let thickness = kit.length(LengthToken::StrokeSelectionIndicator);
            match self.line {
                StripLine::Row => bar.min.y = bar.max.y - thickness,
                StripLine::Column(_) => bar.max.x = bar.min.x + thickness,
            }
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
    fn share(available: f32, mut labels: Vec<f32>, paddings: [f32; 2], target: f32) -> Self {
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
                let requested = label.max(target - 2.0 * padding);
                if requested > share {
                    room.max_label = share.max(0.0);
                    break;
                }
                rest -= requested;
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
        let share = |available| TabRoom::share(available, vec![50.0, 10.0, 40.0], [12.0, 8.0], 0.0);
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

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Tabs (design system 12 §2).

use eframe::egui::AsIdSalt;
use eframe::egui::EventFilter;
use eframe::egui::Id;
use eframe::egui::IdSalt;
use eframe::egui::Key;
use eframe::egui::Response;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_theme::api::TextToken;

use crate::container::Container;
use crate::focus;
use crate::keys;
use crate::kit::Kit;
use crate::text;

/// Switches between views of the same level.
#[derive(Clone, Copy, Debug)]
#[must_use = "tabs do nothing until they are shown"]
pub struct Tabs<'a> {
    key: IdSalt,
    label: &'a str,
    names: &'a [&'a str],
}

impl<'a> Tabs<'a> {
    /// Tabs called `names`, `label` as a whole, with a key that is unique among the
    /// elements beside them and the same in every frame.
    pub fn new(key: impl AsIdSalt, label: &'a str, names: &'a [&'a str]) -> Self {
        Self {
            key: IdSalt::new(key),
            label,
            names,
        }
    }

    /// Adds the tabs to `ui`, and below them the panel of the selected one, which `panel` draws.
    ///
    /// Returns the index of another tab once the user selects it. `panel` gets the index of the
    /// tab whose panel it draws.
    pub fn show(
        self,
        ui: &mut Ui,
        kit: &Kit,
        selected: usize,
        panel: impl FnOnce(&mut Ui, usize),
    ) -> Option<usize> {
        let id = ui.make_persistent_id(self.key);
        let current = self.follow_keys(ui, id, selected);
        let list = Container {
            id,
            role: Role::TabList,
            name: self.label,
        };
        let clicked = list.show(ui, |ui| {
            ui.horizontal(|ui| self.row(ui, kit, id, current)).inner
        });

        if let Some(name) = self.names.get(current) {
            let place = Container {
                id: tab_id(id, current),
                role: Role::TabPanel,
                name,
            };
            place.show(ui, |ui| panel(ui, current));
        }
        clicked.or(Some(current)).filter(|index| *index != selected)
    }

    /// The tab that is selected after the keys pressed in this pass.
    fn follow_keys(&self, ui: &Ui, id: Id, selected: usize) -> usize {
        let focused = tab_id(id, selected);
        if self.names.is_empty() || !ui.memory(|memory| memory.has_focus(focused)) {
            return selected;
        }

        focus::hold(
            ui,
            focused,
            EventFilter {
                horizontal_arrows: true,
                ..EventFilter::default()
            },
        );
        let count = self.names.len();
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
        if current != selected {
            focus::move_to(ui, tab_id(id, current));
        }
        current
    }

    /// Draws the tabs and returns the one that was clicked.
    fn row(&self, ui: &mut Ui, kit: &Kit, id: Id, current: usize) -> Option<usize> {
        ui.spacing_mut().item_spacing.x = 0.0;
        let room = self.room(ui, kit);
        let mut clicked = None;
        let mut focused = None;
        for (index, name) in self.names.iter().enumerate() {
            let is_selected = index == current;
            let response = tab(ui, kit, (tab_id(id, index), name), room, is_selected);
            if response.has_focus() {
                focused = Some(response.rect);
            }
            if response.clicked() {
                keys::take_activation(ui);
                focus::move_to(ui, response.id);
                clicked = Some(index);
            }
        }
        if let Some(rect) = focused
            && focus::is_visible(ui)
        {
            focus::paint_ring(ui, kit, rect);
        }
        clicked
    }

    /// The room of each tab, so that all of them fit.
    fn room(&self, ui: &Ui, kit: &Kit) -> TabRoom {
        let font = kit.font(TextToken::Body);
        let labels = self
            .names
            .iter()
            .map(|name| text::line(ui, name, font.clone(), f32::INFINITY).size().x)
            .collect();
        let paddings = [LengthToken::Space3, LengthToken::Space2].map(|token| kit.length(token));
        TabRoom::share(ui.available_width(), labels, paddings)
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
                    room.max_label = share;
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
fn tab_id(tabs: Id, index: usize) -> Id {
    tabs.with(("tab", index))
}

fn tab(
    ui: &mut Ui,
    kit: &Kit,
    (id, name): (Id, &str),
    room: TabRoom,
    is_selected: bool,
) -> Response {
    let padding = room.padding;
    let font = kit.font(TextToken::Body);
    let label = text::line(ui, name, font, room.max_label);
    let is_cut = label.elided;
    let height = kit.length(LengthToken::SizeControl);
    let (_, rect) = ui.allocate_space(vec2(label.size().x + 2.0 * padding, height));
    let sense = if is_selected {
        Sense::click()
    } else {
        Sense::click() - Sense::FOCUSABLE
    };
    let response = ui.interact(rect, id, sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Tab, ui.is_enabled(), name));
    ui.accesskit_node_builder(id, |node| node.set_selected(is_selected));

    if response.hovered() && !is_selected {
        let fill = kit.colour(ColourToken::SurfaceHover);
        ui.painter().rect_filled(rect, 0.0, fill);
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

#[cfg(test)]
mod tests;

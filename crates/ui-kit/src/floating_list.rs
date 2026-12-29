// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list that opens at a field or a menu title, and its rows (design system 10 §4, 11 §5).

use eframe::egui::Frame;
use eframe::egui::Id;
use eframe::egui::Margin;
use eframe::egui::Popup;
use eframe::egui::PopupCloseBehavior;
use eframe::egui::PopupKind;
use eframe::egui::Rect;
use eframe::egui::Response;
use eframe::egui::ScrollArea;
use eframe::egui::Sense;
use eframe::egui::Ui;
use eframe::egui::WidgetInfo;
use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use flieder_egui::ControlLayout;
use flieder_egui::design::ControlRole;
use spwk_ports_platform::api::Availability;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;

use crate::container::Container;
use crate::focus;
use crate::hover;
use crate::kit::Kit;
use crate::mark;
use crate::mark::Mark;
use crate::text;

/// Shows a list below `anchor` and draws `rows` into it.
///
/// Returns what `rows` returns, and whether the user pressed the pointer outside of the list and
/// its anchor. `rows` first runs in a sizing pass, in which nothing can take the focus.
pub(crate) fn show<T>(
    ui: &Ui,
    kit: &Kit,
    anchor: &Response,
    list: Container<'_>,
    rows: impl FnOnce(&mut Ui) -> T,
) -> Option<(T, PressedOutside)> {
    show_popup(
        ui,
        kit,
        (Popup::from_response(anchor), anchor.rect),
        list,
        rows,
    )
}

/// Shows a list like [`show`] beside `place`, which belongs to no element of its own.
pub(crate) fn show_at<T>(
    ui: &Ui,
    kit: &Kit,
    place: Rect,
    list: Container<'_>,
    rows: impl FnOnce(&mut Ui) -> T,
) -> Option<(T, PressedOutside)> {
    let popup = Popup::new(
        list.id.with("popup"),
        ui.ctx().clone(),
        place,
        ui.layer_id(),
    );
    show_popup(ui, kit, (popup, Rect::NOTHING), list, rows)
}

/// Shows `popup`, for which a press on `anchor` is none outside of it.
fn show_popup<T>(
    ui: &Ui,
    kit: &Kit,
    (popup, anchor): (Popup<'_>, Rect),
    list: Container<'_>,
    rows: impl FnOnce(&mut Ui) -> T,
) -> Option<(T, PressedOutside)> {
    let shown = popup
        .kind(PopupKind::Popup)
        .open(true)
        .close_behavior(PopupCloseBehavior::IgnoreClicks)
        .frame(frame(kit))
        .show(|ui| {
            ui.spacing_mut().item_spacing.y = kit.length(LengthToken::Space2);
            list.show(ui, rows)
        })?;
    let outside = ui.input(|input| {
        let position = input.pointer.interact_pos();
        input.pointer.any_pressed()
            && position.is_some_and(|position| {
                !shown.response.rect.contains(position) && !anchor.contains(position)
            })
    });
    Some((shown.inner, PressedOutside(outside)))
}

/// Draws `rows`, which scroll where the window is too low for all of them.
pub(crate) fn scrolled<T>(ui: &mut Ui, kit: &Kit, rows: impl FnOnce(&mut Ui) -> T) -> T {
    let around = frame(kit).total_margin().sum().y;
    let height = ui.content_rect().height() - around;
    // egui gives a new area less height than the window has.
    ui.set_max_height(height);
    ScrollArea::vertical()
        .max_height(height)
        .show(ui, rows)
        .inner
}

/// The width of the rows in a list that is as wide as its anchor.
pub(crate) fn row_width(kit: &Kit, anchor: &Response) -> f32 {
    anchor.rect.width() - frame(kit).total_margin().sum().x
}

fn frame(kit: &Kit) -> Frame {
    Frame::NONE
        .fill(kit.colour(ColourToken::MenuFill))
        .stroke(kit.transient_border(ColourToken::MenuBorder))
        .inner_margin(Margin::from(kit.length(LengthToken::Space1)))
}

/// Whether the user pressed the pointer outside of a list and its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PressedOutside(pub(crate) bool);

/// One row of a list.
#[derive(Clone, Copy)]
pub(crate) struct Row<'a> {
    pub(crate) id: Id,
    pub(crate) role: Role,
    pub(crate) label: &'a str,
    pub(crate) mark: Option<Mark>,
    pub(crate) shortcut: Option<&'a str>,
    pub(crate) availability: Availability,
    /// Why the row cannot be chosen now.
    pub(crate) obstacle: Option<&'a str>,
}

impl Row<'_> {
    /// The width that shows the whole row.
    pub(crate) fn width(&self, ui: &Ui, kit: &Kit) -> f32 {
        let measure = |part: &str| {
            let font = ControlLayout::new(ui, ControlRole::TableRow).font;
            text::line(ui, part, font, f32::INFINITY).size().x
        };
        let shortcut = self
            .shortcut
            .map_or(0.0, |part| kit.length(LengthToken::Space6) + measure(part));
        let desired = text_offset(kit) + measure(self.label) + shortcut + kit.inset();
        desired.min(ui.content_rect().width() - frame(kit).total_margin().sum().x)
    }

    /// Draws the row; `sense` tells whether it can have the focus.
    pub(crate) fn show(&self, ui: &mut Ui, kit: &Kit, width: f32, sense: Sense) -> Response {
        let layout = ControlLayout::new(ui, ControlRole::TableRow);
        let room = width - text_offset(kit) - kit.inset();
        let shortcut = self
            .shortcut
            .map(|keys| text::wrapped(ui, keys, layout.font.clone(), room));
        let reserved = shortcut
            .as_ref()
            .map_or(0.0, |keys| keys.size().x + kit.length(LengthToken::Space6));
        let label = text::wrapped(ui, self.label, layout.font.clone(), room);
        let below = shortcut.is_some() && (label.size().x + reserved).round() > room.round();
        let keys_height = shortcut.as_ref().map_or(0.0, |keys| keys.size().y);
        let content_height = if below {
            label.size().y + keys_height
        } else {
            label.size().y.max(keys_height)
        };
        let height = kit
            .length(LengthToken::SizeRowDense)
            .max(layout.minimum.y)
            .max(content_height + 2.0 * ui.spacing().button_padding.y);
        let (_, rect) = ui.allocate_space(vec2(width, height));
        let response = ui.interact(rect, self.id, sense);
        let rect = layout.surface(rect);
        let available = self.availability == Availability::Available;
        response.widget_info(|| WidgetInfo::labeled(self.role, available, self.label));
        if let Some(shortcut) = self.shortcut {
            ui.accesskit_node_builder(self.id, |node| node.set_keyboard_shortcut(shortcut));
        }

        if available && (response.hovered() || response.has_focus()) {
            let fill = kit.colour(ColourToken::MenuItemFillHover);
            ui.painter().rect_filled(rect, 0.0, fill);
            hover::paint_outline(ui, kit, rect);
        }
        let (content, secondary) = match self.availability {
            Availability::Available => (ColourToken::TextPrimary, ColourToken::MenuShortcut),
            Availability::Unavailable => (ColourToken::TextDisabled, ColourToken::TextDisabled),
        };
        let mut place = rect;
        if let Some(mark) = self.mark {
            place.min.x += kit.length(LengthToken::Space1);
            place.set_width(kit.length(LengthToken::SizeIconSmall));
            mark::paint(ui.painter(), kit, place, mark, kit.colour(content));
        }

        place = rect;
        place.min.x += text_offset(kit);
        place.max.x -= kit.inset();
        let mut caption = place;
        if below {
            caption.max.y -= keys_height;
            place.min.y += label.size().y;
        }
        text::paint_line(ui, caption, label, kit.colour(content));
        if let Some(shortcut) = shortcut {
            place.min.x = place.max.x - shortcut.size().x;
            text::paint_line(ui, place, shortcut, kit.colour(secondary));
        }
        match self.obstacle {
            Some(obstacle) => {
                ui.accesskit_node_builder(self.id, |node| node.set_description(obstacle));
                if response.has_focus() && focus::is_visible(ui) {
                    response.show_tooltip_text(obstacle);
                }
                response.on_hover_text(obstacle)
            }
            None => response,
        }
    }
}

/// Draws the focus indicator of the row that has the focus, after all rows.
pub(crate) fn paint_focus(ui: &Ui, kit: &Kit, rows: &[Response]) {
    let focused = rows.iter().find(|row| row.has_focus());
    if let Some(row) = focused
        && focus::is_visible(ui)
    {
        focus::paint_ring(ui, kit, row.rect);
    }
}

/// Where the text of a row starts, behind the place for a mark.
fn text_offset(kit: &Kit) -> f32 {
    2.0 * kit.length(LengthToken::Space1) + kit.length(LengthToken::SizeIconSmall)
}

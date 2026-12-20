// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ways to give a drop-down list's current choice to AT-SPI, where accesskit_unix 0.24.2 passes a
//! combo box's value to no interface (AccessKit/accesskit#824).

use eframe::egui::{self, Id, Rect, Response, Sense, Ui, UiBuilder, accesskit};

/// Where the inspector's drop-down list puts its current choice besides the value egui sets.
#[derive(Clone, Copy, Debug)]
pub enum ComboChoice {
    /// Only the value egui sets.
    Value,
    /// A selected `MenuListOption` child that holds the choice while the list is closed.
    SelectedChild,
    /// As `SelectedChild`, with an id of its own for each choice, so that a new choice replaces
    /// the node and AccessKit reports a selection change on the combo box.
    SelectedChildPerChoice,
    /// The combo box's description.
    Description,
}

impl ComboChoice {
    /// Reads the value of `--combo-choice`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "value" => Some(Self::Value),
            "child" => Some(Self::SelectedChild),
            "child-per-choice" => Some(Self::SelectedChildPerChoice),
            "description" => Some(Self::Description),
            _ => None,
        }
    }

    /// The option's value, for the log.
    pub fn name(self) -> &'static str {
        match self {
            Self::Value => "value",
            Self::SelectedChild => "child",
            Self::SelectedChildPerChoice => "child-per-choice",
            Self::Description => "description",
        }
    }
}

/// Exposes `choice` on the combo box whose button is `combo`, as `how` asks.
///
/// Call it right after the combo box, in the same `Ui`. The child `Ui` of the child variants is
/// made in every frame, so that the automatic ids of later widgets do not change when the list
/// opens; its option node exists only while the list is closed.
pub fn expose(ui: &mut Ui, combo: &Response, choice: &str, how: ComboChoice) {
    let open = egui::ComboBox::is_open(ui.ctx(), combo.id);
    let rect = ui
        .ctx()
        .read_response(combo.id)
        .map_or(combo.rect, |r| r.rect);
    match how {
        ComboChoice::Value => {}
        ComboChoice::Description => {
            if !open {
                ui.ctx()
                    .accesskit_node_builder(combo.id, |n| n.set_description(choice));
            }
        }
        ComboChoice::SelectedChild | ComboChoice::SelectedChildPerChoice => {
            let child = ui.new_child(
                UiBuilder::new()
                    .id_salt("combo-choice")
                    .max_rect(rect)
                    .accessibility_parent(combo.id),
            );
            if !open {
                let id = match how {
                    ComboChoice::SelectedChildPerChoice => combo.id.with(("choice", choice)),
                    _ => combo.id.with("choice"),
                };
                add_option(&child, id, rect, choice);
            }
        }
    }
}

fn add_option(child: &Ui, id: Id, rect: Rect, choice: &str) {
    child.interact(rect, id, Sense::hover());
    child.ctx().accesskit_node_builder(id, |n| {
        n.set_role(accesskit::Role::MenuListOption);
        n.set_label(choice);
        n.set_selected(true);
        n.set_bounds(accesskit::Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}

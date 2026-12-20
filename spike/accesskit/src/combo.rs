// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Ways to give a drop-down list's current choice to AT-SPI, where accesskit_unix 0.24.2 passes a
//! combo box's value to no interface (AccessKit/accesskit#824), and the open list as design
//! system 11 §5 has `ui-kit` build it.

use eframe::egui::{self, Id, Rect, Response, Sense, Ui, UiBuilder, accesskit};

/// Tour keys of the article list's options, in the order of `ARTICLES`.
pub const OPTION_KEYS: [&str; 3] = ["insp.article.0", "insp.article.1", "insp.article.2"];

/// How the inspector's drop-down list builds its open list and takes the keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComboList {
    /// egui 0.38.0 as it is: an unnamed list of toggle buttons that Space or Enter opens.
    Egui,
    /// As design system 11 §5 has `ui-kit` build it: the list named after the field, its options
    /// `ListBoxOption`s with the current choice selected, the field's expanded state, Alt+Down
    /// opening, a choice closing the list, and the focus back on the field when it closes.
    UiKit,
}

impl ComboList {
    /// Reads the value of `--combo-list`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "egui" => Some(Self::Egui),
            "ui-kit" => Some(Self::UiKit),
            _ => None,
        }
    }

    /// The option's value, for the log.
    pub fn name(self) -> &'static str {
        match self {
            Self::Egui => "egui",
            Self::UiKit => "ui-kit",
        }
    }
}

/// Where the focus goes when the `ui-kit` list opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenFocus {
    /// It stays on the field; Down or Up moves it into the list, as egui's menus do.
    Field,
    /// It moves to the option of the current choice.
    Choice,
}

impl OpenFocus {
    /// Reads the value of `--combo-open-focus`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "field" => Some(Self::Field),
            "choice" => Some(Self::Choice),
            _ => None,
        }
    }

    /// The option's value, for the log.
    pub fn name(self) -> &'static str {
        match self {
            Self::Field => "field",
            Self::Choice => "choice",
        }
    }
}

/// Which option of the open `ui-kit` list carries the selected state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OptionSelected {
    /// The current choice.
    Choice,
    /// The option with the focus, or the current choice while no option has it.
    Focus,
}

impl OptionSelected {
    /// Reads the value of `--combo-selected`.
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "choice" => Some(Self::Choice),
            "focus" => Some(Self::Focus),
            _ => None,
        }
    }

    /// The option's value, for the log.
    pub fn name(self) -> &'static str {
        match self {
            Self::Choice => "choice",
            Self::Focus => "focus",
        }
    }
}

/// What the list did in this frame, for the log.
#[derive(Debug)]
pub enum ListChange {
    Opened,
    /// The focus was moved to the option of the current choice.
    FocusedChoice,
    /// The list closed; `focus_returned` tells whether the focus was put back on the field.
    Closed {
        focus_returned: bool,
    },
}

/// The `ui-kit` behaviour around the list's opening and closing, followed frame by frame.
#[derive(Default)]
pub struct ListFollow {
    open: bool,
    options: Vec<Id>,
    focus_choice: bool,
}

impl ListFollow {
    /// Moves the focus as `ui-kit` does; call it after the combo box `combo` in every frame.
    ///
    /// `options` are this frame's option ids while the list is open, `current` the index of the
    /// choice before this frame. The focus goes to the choice one frame after opening, because
    /// egui shows a popup's first frame as an invisible sizing pass.
    pub fn follow(
        &mut self,
        ctx: &egui::Context,
        combo: Id,
        open: bool,
        options: Vec<Id>,
        current: usize,
        open_focus: OpenFocus,
    ) -> Option<ListChange> {
        let focused = ctx.memory(|m| m.focused());
        let change = if open && !self.open {
            self.focus_choice = open_focus == OpenFocus::Choice && focused == Some(combo);
            ctx.request_repaint();
            Some(ListChange::Opened)
        } else if open && self.focus_choice {
            self.focus_choice = false;
            options.get(current).map(|id| {
                ctx.memory_mut(|m| m.request_focus(*id));
                ListChange::FocusedChoice
            })
        } else if !open && self.open {
            // egui drops the focus on Escape and when the focused option disappears.
            let focus_returned = focused.is_none_or(|f| self.options.contains(&f));
            if focus_returned {
                ctx.memory_mut(|m| m.request_focus(combo));
            }
            Some(ListChange::Closed { focus_returned })
        } else {
            None
        };
        self.open = open;
        if open {
            self.options = options;
        }
        change
    }
}

/// Gives an option of the open list the role and state `ui-kit` gives it.
pub fn mark_option(ctx: &egui::Context, id: Id, selected: bool) {
    ctx.accesskit_node_builder(id, |n| {
        n.set_role(accesskit::Role::ListBoxOption);
        n.clear_toggled();
        n.set_selected(selected);
    });
}

/// Names the open list after the field's label and sets the field's expanded state.
pub fn mark_list(ctx: &egui::Context, combo: Id, label: &str, open: bool) {
    if open {
        ctx.accesskit_node_builder(popup_id(combo), |n| n.set_label(label));
    }
    ctx.accesskit_node_builder(combo, |n| n.set_expanded(open));
}

/// The id egui 0.38.0 gives the popup of the combo box `combo`.
pub fn popup_id(combo: Id) -> Id {
    combo.with("popup")
}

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

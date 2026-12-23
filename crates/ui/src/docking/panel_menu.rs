// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menu in the header of a panel, the keyboard's way to docking (design system 12 §1).

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_shared_kernel::api::MessageId;

use crate::docking::panel::Panel;

/// What the menu does with its panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PanelCommand {
    /// Asks where the panel goes.
    Move,
    /// Gives the panel a window of its own.
    Float,
}

impl PanelCommand {
    const ALL: [Self; 2] = [Self::Move, Self::Float];

    /// The command that the menu calls `id`.
    pub(crate) fn from_id(id: CommandId) -> Option<Self> {
        Self::ALL.into_iter().find(|command| command.id() == id)
    }

    const fn id(self) -> CommandId {
        CommandId::new(match self {
            Self::Move => "panel-move",
            Self::Float => "panel-float",
        })
    }

    const fn label(self) -> MessageId {
        match self {
            Self::Move => MessageId::new("panel-move"),
            Self::Float => MessageId::new("panel-float"),
        }
    }
}

/// The menu of `panel`, which `float` lets float.
pub(crate) fn describe(translator: &Translator, panel: Panel, float: Availability) -> Menu {
    let title = translator.text(panel.title());
    let title = Arguments::new().text("panel", &title);
    let entries = PanelCommand::ALL.map(|command| {
        MenuEntry::Item(MenuItem {
            command: command.id(),
            label: translator.text(command.label()).into_owned(),
            shortcut: None,
            mark: ItemMark::None,
            availability: match command {
                PanelCommand::Move => Availability::Available,
                PanelCommand::Float => float,
            },
        })
    });
    Menu {
        title: translator.text_with(MessageId::new("panel-menu"), &title),
        entries: entries.into(),
    }
}

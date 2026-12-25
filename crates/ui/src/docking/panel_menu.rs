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

use crate::docking::full_screen::ScreenState;
use crate::docking::panel::Panel;

/// What the menu does with its panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PanelCommand {
    /// Asks where the panel goes.
    Move,
    /// Gives the panel a window of its own.
    Float,
    /// Lets the floating window of the panel fill a monitor, or ends that.
    FullScreen,
}

impl PanelCommand {
    const ALL: [Self; 3] = [Self::Move, Self::Float, Self::FullScreen];

    /// The command that the menu calls `id`.
    pub(crate) fn from_id(id: CommandId) -> Option<Self> {
        Self::ALL.into_iter().find(|command| command.id() == id)
    }

    const fn id(self) -> CommandId {
        CommandId::new(match self {
            Self::Move => "panel-move",
            Self::Float => "panel-float",
            Self::FullScreen => "panel-full-screen",
        })
    }
}

/// The menu of `panel`, which `float` lets float; `screen` is the state of a floating window and
/// `None` in the main window, which has its own menus.
pub(crate) fn describe(
    translator: &Translator,
    panel: Panel,
    float: Availability,
    screen: Option<ScreenState>,
) -> Menu {
    let title = translator.text(panel.title());
    let title = Arguments::new().text("panel", &title);
    let item = |command: PanelCommand, label: String, availability| {
        MenuEntry::Item(MenuItem {
            command: command.id(),
            label,
            shortcut: None,
            mark: ItemMark::None,
            availability,
            obstacle: None,
        })
    };
    let to_other_place = translator.text(MessageId::new("panel-move")).into_owned();
    let to_window = translator.text(MessageId::new("panel-float")).into_owned();
    let mut entries = vec![
        item(PanelCommand::Move, to_other_place, Availability::Available),
        item(PanelCommand::Float, to_window, float),
    ];
    if let Some(screen) = screen {
        let label = screen.command_label(translator);
        entries.push(MenuEntry::Separator);
        entries.push(item(
            PanelCommand::FullScreen,
            label,
            Availability::Available,
        ));
    }
    Menu {
        title: translator.text_with(MessageId::new("panel-menu"), &title),
        entries,
    }
}

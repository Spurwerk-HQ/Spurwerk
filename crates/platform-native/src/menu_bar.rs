// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The menu bar of macOS (ADR-0056).

use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::sync::Arc;

use muda::CheckMenuItem;
use muda::MenuEvent;
use muda::MenuId;
use muda::PredefinedMenuItem;
use muda::Submenu;
use muda::accelerator::Key as MacKey;
use muda::accelerator::KeyAccelerator;
use muda::accelerator::Modifiers as MacModifiers;
use muda::accelerator::NamedKey;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::Key;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuBarError;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_ports_platform::api::MenuReport;
use spwk_ports_platform::api::NativeMenuBar;
use spwk_ports_platform::api::PlatformAction;
use spwk_ports_platform::api::PlatformItem;
use spwk_ports_platform::api::Shortcut;

use crate::menu_shape::has_same_shape;

/// The menu bar at the top of the screen.
#[derive(Default)]
pub struct MacMenuBar {
    shown: Option<Shown>,
}

/// The menus in the menu bar with the description that they follow.
struct Shown {
    menus: Vec<Menu>,
    bar: muda::Menu,
    items: Vec<ShownItem>,
}

/// An item that can change while it is in the menu bar.
enum ShownItem {
    Plain(muda::MenuItem),
    Marked(CheckMenuItem),
}

/// Keys that are not called by the character they write.
const NAMED_KEYS: [(Key, NamedKey); 14] = [
    (Key::F1, NamedKey::F1),
    (Key::F2, NamedKey::F2),
    (Key::F3, NamedKey::F3),
    (Key::F4, NamedKey::F4),
    (Key::F5, NamedKey::F5),
    (Key::F6, NamedKey::F6),
    (Key::F7, NamedKey::F7),
    (Key::F8, NamedKey::F8),
    (Key::F9, NamedKey::F9),
    (Key::F10, NamedKey::F10),
    (Key::F11, NamedKey::F11),
    (Key::F12, NamedKey::F12),
    (Key::Escape, NamedKey::Escape),
    (Key::Pause, NamedKey::Pause),
];
const SYMBOLS: [(Key, &str); 3] = [(Key::Comma, ","), (Key::Plus, "+"), (Key::Minus, "-")];

impl Debug for MacMenuBar {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        let menus = self.shown.as_ref().map(|shown| &shown.menus);
        formatter
            .debug_struct("MacMenuBar")
            .field("menus", &menus)
            .finish_non_exhaustive()
    }
}

impl NativeMenuBar for MacMenuBar {
    fn install(&mut self, commands: Vec<CommandId>, report: MenuReport) {
        MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
            let chosen = event.id().as_ref();
            if let Some(command) = commands.iter().find(|command| command.as_str() == chosen) {
                report(*command);
            }
        })));
    }

    fn show(&mut self, menus: &[Menu]) -> Result<(), MenuBarError> {
        if let Some(shown) = &mut self.shown
            && has_same_shape(&shown.menus, menus)
        {
            shown.follow(menus);
            return Ok(());
        }

        // The menus shown before are dropped only once they are no longer in the menu bar.
        let shown = Shown::build(menus).map_err(|error| MenuBarError::new(error.to_string()))?;
        shown.bar.init_for_nsapp();
        self.shown = Some(shown);
        Ok(())
    }
}

impl Shown {
    fn build(menus: &[Menu]) -> muda::Result<Self> {
        let bar = muda::Menu::new();
        let mut items = Vec::new();
        for menu in menus {
            let submenu = Submenu::new(escaped(&menu.title), true);
            for entry in &menu.entries {
                match entry {
                    MenuEntry::Item(item) => {
                        let item = ShownItem::new(item)?;
                        item.append_to(&submenu)?;
                        items.push(item);
                    }
                    MenuEntry::Platform(item) => submenu.append(&platform_item(item))?,
                    MenuEntry::Separator | _ => submenu.append(&PredefinedMenuItem::separator())?,
                }
            }
            bar.append(&submenu)?;
        }
        Ok(Self {
            menus: menus.to_vec(),
            bar,
            items,
        })
    }

    /// Takes over the labels and states of `menus`, which have the same shape.
    fn follow(&mut self, menus: &[Menu]) {
        for (shown, (old, new)) in self.items.iter().zip(items(&self.menus).zip(items(menus))) {
            shown.follow(old, new);
        }
        if self.menus != menus {
            self.menus = menus.to_vec();
        }
    }
}

impl ShownItem {
    fn new(item: &MenuItem) -> muda::Result<Self> {
        let id = MenuId::new(item.command.as_str());
        let label = escaped(&item.label);
        let is_enabled = item.availability == Availability::Available;
        let keys = item.shortcut.as_ref().map(|shortcut| shortcut.keys);
        let accelerator = keys.map(accelerator);
        Ok(if let Some(is_checked) = is_checked(item.mark) {
            let shown = CheckMenuItem::with_id(id, label, is_enabled, is_checked, None);
            shown.set_key_accelerator(accelerator)?;
            Self::Marked(shown)
        } else {
            let shown = muda::MenuItem::with_id(id, label, is_enabled, None);
            shown.set_key_accelerator(accelerator)?;
            Self::Plain(shown)
        })
    }

    fn append_to(&self, menu: &Submenu) -> muda::Result<()> {
        match self {
            Self::Plain(shown) => menu.append(shown),
            Self::Marked(shown) => menu.append(shown),
        }
    }

    fn follow(&self, old: &MenuItem, new: &MenuItem) {
        if old.label != new.label {
            let label = escaped(&new.label);
            match self {
                Self::Plain(shown) => shown.set_text(label),
                Self::Marked(shown) => shown.set_text(label),
            }
        }
        if old.availability != new.availability {
            let is_enabled = new.availability == Availability::Available;
            match self {
                Self::Plain(shown) => shown.set_enabled(is_enabled),
                Self::Marked(shown) => shown.set_enabled(is_enabled),
            }
        }
        // A click changes the mark by itself, so the item is asked and not the old description.
        if let (Self::Marked(shown), Some(is_checked)) = (self, is_checked(new.mark))
            && shown.is_checked() != is_checked
        {
            shown.set_checked(is_checked);
        }
    }
}

fn items(menus: &[Menu]) -> impl Iterator<Item = &MenuItem> {
    let entries = menus.iter().flat_map(|menu| &menu.entries);
    entries.filter_map(|entry| match entry {
        MenuEntry::Item(item) => Some(item),
        MenuEntry::Separator | MenuEntry::Platform(_) | _ => None,
    })
}

fn platform_item(item: &PlatformItem) -> PredefinedMenuItem {
    let label = escaped(&item.label);
    match item.action {
        PlatformAction::Hide => PredefinedMenuItem::hide(Some(&label)),
        PlatformAction::HideOthers => PredefinedMenuItem::hide_others(Some(&label)),
        PlatformAction::ShowAll => PredefinedMenuItem::show_all(Some(&label)),
    }
}

/// Whether the item has a check mark, or `None` when it has no state.
fn is_checked(mark: ItemMark) -> Option<bool> {
    match mark {
        ItemMark::None => None,
        ItemMark::Check(marked) | ItemMark::Radio(marked) => Some(marked == Marked::Yes),
    }
}

/// The label in the form of `muda`, for which a single `&` marks an access key.
fn escaped(label: &str) -> String {
    label.replace('&', "&&")
}

fn accelerator(shortcut: Shortcut) -> KeyAccelerator {
    let held = shortcut.modifiers();
    let mut modifiers = MacModifiers::empty();
    modifiers.set(MacModifiers::META, held.primary);
    modifiers.set(MacModifiers::SHIFT, held.shift);
    modifiers.set(MacModifiers::ALT, held.alt);
    KeyAccelerator::new(modifiers, mac_key(shortcut.key()))
}

fn mac_key(key: Key) -> MacKey {
    if let Some((_, named)) = NAMED_KEYS.iter().find(|(known, _)| *known == key) {
        return MacKey::Named(*named);
    }
    let symbol = SYMBOLS.iter().find(|(known, _)| *known == key);
    let written = symbol.map_or_else(|| key.name().to_lowercase(), |(_, text)| (*text).to_owned());
    MacKey::Character(written)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(text: &str) -> KeyAccelerator {
        accelerator(text.parse().unwrap())
    }

    #[test]
    fn shortcuts_keep_their_keys() {
        let meta = MacModifiers::META;
        for (text, modifiers, key) in [
            ("Primary+S", meta, MacKey::Character("s".to_owned())),
            ("Primary+Comma", meta, MacKey::Character(",".to_owned())),
            ("Primary+1", meta, MacKey::Character("1".to_owned())),
            (
                "Primary+Shift+Alt+Z",
                meta | MacModifiers::SHIFT | MacModifiers::ALT,
                MacKey::Character("z".to_owned()),
            ),
            ("F11", MacModifiers::empty(), MacKey::Named(NamedKey::F11)),
        ] {
            assert_eq!(keys(text), KeyAccelerator::new(modifiers, key), "{text}");
        }
    }

    #[test]
    fn every_key_has_one_character_or_a_name() {
        for key in Key::ALL {
            if let MacKey::Character(text) = mac_key(*key) {
                assert_eq!(text.chars().count(), 1, "{key:?}");
            }
        }
    }
}

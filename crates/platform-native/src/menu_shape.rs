// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What of the menus the platform can change in place.

use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuEntry;

/// Whether `new` differs from `old` only in labels, availability and marks of its items.
pub(crate) fn has_same_shape(old: &[Menu], new: &[Menu]) -> bool {
    old.len() == new.len()
        && old.iter().zip(new).all(|(old, new)| {
            old.title == new.title
                && old.entries.len() == new.entries.len()
                && old.entries.iter().zip(&new.entries).all(is_same_line)
        })
}

fn is_same_line((old, new): (&MenuEntry, &MenuEntry)) -> bool {
    let (MenuEntry::Item(old), MenuEntry::Item(new)) = (old, new) else {
        return old == new;
    };
    old.command == new.command
        && old.shortcut == new.shortcut
        && (old.mark == ItemMark::None) == (new.mark == ItemMark::None)
}

#[cfg(test)]
mod tests {
    use spwk_ports_platform::api::Availability;
    use spwk_ports_platform::api::CommandId;
    use spwk_ports_platform::api::ItemShortcut;
    use spwk_ports_platform::api::Marked;
    use spwk_ports_platform::api::MenuItem;

    use super::*;

    fn item() -> MenuItem {
        MenuItem {
            command: CommandId::new("plan"),
            label: "Plan".to_owned(),
            shortcut: None,
            mark: ItemMark::Radio(Marked::No),
            availability: Availability::Available,
            obstacle: None,
        }
    }

    fn menus(item: MenuItem) -> Vec<Menu> {
        vec![Menu {
            title: "View".to_owned(),
            entries: vec![MenuEntry::Item(item), MenuEntry::Separator],
        }]
    }

    #[test]
    fn labels_and_states_change_in_place() {
        let changed = MenuItem {
            label: "Planen".to_owned(),
            mark: ItemMark::Radio(Marked::Yes),
            availability: Availability::Unavailable,
            ..item()
        };
        assert!(has_same_shape(&menus(item()), &menus(changed)));
    }

    #[test]
    fn everything_else_needs_new_menus() {
        let shown = menus(item());
        let shortcut = ItemShortcut {
            keys: "Primary+1".parse().unwrap(),
            text: "⌘1".to_owned(),
        };
        let mut shorter = shown.clone();
        shorter[0].entries.pop();
        let mut renamed = shown.clone();
        renamed[0].title = "Ansicht".to_owned();
        for changed in [
            menus(MenuItem {
                shortcut: Some(shortcut),
                ..item()
            }),
            menus(MenuItem {
                command: CommandId::new("build"),
                ..item()
            }),
            menus(MenuItem {
                mark: ItemMark::None,
                ..item()
            }),
            shorter,
            renamed,
            Vec::new(),
        ] {
            assert!(!has_same_shape(&shown, &changed), "{changed:?}");
        }
    }
}

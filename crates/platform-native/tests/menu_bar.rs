// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Puts menus into the menu bar of macOS, which works on the main thread only and therefore needs
//! a program without the test harness.

use std::error::Error;
use std::io;
use std::io::Write as _;

use spwk_platform_native::api::native_menu_bar;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::ItemShortcut;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_ports_platform::api::PlatformAction;
use spwk_ports_platform::api::PlatformItem;

fn menus(label: &str, keys: Option<&str>, marked: Marked) -> Result<Vec<Menu>, Box<dyn Error>> {
    let shortcut = keys.map(str::parse).transpose()?;
    Ok(vec![Menu {
        title: "Spurwerk".to_owned(),
        entries: vec![
            MenuEntry::Item(MenuItem {
                command: CommandId::new("plan"),
                label: label.to_owned(),
                shortcut: shortcut.map(|keys| ItemShortcut {
                    keys,
                    text: String::new(),
                }),
                mark: ItemMark::Radio(marked),
                availability: Availability::Available,
                obstacle: None,
            }),
            MenuEntry::Separator,
            MenuEntry::Platform(PlatformItem {
                action: PlatformAction::HideOthers,
                label: "Hide Others".to_owned(),
            }),
        ],
    }])
}

fn main() -> Result<(), Box<dyn Error>> {
    let Some(mut bar) = native_menu_bar() else {
        writeln!(
            io::stdout(),
            "skipped: this platform has no menu bar of its own"
        )?;
        return Ok(());
    };
    bar.install(vec![CommandId::new("plan")], Box::new(|_| {}));
    bar.show(&menus("Plan", Some("Primary+1"), Marked::No)?)?;
    bar.show(&menus("Plan & build", Some("Primary+1"), Marked::Yes)?)?;
    bar.show(&menus("Plan", None, Marked::Yes)?)?;
    writeln!(
        io::stdout(),
        "the menus changed in place and by their shape"
    )?;
    Ok(())
}

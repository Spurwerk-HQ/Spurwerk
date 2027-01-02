// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Comparisons of a few critical views with reference images.
//!
//! They run on Windows, whose software renderer is part of the system, with the bundled fonts and a
//! fixed scale. `UPDATE_SNAPSHOTS=1` writes new references, each of which a person looks at.

use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use spwk_ports_platform::api::Availability;
use spwk_ports_platform::api::CommandId;
use spwk_ports_platform::api::ItemMark;
use spwk_ports_platform::api::ItemShortcut;
use spwk_ports_platform::api::Marked;
use spwk_ports_platform::api::Menu;
use spwk_ports_platform::api::MenuEntry;
use spwk_ports_platform::api::MenuItem;
use spwk_testkit::api::draw_alone;

use crate::button::Button;
use crate::button::ButtonVariant;
use crate::card;
use crate::check_box::CheckBox;
use crate::dialog::ActionKind;
use crate::dialog::Dialog;
use crate::drop_down::DropDown;
use crate::menu_bar::MenuBar;
use crate::platform::Platform;
use crate::tabs::Tabs;
use crate::test_kit::harness;
use crate::text_field::FieldAccess;
use crate::text_field::TextField;
use crate::throttle::Throttle;
use crate::throttle::ThrottleNotice;
use crate::throttle::ThrottleNoticeKind;
use crate::throttle::ThrottleTexts;
use crate::throttle::driving::ThrottleControl;
use crate::throttle::driving::ThrottleDirection;
use crate::throttle::driving::ThrottleFunction;
use crate::throttle::driving::ThrottleState;

fn item(label: &'static str, shortcut: Option<&str>, mark: ItemMark) -> MenuItem {
    MenuItem {
        command: CommandId::new(label),
        label: label.to_owned(),
        shortcut: shortcut.map(|text| ItemShortcut {
            keys: "F5".parse().unwrap(),
            text: text.to_owned(),
        }),
        mark,
        availability: Availability::Available,
    }
}

#[test]
fn controls() {
    let mut harness = harness(Platform::Windows, (), |ui, kit, ()| {
        ui.horizontal(|ui| {
            Button::new("standard", "Standard").show(ui, kit);
            let primary = Button::new("primary", "Primary").variant(ButtonVariant::Primary);
            primary.show(ui, kit);
            let delete = Button::new("delete", "Delete").variant(ButtonVariant::Destructive);
            delete.show(ui, kit);
            ui.add_enabled_ui(false, |ui| {
                Button::new("disabled", "Unavailable").show(ui, kit);
            });
        });
        let tabs = ["Track", "Wiring", "Notes"];
        Tabs::new("tabs", "Views", &tabs).show(ui, kit, 1, |ui, _| {
            let name = TextField::new("name", "Name").hint("Shown on the plan");
            name.error(Some("The name is taken"))
                .show(ui, kit, "Siding");
            let read_only = TextField::new("id", "Number").access(FieldAccess::ReadOnly);
            read_only.show(ui, kit, "24611");
            let sides = ["24611 left", "24612 right"];
            DropDown::new("side", "Turnout", &sides).show(ui, kit, 0);
            CheckBox::new("grid", "Show grid").show(ui, kit, Marked::Yes);
        });
    });
    harness.set_size(eframe::egui::vec2(480.0, 480.0));
    for _ in 0..2 {
        harness.key_press(Key::Tab);
        harness.run();
    }
    draw_alone(|| harness.snapshot("controls"));
}

#[test]
fn throttle() {
    let texts = ThrottleTexts {
        name: "Locomotive 3",
        speed: "Speed",
        readout: "40 %",
        step: "Step 50 of 126",
        speed_value: "40 %, step 50 of 126",
        direction: "Direction",
        directions: ["Reverse", "Forward"],
        stop: "Stop",
        functions: "Functions",
        let_go: "Let go",
        let_go_hint: Some("Bring it to a stop first."),
        announcement: "",
    };
    let state = ThrottleState {
        control: ThrottleControl::Full,
        speed: 50,
        last_speed: 126,
        direction: Some(ThrottleDirection::Forward),
    };
    let functions: Vec<_> = (0..13)
        .map(|number| ThrottleFunction {
            label: format!("F{number}"),
            state: Some(if number == 0 { Marked::Yes } else { Marked::No }),
        })
        .collect();
    let mut harness = harness(Platform::Windows, (), move |ui, kit, ()| {
        let notice = ThrottleNotice {
            text: "Track power is off.",
            kind: ThrottleNoticeKind::Warning,
        };
        card::show_cards(ui, kit, 1, |ui, _| {
            let throttle = Throttle::new("throttle", texts, state, &functions);
            throttle.notice(Some(notice)).show(ui, kit);
        });
    });
    harness.set_size(eframe::egui::vec2(480.0, 600.0));
    harness.key_press(Key::Tab);
    harness.run();
    draw_alone(|| harness.snapshot("throttle"));
}

#[test]
fn menu() {
    let save = MenuItem {
        availability: Availability::Unavailable,
        ..item("Save", Some("Ctrl+S"), ItemMark::None)
    };
    let menus = [
        Menu {
            title: "File".to_owned(),
            entries: Vec::new(),
        },
        Menu {
            title: "View".to_owned(),
            entries: vec![
                MenuEntry::Item(item("Grid", Some("Ctrl+G"), ItemMark::Check(Marked::Yes))),
                MenuEntry::Item(item("Rulers", None, ItemMark::Check(Marked::No))),
                MenuEntry::Separator,
                MenuEntry::Item(item("Dark", None, ItemMark::Radio(Marked::Yes))),
                MenuEntry::Item(save),
            ],
        },
    ];
    let mut harness = harness(Platform::Windows, (), move |ui, kit, ()| {
        MenuBar::new("menu", "Menu bar", &menus).show(ui, kit);
    });
    for key in [Key::F10, Key::ArrowRight, Key::ArrowDown, Key::ArrowDown] {
        harness.key_press(key);
        harness.run();
    }
    draw_alone(|| harness.snapshot("menu"));
}

#[test]
fn dialog() {
    let mut harness = harness(Platform::Windows, (), |ui, kit, ()| {
        Button::new("behind", "Behind").show(ui, kit);
        Dialog::new("export", "Export the plan", "Cancel")
            .description("The file holds every sheet of the plan in its scale.")
            .action(ActionKind::Default, "Export", ())
            .show(ui, kit, |ui| {
                TextField::new("name", "File name").show(ui, kit, "Plan");
                DropDown::new("format", "Format", &["PDF", "SVG"]).show(ui, kit, 0);
            });
    });
    harness.set_size(eframe::egui::vec2(480.0, 480.0));
    harness.key_press(Key::Tab);
    harness.run();
    harness
        .get_by_role_and_label(eframe::egui::accesskit::Role::ComboBox, "Format")
        .click();
    harness.run();
    draw_alone(|| harness.snapshot("dialog"));
}

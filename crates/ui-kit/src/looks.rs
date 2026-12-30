// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Comparisons of a few critical views with reference images.
//!
//! They run on Windows, whose software renderer is part of the system, with the bundled fonts and a
//! fixed scale. `UPDATE_SNAPSHOTS=1` writes new references, each of which a person looks at.

use std::borrow::Cow;

use eframe::egui::Key;
use eframe::egui::accesskit::Role;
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
use crate::check_box::CheckBox;
use crate::check_box::CheckState;
use crate::dialog::ActionKind;
use crate::dialog::Dialog;
use crate::drop_down::DropDown;
use crate::field::LabelPlace;
use crate::menu_bar::MenuBar;
use crate::number_field::NumberField;
use crate::number_field::NumberMessages;
use crate::number_field::NumberText;
use crate::platform::Platform;
use crate::section::Section;
use crate::table::Column;
use crate::table::ColumnKind;
use crate::table::SortDirection;
use crate::table::Sorting;
use crate::table::Table;
use crate::table::TableRows;
use crate::tabs::Tabs;
use crate::test_kit::harness;
use crate::text_field::FieldAccess;
use crate::text_field::TextField;
use crate::toast::Toast;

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
        obstacle: None,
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
    harness.fit_contents();
    for _ in 0..2 {
        harness.key_press(Key::Tab);
        harness.run();
    }
    draw_alone(|| harness.snapshot("controls"));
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
        MenuBar::new("menu", "Menu bar", &menus, "Explain", "Close").show(ui, kit);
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
        .get_by_role_and_label(Role::ComboBox, "Format")
        .click();
    harness.run();
    draw_alone(|| harness.snapshot("dialog"));
}

#[test]
fn toast() {
    let text = "Parts list of the harbour branch.csv is exported.";
    let mut harness = harness(
        Platform::Windows,
        Toast::new(text.to_owned()),
        |ui, kit, toast| {
            let _shown = toast.show(ui, kit, "Close");
        },
    );
    draw_alone(|| harness.snapshot("toast"));
}

#[test]
fn table() {
    struct Rows;
    impl TableRows for Rows {
        fn count(&self) -> usize {
            40
        }
        fn id(&self, row: usize) -> u64 {
            u64::try_from(row).unwrap()
        }
        fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
            match column {
                0 => format!("Turnout {row} at the far end of the harbour siding").into(),
                _ => format!("{},5 mm", row * 17).into(),
            }
        }
        fn is_selected(&self, row: usize) -> bool {
            row == 2 || row == 3
        }
    }
    let column = |title, kind, share| Column { title, kind, share };
    let columns = [
        column("Name", ColumnKind::Text, 2.0),
        column("Length", ColumnKind::Number, 1.0),
    ];
    let mut harness = harness(Platform::Windows, (), move |ui, kit, ()| {
        let sorting = Sorting {
            column: 0,
            direction: SortDirection::Ascending,
            label: "Name, sorted",
        };
        let table = Table::new("table", "Objects", &columns, "Selected").sorting(sorting);
        let _request = table.show(ui, kit, &Rows, Some(3));
    });
    harness.key_press(Key::Tab);
    harness.run();
    harness.hover_at(harness.get_by_label("85,5 mm").rect().center());
    harness.run();
    draw_alone(|| harness.snapshot("table"));
}

#[test]
fn form() {
    #[derive(Debug)]
    struct Millimetres;
    impl NumberText for Millimetres {
        fn write(&self, value: f64) -> String {
            value.to_string()
        }
        fn read(&self, _typed: &str) -> Option<f64> {
            None
        }
        fn unit(&self) -> &'static str {
            "mm"
        }
    }
    let messages = NumberMessages {
        no_value: "Mixed",
        unreadable: "This is not a length.",
        out_of_range: "",
    };
    let mut harness = harness(Platform::Windows, (), move |ui, kit, ()| {
        Section::new("place", "Position").show(ui, kit, |ui| {
            for (label, value) in [
                ("Right", Some(125.5)),
                ("Up", None),
                ("Radius", Some(360.0)),
            ] {
                let field = NumberField::new(label, label, &Millimetres, messages);
                field.label_place(LabelPlace::Beside).show(ui, kit, value);
            }
            let layers = DropDown::new("layer", "Layer", &["Station"]);
            layers.label_place(LabelPlace::Beside).show(ui, kit, 0);
            CheckBox::new("locked", "Locked").show(ui, kit, CheckState::Mixed);
        });
    });
    harness.key_press(Key::Tab);
    harness.run();
    let field = harness.get_by_role_and_label(Role::SpinButton, "Right");
    field.type_text("abc");
    harness.run();
    harness.key_press(Key::Tab);
    harness.run();
    let left = harness
        .get_by_role_and_label(Role::ComboBox, "Layer")
        .rect()
        .left();
    for label in ["Right", "Up", "Radius"] {
        let start = harness
            .get_by_role_and_label(Role::SpinButton, label)
            .rect()
            .left();
        assert!(
            (start - left).abs() < 1.0,
            "{label}: {start}, Layer: {left}"
        );
    }
    draw_alone(|| harness.snapshot("form"));
}

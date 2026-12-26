// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The prices of the user: their list, the form for one of them, and importing a price list.

use std::sync::Arc;

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ImportedRecord;
use spwk_ports_interchange::api::ListImporterDescriptor;
use spwk_ports_interchange::api::Separator;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileLocation;
use spwk_prices::api::Amount;
use spwk_prices::api::Price;
use spwk_prices::api::PriceCommand;
use spwk_prices::api::PriceEntry;
use spwk_prices::api::PriceHistory;
use spwk_prices::api::PriceList;

use super::*;
use crate::browser::GuideTopic;
use crate::catalogue_desk::ImportFailure;
use crate::list_desk::ListPreview;
use crate::list_desk::ListPurpose;
use crate::list_desk::ListRequest;
use crate::project_desk::ProjectMessage;
use crate::project_desk::ProjectNotice;
use crate::project_desk::SaveProblem;

pub(super) const IMPORTER: ListImporterDescriptor = ListImporterDescriptor {
    component: ComponentDescriptor {
        id: ComponentId::new("import-csv"),
        name: MessageId::new("import-csv-name"),
        description: MessageId::new("import-csv-description"),
        extension_point: ExtensionPoint::Importer,
        origin: Origin::BuiltIn,
    },
    file: FileType {
        name: MessageId::new("file-type-csv"),
        extension: "csv",
        media_type: "text/csv",
    },
};

/// What the desk notes about a change of the prices.
pub(super) fn change(command: &PriceCommand) -> String {
    let keep = command.keep.iter().map(|entry| {
        let Price { amount, currency } = entry.price();
        format!("{} {} {amount} {currency}", entry.brand(), entry.number())
    });
    let keep: Vec<_> = keep.collect();
    format!(
        "remove {} prices, keep [{}]",
        command.remove.len(),
        keep.join(", ")
    )
}

fn prices(entries: &[(&str, &str)]) -> Arc<PriceList> {
    let entries = entries.iter().map(|(number, amount)| {
        let price = Price {
            amount: Amount::from_decimal(amount).unwrap(),
            currency: "EUR".parse().unwrap(),
        };
        PriceEntry::new("Example", number, price).unwrap()
    });
    Arc::new(PriceList::default().with(entries).unwrap())
}

/// A Catalogue with the articles S1 and S2, and a price for S1.
fn state() -> ProjectState {
    ProjectState {
        prices: prices(&[("S1", "2")]),
        ..imports::having(&[imports::set("Example track", "a")])
    }
}

pub(super) fn preview(
    purpose: ListPurpose,
    separator: Separator,
    lines: &[&[&str]],
) -> ProjectMessage {
    let records = lines.iter().enumerate().map(|(line, fields)| {
        let fields = fields.iter().map(|field| (*field).to_owned());
        ImportedRecord {
            line: line + 1,
            fields: fields.collect(),
        }
    });
    ProjectMessage::List(Arc::new(ListPreview {
        request: ListRequest {
            purpose,
            importer: IMPORTER.component.id,
            file: FileLocation::new("/shop/prices.csv".into()),
            separator: None,
        },
        list: ImportedList {
            separator,
            records: records.collect(),
            unreadable: Vec::new(),
        },
    }))
}

/// A row of every kind.
fn whole_list() -> ProjectMessage {
    let lines: [&[&str]; 5] = [
        &["Brand", "Number", "Price"],
        &["Example", "S1", "2.50"],
        &["Example", "S2", "3.00"],
        &["Example", "X9", "7.00"],
        &["Example", "", "1.00"],
    ];
    preview(ListPurpose::Prices, Separator::Semicolon, &lines)
}

fn open(language: &str, project: ProjectState, size: Vec2) -> Window {
    Start {
        project,
        preferences: in_language(language),
        size,
        ..Start::default()
    }
    .open()
}

impl Window {
    fn show_prices(&mut self) {
        let (menu, command) = (self.text("menu-file"), self.text("command-prices"));
        self.go_to_item(&menu, &command);
        self.press(Modifiers::NONE, Key::Enter);
        assert!(self.has_dialog());
    }

    /// Chooses the file `prices.csv` in the list of the prices.
    fn choose_list(&mut self) {
        let file = FileLocation::new("/shop/prices.csv".into());
        self.files
            .change(|content| content.answer = FileAnswer::Chosen(file));
        self.show_prices();
        self.enter_on("prices-import");
        self.harness.run();
        self.files.change(|content| {
            let question = content.questions.last().unwrap();
            assert_eq!(question.purpose.kind().unwrap().extensions, ["csv"]);
        });
    }
}

#[test]
fn the_keyboard_alone_imports_prices_after_a_preview() {
    let mut window = open("en-GB", state(), smallest(1.0));
    window.choose_list();
    let read = "read Prices in prices.csv with None";
    assert_eq!(window.files.requests(), [read]);
    window.tell(whole_list());
    assert!(window.shows("Say which columns hold the number"));
    assert!(!window.shows("Take over"));

    window.enter("Currency", "eur");
    for text in [
        "2 prices are taken over.",
        "1 of them replaces a price that you have.",
        "The Catalogue does not know the article of 1 row.",
        "1 row cannot be read",
        "Replaces EUR\u{a0}2.00",
        "Number missing (line 5)",
    ] {
        assert!(window.shows(text), "{text}");
    }
    window.tab_to("Also keep unknown articles");
    window.press(Modifiers::NONE, Key::Space);
    window.tab_to("Take over 3 prices");
    window.press(Modifiers::NONE, Key::Enter);
    let requests = window.files.requests();
    let [_, change] = requests.as_slice() else {
        panic!("{requests:?}");
    };
    let kept = "[Example X9 7.00 EUR, Example S2 3.00 EUR, Example S1 2.50 EUR]";
    assert_eq!(*change, format!("remove 3 prices, keep {kept}"));
    assert!(window.shows("These prices are yours."));
}

#[test]
fn what_was_recognised_can_be_corrected() {
    let mut window = open("en-GB", state(), Vec2::new(1100.0, 700.0));
    window.choose_list();
    window.tell(preview(
        ListPurpose::Prices,
        Separator::Comma,
        &[&["S1;2,50"], &["S2;3,00"]],
    ));
    window.pick_text("Columns are separated by", "Semicolon");
    let read = "read Prices in prices.csv with Some(Semicolon)";
    assert_eq!(
        window.files.requests().last().map(String::as_str),
        Some(read)
    );
    let lines: [&[&str]; 2] = [&["S1", "x", "1.234"], &["S2", "y", "3.000"]];
    window.tell(preview(ListPurpose::Prices, Separator::Semicolon, &lines));
    window.pick_text("Brand", "The same for all");
    window.enter("Brand of all articles", "Example");
    window.pick_text("Number", "1: S1");
    window.pick_text("Price", "3: 1.234");
    window.pick_text("Decimal sign", "Comma, as in 12,50");
    window.enter("Currency", "EUR");
    assert!(window.shows("EUR\u{a0}1234.00") || window.shows("EUR\u{a0}1,234.00"));
    window.pick_text("Decimal sign", "Point, as in 12.50");
    assert!(window.shows("EUR\u{a0}1.234"));
}

#[test]
fn a_list_that_comes_too_late_leaves_the_open_dialog() {
    let mut window = open("en-GB", state(), smallest(1.0));
    window.show_prices();
    window.tell(whole_list());
    assert!(window.shows("These prices are yours."));
}

#[test]
fn a_price_is_changed_removed_and_brought_back() {
    let mut project = state();
    project.price_history = PriceHistory {
        undo: true,
        redo: true,
    };
    let mut window = open("en-GB", project, smallest(1.0));
    window.show_prices();
    window.enter_on("prices-change");
    assert!(window.shows("Price of Example S1"));
    window.enter("Price of one piece", "abc");
    assert!(window.shows("This is no price."));
    window.enter("Price of one piece", "2.75");
    let kept = "remove 1 prices, keep [Example S1 2.75 EUR]";
    assert_eq!(window.files.requests(), [kept]);
    window.enter_on("prices-remove");
    window.enter_on("prices-undo");
    window.enter_on("prices-redo");
    let requests = window.files.requests();
    let expected = [
        "remove 1 prices, keep []",
        "undo in the prices",
        "redo in the prices",
    ];
    assert_eq!(
        requests.get(1..),
        Some(expected.map(str::to_owned).as_slice())
    );
}

#[test]
fn a_part_gets_its_price_in_the_list_of_the_parts() {
    let mut window = parts::open("de-DE", parts::mixed_track());
    assert!(window.shows("Für diese Teile ist kein Preis bekannt."));
    window
        .harness
        .get_by_role_and_label(Role::GridCell, "G1")
        .click();
    window.harness.run();
    window.press(Modifiers::NONE, Key::Enter);
    assert!(window.shows("Preis von Example G1"));
    window.enter("Preis für ein Stück", "2,5");
    assert!(window.has_dialog());
    window.enter("Währung", "EUR");
    let kept = "remove 1 prices, keep [Example G1 2.50 EUR]";
    assert_eq!(window.files.requests(), [kept]);
    assert!(!window.has_dialog());

    window
        .files
        .change(|content| content.state.prices = prices(&[("G1", "2.5")]));
    window.harness.run();
    let cells = window.cells();
    let row = ["2", "Gleis G1", "G1", "Example", ""].map(str::to_owned);
    let row = [
        &row[..],
        &["2,50\u{a0}EUR".to_owned(), "5,00\u{a0}EUR".to_owned()],
    ]
    .concat();
    assert!(
        cells.windows(row.len()).any(|cells| cells == row),
        "{cells:?}"
    );
    assert!(window.shows("Summe: 5,00\u{a0}EUR"));
    assert!(window.shows("In der Summe fehlen"));
}

#[test]
fn problems_with_prices_are_told_with_help() {
    let notices = [
        (
            ProjectNotice::ListNotImported(
                ListPurpose::Prices,
                "a.csv".to_owned(),
                ImportFailure::OtherKind,
            ),
            "a.csv is no table that Spurwerk can read.",
            GuideTopic::Prices,
        ),
        (
            ProjectNotice::PricesNotSaved(SaveProblem::NoSpace),
            "There is no space left on the disk.",
            GuideTopic::Prices,
        ),
        (
            ProjectNotice::PricesUnread,
            "Spurwerk cannot read the file with your prices.",
            GuideTopic::Data,
        ),
    ];
    for (notice, text, topic) in notices {
        let mut window = open("en-GB", ProjectState::default(), smallest(1.0));
        window.tell(notice);
        assert!(window.shows(text), "{text}");
        window.press(Modifiers::NONE, Key::F1);
        assert_eq!(*window.opened.borrow(), [help::guide(topic, "en-GB")]);
    }
}

#[cfg(windows)]
#[test]
fn the_dialogs_about_prices_look_as_agreed() {
    let mut window = open("de-DE", state(), Vec2::new(1100.0, 700.0));
    window.show_prices();
    draw_alone(|| window.harness.snapshot("prices"));
    window.enter_on("prices-change");
    draw_alone(|| window.harness.snapshot("price-form"));
    window.enter_on("dialog-cancel");
    window.press(Modifiers::NONE, Key::Escape);
    window.choose_list();
    window.tell(whole_list());
    window.enter("Währung", "EUR");
    draw_alone(|| window.harness.snapshot("price-import"));
}

#[cfg(windows)]
#[test]
fn the_import_of_prices_looks_as_agreed_in_the_smallest_window() {
    let mut window = open("de-DE", state(), smallest(1.0));
    window.choose_list();
    window.tell(whole_list());
    draw_alone(|| window.harness.snapshot("price-import-small"));
}

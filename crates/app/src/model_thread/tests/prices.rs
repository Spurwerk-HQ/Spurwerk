// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Reading price lists and keeping the prices of the user.

use spwk_catalogue::api::PublishedSet;
use spwk_ports_component::api::ComponentId;
use spwk_ports_interchange::api::Separator;
use spwk_prices::api::Amount;
use spwk_prices::api::Price;
use spwk_prices::api::PriceCommand;
use spwk_prices::api::PriceEntry;
use spwk_prices::api::PriceHistory;
use spwk_shared_kernel::api::ArticleKey;
use spwk_store_catalogue::api::write_published;
use spwk_testkit::api::sample_published_parts;
use spwk_ui::api::ExportJob;
use spwk_ui::api::ImportFailure;
use spwk_ui::api::ListPurpose;
use spwk_ui::api::ListRequest;

use super::catalogue::save_with_piece;
use super::*;

const LIST: &str = "Brand;Number;Price\nExample;G230;2,50\n";

/// Runs `test` with a desk that keeps the prices in `prices`.
fn with_prices(prices: &TestFolder, test: impl FnOnce(&mut ModelThread)) {
    let folders = Folders {
        prices: Some(prices.location("")),
        ..Folders::default()
    };
    with_folders(folders, test);
}

fn keep(number: &str, amount: &str) -> ProjectRequest {
    let price = Price {
        amount: Amount::from_decimal(amount).unwrap(),
        currency: "EUR".parse().unwrap(),
    };
    ProjectRequest::ChangePrices(PriceCommand {
        keep: vec![PriceEntry::new("Example", number, price).unwrap()],
        ..PriceCommand::default()
    })
}

fn amount(state: &ProjectState) -> Option<String> {
    let price = state.prices.price("Example", "G230");
    price.map(|price| price.amount.to_string())
}

fn request(file: FileLocation, separator: Option<Separator>) -> ListRequest {
    ListRequest {
        purpose: ListPurpose::Prices,
        importer: ComponentId::new("import-csv"),
        file,
        separator,
    }
}

#[test]
fn a_list_is_read_as_the_user_wants_and_changes_nothing() {
    let (folder, prices) = (TestFolder::new(), TestFolder::new());
    let file = folder.location("prices.csv");
    fs::write(file.as_path(), LIST).unwrap();
    with_prices(&prices, |desk| {
        for (separator, columns) in [(None, 3), (Some(Separator::Comma), 1)] {
            let request = request(file.clone(), separator);
            let state = ask(desk, ProjectRequest::ReadList(request.clone()));
            assert_eq!(amount(&state), None);
            let Some(ProjectMessage::List(preview)) = desk.take_message() else {
                panic!("the list is not read");
            };
            assert_eq!(preview.request, request);
            assert_eq!(preview.list.records[0].fields.len(), columns);
        }
        let missing = request(folder.location("missing.csv"), None);
        ask(desk, ProjectRequest::ReadList(missing));
        let notice = ProjectNotice::ListNotImported(
            ListPurpose::Prices,
            "missing.csv".to_owned(),
            ImportFailure::Missing,
        );
        assert_eq!(desk.take_message(), Some(notice.into()));
    });
}

#[test]
fn prices_serve_every_project_and_can_be_taken_back() {
    let prices = TestFolder::new();
    with_prices(&prices, |desk| {
        ask(desk, keep("G230", "2"));
        let state = ask(desk, keep("G230", "2.5"));
        assert_eq!(amount(&state).as_deref(), Some("2.50"));
        assert_eq!(state.changes, Changes::None);
        let state = ask(desk, ProjectRequest::UndoPrices);
        assert_eq!(amount(&state).as_deref(), Some("2.00"));
        let both = PriceHistory {
            undo: true,
            redo: true,
        };
        assert_eq!(state.price_history, both);
        let state = ask(desk, ProjectRequest::RedoPrices);
        assert_eq!(amount(&state).as_deref(), Some("2.50"));
        let state = ask(desk, ProjectRequest::New);
        assert_eq!(amount(&state).as_deref(), Some("2.50"));
    });
    with_prices(&prices, |desk| {
        assert_eq!(amount(&settled(desk)).as_deref(), Some("2.50"));
        let remove = PriceCommand {
            remove: vec![ArticleKey::new("Example", "G230")],
            ..PriceCommand::default()
        };
        let state = ask(desk, ProjectRequest::ChangePrices(remove));
        assert_eq!(amount(&state), None);
        assert_eq!(desk.take_message(), None);
    });
}

#[test]
fn damaged_prices_are_told_and_kept_beside_the_new_ones() {
    let prices = TestFolder::new();
    fs::write(prices.location("prices.json").as_path(), "{").unwrap();
    with_prices(&prices, |desk| {
        settled(desk);
        let notice = ProjectNotice::PricesUnread;
        assert_eq!(desk.take_message(), Some(notice.into()));
        let state = ask(desk, keep("G230", "2"));
        assert_eq!(amount(&state).as_deref(), Some("2.00"));
    });
    let kept = prices.location("prices.unused.json");
    assert_eq!(fs::read(kept.as_path()).unwrap(), b"{");
}

#[test]
fn prices_of_a_newer_version_are_told_and_stay_as_they_are() {
    const NEWER: &str = r#"{"format":"org.spurwerk.prices","schemaVersion":99,"prices":[]}"#;
    let prices = TestFolder::new();
    let file = prices.location("prices.json");
    fs::write(file.as_path(), NEWER).unwrap();
    with_prices(&prices, |desk| {
        settled(desk);
        assert_eq!(
            desk.take_message(),
            Some(ProjectNotice::PricesUnread.into())
        );
        let state = ask(desk, keep("G230", "2"));
        assert_eq!(amount(&state), None);
        let notice = ProjectNotice::PricesNotSaved(SaveProblem::NotWritten);
        assert_eq!(desk.take_message(), Some(notice.into()));
    });
    assert_eq!(fs::read_to_string(file.as_path()).unwrap(), NEWER);
}

#[test]
fn a_change_without_a_place_for_it_is_told() {
    with_desk(|desk| {
        let state = ask(desk, keep("G230", "2"));
        assert_eq!(amount(&state), None);
        let notice = ProjectNotice::PricesNotSaved(SaveProblem::NoFolder);
        assert_eq!(desk.take_message(), Some(notice.into()));
    });
}

#[test]
fn an_exported_parts_list_carries_the_prices() {
    let [folder, prices, shipped] = std::array::from_fn(|_| TestFolder::new());
    let mut parts = sample_published_parts();
    parts.articles.truncate(1);
    let name = parts.articles[0].number().unwrap().clone();
    let set = PublishedSet::new(parts).unwrap();
    fs::write(
        shipped.location("example.json").as_path(),
        write_published(&set).unwrap(),
    )
    .unwrap();
    let folders = Folders {
        prices: Some(prices.location("")),
        shipped: Some(shipped.location("")),
        ..Folders::default()
    };
    let file = folder.location("Parts.csv");
    with_folders(folders, |desk| {
        ask(desk, keep(&name.number, "2.5"));
        save_with_piece(desk, &folder.location("Layout.spwk"));
        let job = ExportJob::Project {
            exporter: ComponentId::new("export-parts-csv"),
            language: "en-GB".to_owned(),
            listed: Arc::default(),
        };
        ask(desk, ProjectRequest::Export(file.clone(), job));
    });
    let written = fs::read_to_string(file.as_path()).unwrap();
    assert!(written.contains(",2.50,"), "{written}");
}

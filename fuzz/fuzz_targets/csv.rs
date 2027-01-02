// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Imports prices and parts from a CSV file that anyone could have written.

#![no_main]

use std::iter;

use libfuzzer_sys::fuzz_target;
use spwk_catalogue::api::Catalogue;
use spwk_import_csv::api::CsvImporter;
use spwk_list_import::api::Brand;
use spwk_list_import::api::KnownArticles;
use spwk_list_import::api::PartsImport;
use spwk_list_import::api::PartsReading;
use spwk_list_import::api::PriceImport;
use spwk_list_import::api::PriceReading;
use spwk_list_import::api::UnknownArticles;
use spwk_ports_interchange::api::ListImporter;
use spwk_ports_interchange::api::Separator;
use spwk_prices::api::DecimalSign;
use spwk_prices::api::PriceEditor;
use spwk_prices::api::PriceList;
use spwk_project::api::Project;

fuzz_target!(|file: &[u8]| {
    let known = KnownArticles::of(&Catalogue::default(), &Project::default());
    for separator in iter::once(None).chain(Separator::ALL.map(Some)) {
        let Ok(list) = CsvImporter.read(file, separator) else {
            continue;
        };
        let recognised = PartsReading::recognised(&list);
        let plain = PartsReading {
            brand: Brand::Same("Example".to_owned()),
            number: Some(0),
            quantity: Some(1),
            name: Some(2),
        };
        for reading in [recognised, plain] {
            let import = PartsImport::new(&list, &reading, &known);
            assert!(import.parts().len() <= import.rows().len());
        }
        let mut reading = PriceReading::recognised(&list);
        reading.currency = "EUR".parse().ok();
        reading.unknown = UnknownArticles::Kept;
        for decimal_sign in DecimalSign::ALL {
            reading.decimal_sign = decimal_sign;
            let import = PriceImport::new(&list, &reading, &known, &PriceList::default());
            let command = import.command().clone();
            let count = command.keep.len();
            let mut editor = PriceEditor::default();
            if editor.execute(command).is_ok() {
                assert_eq!(editor.prices().entries().len(), count);
            }
        }
    }
});

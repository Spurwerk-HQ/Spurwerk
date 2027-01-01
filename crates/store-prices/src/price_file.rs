// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The file with the prices behind the storage port.

use serde::Deserialize;
use serde::Serialize;
use spwk_ports_storage::api::Access;
use spwk_ports_storage::api::Opened;
use spwk_ports_storage::api::ReadError;
use spwk_ports_storage::api::Storage;
use spwk_ports_storage::api::WriteError;
use spwk_prices::api::Amount;
use spwk_prices::api::Price;
use spwk_prices::api::PriceEntry;
use spwk_prices::api::PriceList;

const FORMAT: &str = "org.spurwerk.prices";
/// The version of what the file holds.
pub const SCHEMA_VERSION: u32 = 1;
/// Room for the largest list, in which JSON writes each quotation mark as two characters.
pub(crate) const SIZE_LIMIT: u64 = 64 << 20;

/// What tells the kind and version of a file.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Head {
    format: String,
    schema_version: u32,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Content {
    format: String,
    schema_version: u32,
    prices: Vec<Entry>,
}

/// The price of one article; the amount is text, so that no reader rounds it.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    brand: String,
    number: String,
    amount: String,
    currency: String,
}

impl From<&PriceEntry> for Entry {
    fn from(entry: &PriceEntry) -> Self {
        let Price { amount, currency } = entry.price();
        Self {
            brand: entry.brand().to_owned(),
            number: entry.number().to_owned(),
            amount: amount.to_string(),
            currency: currency.to_string(),
        }
    }
}

impl Entry {
    fn price(&self) -> Option<PriceEntry> {
        let price = Price {
            amount: Amount::from_decimal(&self.amount)?,
            currency: self.currency.parse().ok()?,
        };
        PriceEntry::new(&self.brand, &self.number, price).ok()
    }
}

/// Reads and writes the file.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PriceFile;

impl Storage for PriceFile {
    type Scope = PriceList;

    fn size_limit(&self) -> u64 {
        SIZE_LIMIT
    }

    fn read(&mut self, file: &[u8]) -> Result<Opened<PriceList>, ReadError> {
        if file.len() as u64 > SIZE_LIMIT {
            return Err(ReadError::TooLarge);
        }
        let head: Head = serde_json::from_slice(file).or(Err(ReadError::NotThisKind))?;
        if head.format != FORMAT || head.schema_version == 0 {
            return Err(ReadError::NotThisKind);
        }
        if head.schema_version > SCHEMA_VERSION {
            return Err(ReadError::Newer);
        }
        let content: Content = serde_json::from_slice(file)
            .or(Err(ReadError::Refused("it does not match the schema")))?;
        let entries: Option<Vec<_>> = content.prices.iter().map(Entry::price).collect();
        let entries = entries.ok_or(ReadError::Refused("a price is wrong"))?;
        let count = entries.len();
        let scope = PriceList::default().with(entries);
        let scope = scope.or(Err(ReadError::TooLarge))?;
        if scope.entries().len() != count {
            return Err(ReadError::Refused("an article has two prices"));
        }
        Ok(Opened {
            scope,
            access: Access::Editable,
        })
    }

    fn write(&mut self, scope: &PriceList) -> Result<Vec<u8>, WriteError> {
        let content = Content {
            format: FORMAT.to_owned(),
            schema_version: SCHEMA_VERSION,
            prices: scope.entries().map(Entry::from).collect(),
        };
        let json = serde_json::to_vec(&content).or(Err(WriteError::Unwritable))?;
        if json.len() as u64 > SIZE_LIMIT {
            return Err(WriteError::TooLarge);
        }
        Ok(json)
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::check_storage;

    use super::*;

    fn list(entries: &[(&str, &str)]) -> PriceList {
        let entries = entries.iter().map(|(number, amount)| {
            let price = Price {
                amount: Amount::from_decimal(amount).unwrap(),
                currency: "EUR".parse().unwrap(),
            };
            PriceEntry::new("Example", number, price).unwrap()
        });
        PriceList::default().with(entries).unwrap()
    }

    #[test]
    fn it_keeps_the_rules_of_the_port() {
        let scopes = [list(&[]), list(&[("G1", "3.95"), ("Ü \"2\"", "0.0125")])];
        assert_eq!(check_storage(|| PriceFile, &scopes), Ok(()));
    }

    #[test]
    fn the_largest_list_can_be_written() {
        let length = |entries| PriceFile.write(&list(entries)).unwrap().len();
        let others = length(&[]);
        // Everything but its names, and the comma between two prices.
        let entry = length(&[("1", "999999.9999")]) - others - "Example1".len() + 1;
        let escaped = length(&[("\"\\", "1")]) - length(&[("ab", "1")]);
        assert_eq!(escaped, 2);
        let largest = others + PriceList::MOST_PRICES * entry + 2 * PriceList::MOST_TEXT;
        assert!(largest as u64 <= SIZE_LIMIT, "{largest}");
    }

    #[test]
    fn a_file_has_a_limit_of_bytes() {
        let mut file = PriceFile.write(&list(&[("G1", "3.95")])).unwrap();
        file.resize(usize::try_from(SIZE_LIMIT).unwrap(), b' ');
        assert!(PriceFile.read(&file).is_ok());
        file.push(b' ');
        assert_eq!(PriceFile.read(&file), Err(ReadError::TooLarge));
    }

    #[test]
    fn a_file_of_another_kind_or_version_is_told_apart() {
        let json = PriceFile.write(&list(&[("G1", "3.95")])).unwrap();
        let json = String::from_utf8(json).unwrap();
        let read = |from: &str, to: &str| PriceFile.read(json.replace(from, to).as_bytes()).err();
        assert_eq!(read(FORMAT, "org.example"), Some(ReadError::NotThisKind));
        assert_eq!(read("Version\":1", "Version\":2"), Some(ReadError::Newer));
        let wrong = Some(ReadError::Refused("a price is wrong"));
        assert_eq!(read("3.95", "3,95"), wrong);
        assert_eq!(read("EUR", "EURO"), wrong);
        let entry = json.split_once('[').unwrap().1.strip_suffix("]}").unwrap();
        let twice = Some(ReadError::Refused("an article has two prices"));
        assert_eq!(read(entry, &format!("{entry},{entry}")), twice);
    }
}

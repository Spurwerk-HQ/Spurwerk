// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importer behind its port.

use spwk_ports_component::api::ComponentDescriptor;
use spwk_ports_component::api::ComponentId;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_component::api::Origin;
use spwk_ports_interchange::api::FileType;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ListImporter;
use spwk_ports_interchange::api::ListImporterDescriptor;
use spwk_ports_interchange::api::Separator;
use spwk_shared_kernel::api::MessageId;

use crate::file_text;
use crate::records::Records;
use crate::records::Unreadable;
use crate::separator;

const SIZE_LIMIT: u64 = 16 << 20;
const MOST_RECORDS: usize = 200_000;
/// The most fields of all records, which take far more memory than their separators in the file.
const MOST_FIELDS: usize = 4_000_000;
/// A file with more unreadable records is no list.
const MOST_UNREADABLE: usize = 1000;

/// Reads CSV files.
#[derive(Clone, Copy, Debug, Default)]
pub struct CsvImporter;

impl ListImporter for CsvImporter {
    fn descriptor(&self) -> ListImporterDescriptor {
        ListImporterDescriptor {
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
        }
    }

    fn size_limit(&self) -> u64 {
        SIZE_LIMIT
    }

    fn read(&self, file: &[u8], separator: Option<Separator>) -> Result<ImportedList, ImportError> {
        if file.len() as u64 > SIZE_LIMIT {
            return Err(ImportError::TooLarge);
        }
        let text = file_text::text(file).ok_or(ImportError::OtherKind)?;
        let named = separator::directive(&text);
        let (text, first_line) = named.map_or((&*text, 1), |(_, rest)| (rest, 2));
        let separator = separator
            .or(named.map(|(separator, _)| separator))
            .unwrap_or_else(|| separator::recognised(text));
        list(text, separator, first_line, MOST_FIELDS)
    }
}

/// Reads the records of `text`, which begins on `first_line`, with `most_fields` at most.
fn list(
    text: &str,
    separator: Separator,
    first_line: usize,
    most_fields: usize,
) -> Result<ImportedList, ImportError> {
    let mut list = ImportedList {
        separator,
        records: Vec::new(),
        unreadable: Vec::new(),
    };
    let mut fields = 0;
    for record in Records::new(text, separator::sign(separator), first_line) {
        match record {
            Ok(record) => {
                fields += record.fields.len();
                list.records.push(record);
            }
            Err(Unreadable(line)) => list.unreadable.push(line),
        }
        if list.records.len() > MOST_RECORDS || fields > most_fields {
            return Err(ImportError::TooLarge);
        }
        if list.unreadable.len() > MOST_UNREADABLE {
            return Err(ImportError::Damaged);
        }
    }
    if list.records.is_empty() {
        return Err(ImportError::OtherKind);
    }
    Ok(list)
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::ListSample;
    use spwk_testkit::api::check_list_importer;

    use super::*;

    #[test]
    fn the_contract_holds() {
        let samples = [
            ListSample {
                file: b"Marke;Nummer;Preis\r\nExample;G1;3,95\r\n\r\nExample;\"G2\"x;4\r\nExample;G3;5",
                separator: Separator::Semicolon,
                records: &[
                    &["Marke", "Nummer", "Preis"],
                    &["Example", "G1", "3,95"],
                    &["Example", "G3", "5"],
                ],
                unreadable: &[4],
            },
            ListSample {
                file: b"sep=,\nG1,\"3,95\"\n",
                separator: Separator::Comma,
                records: &[&["G1", "3,95"]],
                unreadable: &[],
            },
        ];
        assert_eq!(check_list_importer(&CsvImporter, &samples), Ok(()));
    }

    #[test]
    fn what_is_no_list_is_refused() {
        let read = |file: &[u8]| CsvImporter.read(file, None).err();
        assert_eq!(read(b"\r\n \r\n"), Some(ImportError::OtherKind));
        assert_eq!(read(b"PK\0"), Some(ImportError::OtherKind));
    }

    #[test]
    fn a_list_has_limits() {
        let read = |file: &[u8]| CsvImporter.read(file, None).err();
        let records = |count: usize| read("a\n".repeat(count).as_bytes());
        assert_eq!(records(MOST_RECORDS), None);
        assert_eq!(records(MOST_RECORDS + 1), Some(ImportError::TooLarge));
        let broken = |count: usize| read(format!("a\n{}", "\"a\"b\n".repeat(count)).as_bytes());
        assert_eq!(broken(MOST_UNREADABLE), None);
        assert_eq!(broken(MOST_UNREADABLE + 1), Some(ImportError::Damaged));
        let longer = vec![b' '; usize::try_from(SIZE_LIMIT + 1).unwrap()];
        assert_eq!(read(&longer), Some(ImportError::TooLarge));
    }

    #[test]
    fn a_list_has_a_limit_of_fields() {
        // Records that hold nothing do not count.
        let text = "a;;\n;;;\nb;;c\n";
        let read = |fields: usize| list(text, Separator::Semicolon, 1, fields).map(drop);
        assert_eq!(read(6), Ok(()));
        assert_eq!(read(5), Err(ImportError::TooLarge));
    }
}

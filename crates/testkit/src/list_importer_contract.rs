// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every importer of lists keeps.

use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ListImporter;
use spwk_ports_interchange::api::Separator;
use spwk_shared_kernel::api::is_plain_line;

use crate::contract::Violation;
use crate::contract::expect;
use crate::exporter_contract::check_extension;

/// A file and what an importer has to make of it.
#[derive(Clone, Copy, Debug)]
pub struct ListSample<'a> {
    /// The bytes of the file.
    pub file: &'a [u8],
    /// The separator that has to be recognised.
    pub separator: Separator,
    /// The fields of the records.
    pub records: &'a [&'a [&'a str]],
    /// The lines on which records begin that cannot be read.
    pub unreadable: &'a [usize],
}

/// Checks the rules of the port for lists with files of the format.
///
/// # Errors
///
/// Returns the first rule that the importer breaks.
pub fn check_list_importer(
    importer: &dyn ListImporter,
    samples: &[ListSample<'_>],
) -> Result<(), Violation> {
    let descriptor = importer.descriptor();
    expect(
        "an importer says that it is one",
        &descriptor.component.extension_point,
        &ExtensionPoint::Importer,
    )?;
    check_extension(descriptor.file)?;
    expect(
        "an empty file is refused",
        &importer.read(&[], None).err(),
        &Some(ImportError::OtherKind),
    )?;
    let limit = usize::try_from(importer.size_limit()).unwrap_or(usize::MAX);
    for sample in samples {
        let read = importer.read(sample.file, None);
        expect(
            "the same file gives the same records",
            &importer.read(sample.file, None),
            &read,
        )?;
        let Ok(read) = read else {
            return expect("a file of the format is read", &read.err(), &None);
        };
        let mut fields = read.records.iter().flat_map(|record| &record.fields);
        expect(
            "a field is one line that disguises nothing",
            &fields.all(|field| is_plain_line(field, usize::MAX)),
            &true,
        )?;
        expect(
            "the separator is recognised",
            &read.separator,
            &sample.separator,
        )?;
        let records = read.records.iter();
        let records: Vec<Vec<_>> = records
            .map(|record| record.fields.iter().map(String::as_str).collect())
            .collect();
        expect("every record is read", &(records == sample.records), &true)?;
        expect(
            "every record that cannot be read is told",
            &read.unreadable.as_slice(),
            &sample.unreadable,
        )?;
        let mut lines: Vec<_> = read.records.iter().map(|record| record.line).collect();
        lines.extend(&read.unreadable);
        lines.sort_unstable();
        let has_order = lines.windows(2).all(|pair| pair.first() < pair.last());
        expect("no two records begin on one line", &has_order, &true)?;
        for separator in Separator::ALL {
            let read = importer.read(sample.file, Some(separator));
            let used = read.as_ref().map(|list| list.separator);
            expect("the user's separator counts", &used, &Ok(separator))?;
        }
        let is_within = sample.file.len() <= limit;
        expect("a file is within the limit", &is_within, &true)?;
    }
    Ok(())
}

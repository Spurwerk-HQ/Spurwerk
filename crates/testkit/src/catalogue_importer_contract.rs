// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every importer of articles keeps.

use std::collections::BTreeSet;

use spwk_catalogue::api::Origin;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::ImportError;

use crate::contract::Violation;
use crate::contract::expect;
use crate::exporter_contract::check_extension;

/// A file and what an importer has to make of it.
#[derive(Clone, Copy, Debug)]
pub struct ImportSample<'a> {
    /// The bytes of the file.
    pub file: &'a [u8],
    /// The number of articles in it.
    pub articles: usize,
    /// The lines on which entries begin that cannot be imported.
    pub skipped: &'a [usize],
}

/// Checks the rules of the import port with files of the format.
///
/// # Errors
///
/// Returns the first rule that the importer breaks.
pub fn check_catalogue_importer(
    importer: &dyn CatalogueImporter,
    samples: &[ImportSample<'_>],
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
        &importer.read(&[]).err(),
        &Some(ImportError::OtherKind),
    )?;
    for sample in samples {
        let read = importer.read(sample.file);
        expect(
            "the same file gives the same articles",
            &importer.read(sample.file),
            &read,
        )?;
        let Ok(read) = read else {
            return expect("a file of the format is read", &read.err(), &None);
        };
        let ids: BTreeSet<_> = read.articles.iter().map(|article| article.id).collect();
        expect("each ID is given once", &ids.len(), &read.articles.len())?;
        expect(
            "every article of the file is found",
            &read.articles.len(),
            &sample.articles,
        )?;
        let skipped: Vec<_> = read.skipped.iter().map(|entry| entry.line).collect();
        expect(
            "every entry that is left out is told",
            &skipped.as_slice(),
            &sample.skipped,
        )?;
        let is_foreign = |origin: &Origin| matches!(origin, Origin::ThirdParty(_));
        let are_foreign = read
            .articles
            .iter()
            .all(|article| is_foreign(&article.origin));
        expect(
            "articles name the program they come from",
            &are_foreign,
            &true,
        )?;
    }
    Ok(())
}

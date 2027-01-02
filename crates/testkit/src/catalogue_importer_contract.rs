// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every importer of articles keeps.

use spwk_catalogue::api::Article;
use spwk_catalogue::api::Origin;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_interchange::api::CatalogueImporter;
use spwk_ports_interchange::api::ImportError;
use spwk_shared_kernel::api::is_storable_text;

use crate::contract::Violation;
use crate::contract::expect;
use crate::exporter_contract::check_extension;

/// What the files of the samples are called.
const FILE_NAME: &str = "sample file";

/// A file and what an importer has to make of it.
#[derive(Clone, Copy, Debug)]
pub struct ImportSample<'a> {
    /// The bytes of the file.
    pub file: &'a [u8],
    /// The number of articles in it.
    pub articles: usize,
    /// The lines on which entries begin that cannot be imported; `None` for each one in a file
    /// without lines.
    pub skipped: &'a [Option<usize>],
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
    expect(
        "an importer reads a type of file",
        &descriptor.files.is_empty(),
        &false,
    )?;
    for file in descriptor.files {
        check_extension(*file)?;
    }
    expect(
        "an empty file is refused",
        &importer.read(&[], FILE_NAME).err(),
        &Some(ImportError::OtherKind),
    )?;
    for sample in samples {
        let read = importer.read(sample.file, FILE_NAME);
        expect(
            "the same file gives the same articles",
            &importer.read(sample.file, FILE_NAME),
            &read,
        )?;
        let Ok(read) = read else {
            return expect("a file of the format is read", &read.err(), &None);
        };
        expect(
            "every article of the file is found",
            &read.set.articles().len(),
            &sample.articles,
        )?;
        let skipped: Vec<_> = read.skipped.iter().map(|entry| entry.line).collect();
        expect(
            "every entry that is left out is told",
            &skipped.as_slice(),
            &sample.skipped,
        )?;
        let origin = Origin::ThirdParty(read.set.source().clone());
        let mut articles = read.set.articles();
        expect(
            "articles name the file they come from",
            &articles.all(|article| article.origin == origin),
            &true,
        )?;
        let mut articles = read.set.articles();
        expect(
            "a Project can store the texts of every article",
            &articles.all(|article| texts(article).all(is_storable_text)),
            &true,
        )?;
        let limit = usize::try_from(importer.size_limit());
        expect(
            "a file of the format is within the limit",
            &limit.is_ok_and(|limit| sample.file.len() <= limit),
            &true,
        )?;
    }
    Ok(())
}

/// What an article calls itself, its numbers and its positions.
fn texts(article: &Article) -> impl Iterator<Item = &str> {
    let numbers = article.numbers.iter();
    let numbers = numbers.flat_map(|number| [&*number.brand, &*number.number]);
    let positions = article.track.geometry.positions().iter();
    let names = article.names.values().map(|name| &**name);
    names
        .chain(numbers)
        .chain(positions.map(|position| &*position.name))
}

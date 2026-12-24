// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The importers of lists that this build holds.

use spwk_import_csv::api::CsvImporter;
use spwk_ports_interchange::api::ImportedList;
use spwk_ports_interchange::api::ListImporter;
use spwk_ports_interchange::api::ListImporterDescriptor;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileService;
use spwk_ui::api::ListRequest;

use crate::file_problem::FileProblem;

/// The importers in the order in which the user sees them.
#[derive(Debug)]
pub(crate) struct ListImporters(Vec<Box<dyn ListImporter>>);

impl ListImporters {
    /// Every importer of this build.
    pub(crate) fn built_in() -> Self {
        Self(vec![Box::new(CsvImporter)])
    }

    /// What the importers say about themselves.
    pub(crate) fn descriptors(&self) -> Vec<ListImporterDescriptor> {
        self.0.iter().map(|one| one.descriptor()).collect()
    }

    /// Reads the list that `request` names.
    pub(crate) fn read(
        &self,
        files: &dyn FileService,
        request: &ListRequest,
    ) -> Result<ImportedList, FileProblem> {
        let mut all = self.0.iter();
        let importer = all.find(|one| one.descriptor().component.id == request.importer);
        let importer = importer.ok_or(FileProblem::NoComponent(request.importer.as_str()))?;
        let limit = ByteLimit::new(importer.size_limit());
        let content = files.read(&request.file, limit)?;
        Ok(importer.read(&content, request.separator)?)
    }
}

#[cfg(test)]
mod tests {
    use spwk_catalogue::api::Catalogue;
    use spwk_export_lists::api::PartsCsv;
    use spwk_list_import::api::KnownArticles;
    use spwk_list_import::api::PartOutcome;
    use spwk_list_import::api::PartProblem;
    use spwk_list_import::api::PartsImport;
    use spwk_list_import::api::PartsReading;
    use spwk_ports_interchange::api::ExportSource;
    use spwk_ports_interchange::api::Exporter as _;
    use spwk_prices::api::PriceList;
    use spwk_project::api::ListedParts;
    use spwk_testkit::api::sample_articles;

    use super::*;

    #[test]
    fn an_exported_parts_list_is_read_back_with_the_same_articles_and_quantities() {
        let (project, catalogue) = (sample_articles(3), Catalogue::default());
        let parts = project.parts(&catalogue, |_| true);
        let expected = parts.iter().filter_map(|part| {
            let (brand, number) = part.kind.brand().zip(part.kind.number())?;
            Some((brand, number, part.quantity))
        });
        let expected: Vec<_> = expected.collect();
        assert!(expected.len() > 1, "{expected:?}");
        for language in ["en-GB", "de-DE"] {
            let source = ExportSource {
                project: &project,
                catalogue: &catalogue,
                prices: &PriceList::default(),
                listed: &ListedParts::default(),
                language,
            };
            let file = PartsCsv.export(source).unwrap();
            let list = CsvImporter.read(&file, None).unwrap();
            let reading = PartsReading::recognised(&list);
            assert!(reading.is_complete());
            let known = KnownArticles::of(&catalogue, &project);
            let import = PartsImport::new(&list, &reading, &known);
            let read = import.parts().iter();
            let read = read.map(|part| (&*part.brand, &*part.number, part.quantity));
            assert_eq!(read.collect::<Vec<_>>(), expected);
            let nameless = PartOutcome::Unreadable(PartProblem::Brand);
            let mut rows = import.rows().iter();
            assert!(rows.all(|row| [PartOutcome::Known, nameless].contains(&row.outcome)));
        }
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every exporter keeps.

use spwk_catalogue::api::Catalogue;
use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_interchange::api::ExportSource;
use spwk_ports_interchange::api::Exporter;
use spwk_ports_interchange::api::FileType;
use spwk_prices::api::PriceList;
use spwk_project::api::ListedParts;
use spwk_project::api::Project;

use crate::contract::Violation;
use crate::contract::expect;

const LANGUAGES: [&str; 2] = ["en-GB", "de-DE"];

/// Checks the rules of the export port with `projects` that the format can hold.
///
/// # Errors
///
/// Returns the first rule that the exporter breaks.
pub fn check_exporter(exporter: &dyn Exporter, projects: &[Project]) -> Result<(), Violation> {
    let descriptor = exporter.descriptor();
    expect(
        "an exporter says that it is one",
        &descriptor.component.extension_point,
        &ExtensionPoint::Exporter,
    )?;
    check_extension(descriptor.file)?;
    let catalogue = &Catalogue::default();
    let prices = &PriceList::default();
    let listed = &ListedParts::default();
    for project in projects {
        for language in LANGUAGES {
            let source = ExportSource {
                project,
                catalogue,
                prices,
                listed,
                language,
            };
            let file = exporter.export(source);
            let is_written = file.as_ref().is_ok_and(|content| !content.is_empty());
            expect("every Project is written", &is_written, &true)?;
            expect(
                "the same Project gives the same file",
                &exporter.export(source),
                &file,
            )?;
        }
    }
    Ok(())
}

/// Checks the extension of the files that an exporter writes.
pub(crate) fn check_extension(file: FileType) -> Result<(), Violation> {
    let extension = file.extension;
    let is_plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
    let is_extension = !extension.is_empty() && extension.chars().all(is_plain);
    expect(
        "the extension has only small letters and digits",
        &is_extension,
        &true,
    )
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use spwk_ports_component::api::ComponentDescriptor;
    use spwk_ports_component::api::ComponentId;
    use spwk_ports_component::api::Origin;
    use spwk_ports_interchange::api::ExportError;
    use spwk_ports_interchange::api::ExportedContent;
    use spwk_ports_interchange::api::ExporterDescriptor;
    use spwk_shared_kernel::api::MessageId;

    use super::*;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Fault {
        None,
        IsOfAnotherKind,
        HasADot,
        WritesNothing,
        Changes,
    }

    #[derive(Debug)]
    struct Faulty {
        fault: Fault,
        calls: Cell<u8>,
    }

    impl Exporter for Faulty {
        fn descriptor(&self) -> ExporterDescriptor {
            let id = MessageId::new("dialog-close");
            let is_exporter = self.fault != Fault::IsOfAnotherKind;
            ExporterDescriptor {
                losses: &[],
                formulas: None,
                component: ComponentDescriptor {
                    id: ComponentId::new("faulty"),
                    name: id,
                    description: id,
                    extension_point: if is_exporter {
                        ExtensionPoint::Exporter
                    } else {
                        ExtensionPoint::Storage
                    },
                    origin: Origin::BuiltIn,
                },
                content: ExportedContent::PartsList,
                file: FileType {
                    name: id,
                    extension: if self.fault == Fault::HasADot {
                        ".txt"
                    } else {
                        "txt"
                    },
                    media_type: "text/plain",
                },
            }
        }

        fn export(&self, _source: ExportSource<'_>) -> Result<Vec<u8>, ExportError> {
            self.calls.set(self.calls.get() + 1);
            Ok(match self.fault {
                Fault::WritesNothing => Vec::new(),
                Fault::Changes => vec![self.calls.get()],
                Fault::None | Fault::IsOfAnotherKind | Fault::HasADot => vec![1],
            })
        }
    }

    #[test]
    fn a_sound_exporter_passes_and_each_fault_is_told() {
        for (fault, expected) in [
            (Fault::None, Ok(())),
            (
                Fault::IsOfAnotherKind,
                Err("an exporter says that it is one"),
            ),
            (
                Fault::HasADot,
                Err("the extension has only small letters and digits"),
            ),
            (Fault::WritesNothing, Err("every Project is written")),
            (Fault::Changes, Err("the same Project gives the same file")),
        ] {
            let calls = Cell::new(0);
            let verdict = check_exporter(&Faulty { fault, calls }, &[Project::default()]);
            let verdict = verdict.map_err(|violation| violation.rule);
            assert_eq!(verdict, expected, "{fault:?}");
        }
    }
}

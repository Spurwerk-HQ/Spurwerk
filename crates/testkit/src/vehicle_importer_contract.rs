// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every importer of vehicles keeps.

use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::VehicleImporter;

use crate::contract::Violation;
use crate::contract::expect;
use crate::exporter_contract::check_extension;

/// A file with vehicles and what an importer has to make of it.
#[derive(Clone, Copy, Debug)]
pub struct VehicleSample<'a> {
    /// The bytes of the file.
    pub file: &'a [u8],
    /// The number of vehicles in it.
    pub vehicles: usize,
    /// The lines with something that the user has to know.
    pub problems: &'a [usize],
}

/// Checks the rules of the port for vehicles with files of the format.
///
/// # Errors
///
/// Returns the first rule that the importer breaks.
pub fn check_vehicle_importer(
    importer: &dyn VehicleImporter,
    samples: &[VehicleSample<'_>],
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
        &importer.read(&[]).err(),
        &Some(ImportError::OtherKind),
    )?;
    let limit = usize::try_from(importer.size_limit()).unwrap_or(usize::MAX);
    for sample in samples {
        let read = importer.read(sample.file);
        expect(
            "the same file gives the same vehicles",
            &importer.read(sample.file),
            &read,
        )?;
        let Ok(read) = read else {
            return expect("a file of the format is read", &read.err(), &None);
        };
        expect(
            "every vehicle of the file is found",
            &read.vehicles.len(),
            &sample.vehicles,
        )?;
        let lines = read.problems.iter().filter_map(|problem| problem.line);
        expect(
            "every problem is told with its line",
            &lines.collect::<Vec<_>>().as_slice(),
            &sample.problems,
        )?;
        expect(
            "a file of the format is within the limit",
            &(sample.file.len() <= limit),
            &true,
        )?;
    }
    Ok(())
}

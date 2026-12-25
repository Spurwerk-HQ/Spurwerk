// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rules that every importer of layouts keeps.

use std::collections::BTreeSet;

use spwk_ports_component::api::ExtensionPoint;
use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::LayoutImporter;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_track::api::NewDrawing;
use spwk_track::api::is_height;

use crate::contract::Violation;
use crate::contract::expect;
use crate::exporter_contract::check_extension;

/// A layout file and what an importer has to make of it.
#[derive(Clone, Copy, Debug)]
pub struct LayoutSample<'a> {
    /// The bytes of the file.
    pub file: &'a [u8],
    /// The number of pieces of track in it.
    pub pieces: usize,
    /// The number of joints in it.
    pub joints: usize,
    /// The number of drawings, texts and notes in it.
    pub drawings: usize,
    /// The lines with something that the user has to know.
    pub problems: &'a [usize],
}

/// Checks the rules of the port for layouts with files of the format.
///
/// # Errors
///
/// Returns the first rule that the importer breaks.
pub fn check_layout_importer(
    importer: &dyn LayoutImporter,
    samples: &[LayoutSample<'_>],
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
    for sample in samples {
        let read = importer.read(sample.file);
        expect(
            "the same file gives the same layout",
            &importer.read(sample.file),
            &read,
        )?;
        let Ok(layout) = read else {
            return expect("a file of the format is read", &read.err(), &None);
        };
        check_layout(&layout, sample)?;
        let limit = usize::try_from(importer.size_limit());
        expect(
            "a file of the format is within the limit",
            &limit.is_ok_and(|limit| sample.file.len() <= limit),
            &true,
        )?;
    }
    Ok(())
}

fn check_layout(layout: &ImportedLayout, sample: &LayoutSample<'_>) -> Result<(), Violation> {
    expect(
        "every piece of the file is found",
        &layout.pieces.len(),
        &sample.pieces,
    )?;
    expect(
        "every joint of the file is kept",
        &layout.joints.len(),
        &sample.joints,
    )?;
    expect(
        "every drawing, text and note of the file is found",
        &layout.drawings.len(),
        &sample.drawings,
    )?;
    let lines: Vec<_> = layout
        .problems
        .iter()
        .filter_map(|problem| problem.line)
        .collect();
    expect(
        "every problem is told with its line",
        &lines.as_slice(),
        &sample.problems,
    )?;
    let mut pieces = layout.pieces.iter();
    expect(
        "every piece lies on a layer that is there",
        &pieces.all(|piece| piece.layer < layout.layers.len()),
        &true,
    )?;
    let mut pieces = layout.pieces.iter();
    expect(
        "every height makes sense and belongs to an end that is there",
        &pieces.all(|piece| {
            let ends = piece.shape.ends().len();
            let mut heights = piece.heights.iter();
            heights.all(|(end, height)| *end < ends && is_height(*height))
        }),
        &true,
    )?;
    let mut drawings = layout.drawings.iter();
    expect(
        "every drawing makes sense and lies on a layer that is there",
        &drawings.all(|drawing| {
            let NewDrawing { shape, look } = &drawing.drawing;
            drawing.layer < layout.layers.len() && shape.is_valid() && look.is_valid()
        }),
        &true,
    )?;
    let mut kinds = layout.problems.iter().map(|problem| &problem.kind);
    expect(
        "a document is told without its folders",
        &kinds.any(|kind| {
            matches!(kind, LayoutProblemKind::MissingDocument(name) if name.contains(['/', '\\']))
        }),
        &false,
    )?;
    let mut ends = BTreeSet::new();
    let mut joined = layout.joints.iter().flat_map(|joint| joint.ends);
    expect(
        "an end belongs to one joint and to a piece",
        &joined.all(|end| {
            let piece = layout.pieces.get(end.piece);
            piece.is_some_and(|piece| end.end < piece.shape.ends().len()) && ends.insert(end)
        }),
        &true,
    )
}

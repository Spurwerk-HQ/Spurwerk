// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Writes the track of a Project.

use std::collections::BTreeMap;

use glam::DVec2;
use spwk_catalogue::api::Catalogue;
use spwk_catalogue::api::EndpointIndex;
use spwk_geometry::api::Bounds;
use spwk_geometry::api::GeometryError;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_track::api::Cover;
use spwk_track::api::EndpointRef;
use spwk_track::api::Heights;
use spwk_track::api::Piece;
use spwk_track::api::Support;

use crate::file::Endpoint;
use crate::file::File;
use crate::file::Layout;
use crate::file::LayoutAttributes;
use crate::file::PartAttributes;
use crate::file::PartKind;
use crate::file::Section;
use crate::file::Units;
use crate::frame;
use crate::frame::Frame;
use crate::omrif_importer::VERSION;
use crate::section;
use crate::write_part;
use crate::write_part::Net;
use crate::write_part::Traits;

/// The least size of a layout that the format knows.
const LEAST_SIZE: f64 = 1.0;

/// The file for `project`. Pieces without a known shape are left out.
pub(crate) fn file(project: &Project, catalogue: &Catalogue) -> Result<File, GeometryError> {
    let bounds = bounds(project).unwrap_or_else(|| Bounds::at(DVec2::ZERO));
    let size = bounds.size().max(DVec2::splat(LEAST_SIZE));
    let mut writer = Writer {
        project,
        catalogue,
        frame: Frame::around(bounds),
        heights: project.track().heights(),
        numbers: BTreeMap::new(),
        next_end: 0,
        layout: Layout {
            attributes: LayoutAttributes {
                units: Units::Mm,
                length: frame::rounded(size.x),
                width: frame::rounded(size.y),
            },
            connections: Vec::new(),
            endpoints: Vec::new(),
            parts: Vec::new(),
            sections: Vec::new(),
        },
    };
    let sections = section::sections(project.track());
    let mut lengths: BTreeMap<u64, Length> = BTreeMap::new();
    for (number, piece) in (1..).zip(project.track().pieces()) {
        let section = sections.get(&piece.id).copied();
        let length = writer.piece(number, piece, section)?;
        if let Some(section) = section {
            let whole = lengths.entry(section).or_insert(Length::ZERO);
            *whole = *whole + length;
        }
    }
    writer.connect();
    let sections = lengths.into_iter().map(|(id, length)| Section {
        id,
        name: id.to_string(),
        length: frame::rounded(length.millimetres()),
    });
    writer.layout.sections = sections.collect();
    Ok(File {
        version: Some(VERSION.to_owned()),
        layout: writer.layout,
    })
}

struct Writer<'a> {
    project: &'a Project,
    catalogue: &'a Catalogue,
    frame: Frame,
    heights: Heights,
    /// The numbers of the endpoints in the file.
    numbers: BTreeMap<EndpointRef, u64>,
    next_end: u64,
    layout: Layout,
}

impl Writer<'_> {
    /// Writes a piece and returns the length of its track.
    fn piece(
        &mut self,
        number: u64,
        piece: &Piece,
        section: Option<u64>,
    ) -> Result<Length, GeometryError> {
        let Some(shape) = &piece.geometry else {
            return Ok(Length::ZERO);
        };
        let geometry = shape.placed(piece.placement);
        let net = Net::new(&geometry);
        let mut heights = Vec::with_capacity(net.ends.len());
        let mut ids = Vec::with_capacity(net.ends.len());
        for (index, pose) in net.ends.iter().enumerate() {
            let end = EndpointRef {
                piece: piece.id,
                index: EndpointIndex(index),
            };
            let height = self.heights.at(end);
            self.layout.endpoints.push(Endpoint {
                id: self.next_end,
                coord: self.frame.coordinates(pose.position, height),
                direction: frame::direction(*pose),
            });
            heights.push(height);
            ids.push(self.next_end);
            self.numbers.insert(end, self.next_end);
            self.next_end += 1;
        }
        let article = piece.source.article();
        let article = article.and_then(|id| self.project.whole_article(id, self.catalogue));
        let track = article.map(|article| &article.track);
        let traits = Traits {
            attributes: attributes(number, piece, self.project),
            measures: track.map(|track| &track.measures),
            gauge: track
                .map(|track| track.gauge)
                .or(self.project.settings().gauge()),
            section,
            heights,
        };
        let part = write_part::part(&net, ids, traits, self.frame)?;
        self.layout.parts.push(part);
        Ok(write_part::length(&geometry.curves()))
    }

    fn connect(&mut self) {
        for joint in self.project.track().connections() {
            let ends = joint.ends().map(|end| self.numbers.get(&end).copied());
            if let [Some(one), Some(other)] = ends {
                self.layout.connections.push([one, other]);
            }
        }
    }
}
/// The rectangle around the track.
fn bounds(project: &Project) -> Option<Bounds> {
    let pieces = project.track().pieces();
    let bounds = pieces.filter_map(|piece| {
        let geometry = piece.geometry.as_ref()?.placed(piece.placement);
        let ends = geometry.endpoints().iter().map(|end| end.position);
        let ends = Bounds::around(ends);
        let track = geometry.bounds();
        ends.into_iter().chain(track).reduce(Bounds::union)
    });
    bounds.reduce(Bounds::union)
}

fn attributes(id: u64, piece: &Piece, project: &Project) -> PartAttributes {
    PartAttributes {
        id,
        kind: PartKind::default(),
        bridge: piece.bed.support == Support::Bridge,
        hidden: piece.bed.cover == Cover::Hidden,
        label: label(piece, project),
    }
}

/// The brand and the number of the article, or what the program calls it that the piece is from.
fn label(piece: &Piece, project: &Project) -> Option<String> {
    let article = piece.source.article().and_then(|id| project.article(id));
    let number = article.and_then(|article| article.number());
    let number = number.map(|number| format!("{} {}", number.brand, number.number));
    let title = || piece.imported_as.as_ref().map(|label| label.title());
    let label = number.or_else(title)?;
    let label = label.trim();
    (!label.is_empty()).then(|| label.to_owned())
}

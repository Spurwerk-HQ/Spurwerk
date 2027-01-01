// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A layout file from its first line to its last.

use std::collections::BTreeMap;
use std::collections::BTreeSet;

use spwk_ports_interchange::api::ImportError;
use spwk_ports_interchange::api::ImportedDrawing;
use spwk_ports_interchange::api::ImportedLayer;
use spwk_ports_interchange::api::ImportedLayout;
use spwk_ports_interchange::api::ImportedPiece;
use spwk_ports_interchange::api::ImportedVehicle;
use spwk_ports_interchange::api::ImportedVehicles;
use spwk_ports_interchange::api::LayoutProblem;
use spwk_ports_interchange::api::LayoutProblemKind;
use spwk_ports_interchange::api::LeftOut;
use spwk_ports_interchange::api::Places;
use spwk_ports_interchange::api::drawn_size;
use spwk_track::api::NewDrawing;

use super::car::CarRecord;
use super::drawing;
use super::drawing::DrawingRecord;
use super::joints;
use super::layer_line;
use super::layer_line::LayerLine;
use super::note::NoteRecord;
use super::record::Record;
use super::record::Records;
use super::track_object;
use super::track_object::TrackObject;
use crate::format_version::FormatVersion;
use crate::format_version::shown;
use crate::scales;

/// The keyword of the version.
const VERSION: &str = "VERSION";
/// The keywords with which a layout without a version begins.
const BEGINNINGS: [&str; 5] = ["TITLE1", "TITLE2", "SCALE", "MAPSCALE", "ROOMSIZE"];
/// The most objects of a file.
const MOST_OBJECTS: usize = 500_000;
/// The most curves that the paths of all turnouts name, since a path may repeat them.
const MOST_STEPS: usize = 2_000_000;
/// What stands between the two lines of the title.
const BETWEEN_TITLES: &str = " \u{2013} ";

/// What the file said up to a line.
#[derive(Debug, Default)]
struct Reader {
    titles: Vec<String>,
    scale: String,
    layers: BTreeMap<u32, ImportedLayer>,
    tracks: Vec<TrackObject>,
    drawings: Vec<Drawn>,
    vehicles: Vec<ImportedVehicle>,
    problems: Vec<LayoutProblem>,
    left_out: BTreeMap<LeftOut, usize>,
    steps: usize,
    /// What there is to draw, as [`drawn_size`] counts it.
    drawn: usize,
}

/// A drawing, a text or a note.
#[derive(Debug)]
struct Drawn {
    line: usize,
    /// The number of its layer in the file.
    layer: u32,
    drawing: NewDrawing,
}

/// Reads the text of a layout file.
///
/// # Errors
///
/// The error says that the text is no layout, has an unknown version or is too large.
pub(crate) fn read(text: &str) -> Result<ImportedLayout, ImportError> {
    let mut records = Records::new(text);
    let first = records.next().ok_or(ImportError::OtherKind)?;
    let version = if first.keyword == VERSION {
        version(&first)?
    } else if BEGINNINGS.contains(&first.keyword) {
        records = Records::new(text);
        FormatVersion::OLDEST
    } else {
        return Err(ImportError::OtherKind);
    };
    records.set_version(version);
    let mut reader = Reader::default();
    let mut is_closed = false;
    for (record, count) in records.zip(0..) {
        if record.is_end() {
            is_closed = true;
            break;
        }
        if count == MOST_OBJECTS {
            return Err(ImportError::TooLarge);
        }
        reader.add(&record)?;
    }
    reader.finish(is_closed)
}

fn version(record: &Record<'_>) -> Result<FormatVersion, ImportError> {
    let mut head = record.head;
    let version = head.word().ok_or(ImportError::OtherKind)?;
    let number = version.parse().ok();
    number
        .and_then(FormatVersion::new)
        .ok_or_else(|| ImportError::OtherVersion(shown(version)))
}

impl Reader {
    fn add(&mut self, record: &Record<'_>) -> Result<(), ImportError> {
        match record.keyword {
            "TITLE1" | "TITLE2" => {
                let title = record.head.rest();
                self.titles
                    .extend((!title.is_empty()).then(|| title.to_owned()));
            }
            "SCALE" => record.head.rest().clone_into(&mut self.scale),
            "MAPSCALE" | "MANAGENOTES" => self.leave_out(LeftOut::View),
            "ROOMSIZE" => self.leave_out(LeftOut::Room),
            "LAYERGROUP" => self.leave_out(LeftOut::LayerSettings),
            "LAYERS" if !record.version.describes_layers() => {
                self.leave_out(LeftOut::LayerSettings);
            }
            "LAYERS" => match LayerLine::read(record.head, record.version) {
                Some(LayerLine::Layer(number, layer, left_out)) => {
                    self.layers.insert(number, layer);
                    for what in left_out {
                        self.leave_out(what);
                    }
                }
                Some(LayerLine::Setting) => self.leave_out(LeftOut::LayerSettings),
                None => self.tell(record.line, LayoutProblemKind::Damaged),
            },
            keyword if track_object::KEYWORDS.contains(&keyword) => self.add_track(record)?,
            keyword if drawing::KEYWORDS.contains(&keyword) => self.add_drawing(record)?,
            "NOTE" => self.add_note(record)?,
            "CAR" => self.add_vehicle(record),
            "BLOCK" | "CONTROL" | "SENSOR" | "SIGNAL" | "SWITCHMOTOR" => {
                self.leave_out(LeftOut::Controls);
            }
            keyword => self.tell(record.line, LayoutProblemKind::UnknownKind(shown(keyword))),
        }
        Ok(())
    }

    fn add_track(&mut self, record: &Record<'_>) -> Result<(), ImportError> {
        let Some(track) = TrackObject::read(record) else {
            self.tell(record.line, LayoutProblemKind::Damaged);
            return Ok(());
        };
        self.steps += track.steps;
        if self.steps > MOST_STEPS {
            return Err(ImportError::TooLarge);
        }
        for what in &track.left_out {
            self.leave_out(*what);
        }
        if track.has_broken_ways {
            self.tell(track.line, LayoutProblemKind::BrokenWays);
        }
        self.tracks.push(track);
        Ok(())
    }

    fn add_drawing(&mut self, record: &Record<'_>) -> Result<(), ImportError> {
        let Some(read) = DrawingRecord::read(record) else {
            self.tell(record.line, LayoutProblemKind::Damaged);
            return Ok(());
        };
        if read.is_damaged {
            self.tell(record.line, LayoutProblemKind::Damaged);
        }
        for what in read.left_out {
            self.leave_out(what);
        }
        for drawing in read.drawings {
            self.draw(record.line, read.layer, drawing)?;
        }
        Ok(())
    }

    fn add_note(&mut self, record: &Record<'_>) -> Result<(), ImportError> {
        let Some(note) = NoteRecord::read(record) else {
            self.tell(record.line, LayoutProblemKind::Damaged);
            return Ok(());
        };
        if let Some(name) = note.document {
            self.tell(record.line, LayoutProblemKind::MissingDocument(name));
        }
        if let Some(shape) = note.shape {
            self.draw(record.line, note.layer, shape.into())?;
        }
        Ok(())
    }

    fn add_vehicle(&mut self, record: &Record<'_>) {
        if self.vehicles.len() == ImportedVehicles::MOST_VEHICLES {
            return self.leave_out(LeftOut::MoreVehicles);
        }
        let Some(car) = CarRecord::read(record) else {
            return self.tell(record.line, LayoutProblemKind::Damaged);
        };
        if car.has_values {
            self.leave_out(LeftOut::VehicleValues);
        }
        self.vehicles.push(car.vehicle);
    }

    fn draw(&mut self, line: usize, layer: u32, drawing: NewDrawing) -> Result<(), ImportError> {
        self.drawn += drawn_size(&drawing.shape);
        if self.drawn > ImportedLayout::MOST_DRAWN {
            return Err(ImportError::TooLarge);
        }
        self.drawings.push(Drawn {
            line,
            layer,
            drawing,
        });
        Ok(())
    }

    fn leave_out(&mut self, what: LeftOut) {
        *self.left_out.entry(what).or_default() += 1;
    }

    fn tell(&mut self, line: usize, kind: LayoutProblemKind) {
        self.problems.push(LayoutProblem {
            line: Some(line),
            kind,
        });
    }

    fn finish(self, is_closed: bool) -> Result<ImportedLayout, ImportError> {
        let Self {
            titles,
            scale: scale_name,
            mut layers,
            tracks,
            drawings,
            vehicles,
            mut problems,
            left_out,
            steps: _,
            drawn: _,
        } = self;
        let scale = scales::scale(&scale_name);
        let of_file = [
            (!is_closed).then_some(LayoutProblemKind::CutOff),
            scale
                .is_none()
                .then(|| LayoutProblemKind::UnknownScale(shown(&scale_name))),
        ];
        let of_file = of_file.into_iter().flatten();
        problems.extend(of_file.map(|kind| LayoutProblem { line: None, kind }));
        let (joints, of_joints) = joints::joints(&tracks);
        problems.extend(of_joints);
        problems.sort_by_key(|problem| problem.line);

        let used = tracks.iter().map(|track| track.layer);
        let used = used.chain(drawings.iter().map(|drawn| drawn.layer));
        let used: BTreeSet<_> = used.collect();
        for number in used {
            layers.entry(number).or_insert_with(layer_line::undescribed);
        }
        if layers.len() > ImportedLayout::MOST_LAYERS {
            return Err(ImportError::TooLarge);
        }
        let places: BTreeMap<_, _> = layers.keys().copied().zip(0..).collect();
        let place = |layer| places.get(&layer).copied().unwrap_or_default();
        let pieces = tracks.into_iter().map(|track| ImportedPiece {
            line: track.line,
            label: track.label,
            suggestion: None,
            scale: track.scale,
            shape: track.shape,
            layer: place(track.layer),
            heights: track.heights,
            bed: track.bed,
        });
        let drawings = drawings.into_iter().map(|drawn| ImportedDrawing {
            line: drawn.line,
            layer: place(drawn.layer),
            drawing: drawn.drawing,
        });
        Ok(ImportedLayout {
            title: titles.join(BETWEEN_TITLES),
            scale: scale.map(|(scale, _)| scale),
            gauge: scale.map(|(_, gauge)| gauge),
            pieces: pieces.collect(),
            drawings: drawings.collect(),
            vehicles,
            layers: layers.into_values().collect(),
            joints,
            problems,
            left_out,
            places: Places::Lines,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_drawings_of_a_file_have_a_limit_of_curves() {
        let read = |left: usize| {
            let text = "VERSION 12 5.3.0\nDRAW 1 0 0 0 0 0 0 0 0\n\tF3 0 0.0 3\n\
                \t\t0 0\n\t\t1 0\n\t\t0 1\n\tL3 0 0.0 0 0 0 1 0 0\n\tEND$SEGS\n";
            let mut records = Records::new(text);
            let version = version(&records.next().unwrap()).unwrap();
            records.set_version(version);
            let mut reader = Reader {
                drawn: ImportedLayout::MOST_DRAWN - left,
                ..Reader::default()
            };
            let read = reader.add(&records.next().unwrap());
            read.map(|()| reader.drawings.len())
        };
        // The triangle counts four and the line one.
        assert_eq!(read(5), Ok(1));
        assert_eq!(read(4), Err(ImportError::TooLarge));
    }
}

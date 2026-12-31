// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The drawing objects of the part `track`.

use std::sync::Arc;

use serde::Deserialize;
use serde::Serialize;
use spwk_catalogue::api::EndpointIndex;
use spwk_format_article::api::CurveValue;
use spwk_format_article::api::Invalid;
use spwk_format_article::api::List;
use spwk_format_article::api::Millimetres;
use spwk_format_article::api::Point;
use spwk_format_article::api::PoseValue;
use spwk_format_article::api::Text;
use spwk_format_article::api::point;
use spwk_format_article::api::vector;
use spwk_format_article::deserialize_tagged;
use spwk_geometry::api::Curve;
use spwk_shared_kernel::api::ContentHash;
use spwk_shared_kernel::api::WebAddress;
use spwk_track::api::Alternative;
use spwk_track::api::Anchor;
use spwk_track::api::AnchorPlace;
use spwk_track::api::Dimension;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingPath;
use spwk_track::api::DrawingShape;
use spwk_track::api::Frame;
use spwk_track::api::Group;
use spwk_track::api::Label;
use spwk_track::api::Marker;
use spwk_track::api::NewDrawing;
use spwk_track::api::Note;
use spwk_track::api::NoteFile;

use crate::parts::drawing_look::LookValue;
use crate::parts::id::Id;
use crate::parts::imported::ImportedValue;
use crate::parts::purpose::PurposeValue;

/// A drawing object, which explains the plan and is no track.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DrawingValue {
    /// The ID, which no layer, piece or other drawing object has.
    pub(crate) id: Id,
    /// The layer that the object lies on.
    layer: Id,
    /// Whether the object is locked.
    locked: bool,
    /// What it shows and where.
    shape: ShapeValue,
    /// How it looks; without it, it looks as usual.
    #[serde(default, skip_serializing_if = "LookValue::is_usual")]
    look: LookValue,
    /// What it stands for; without it, it only explains the plan.
    #[serde(default, skip_serializing_if = "PurposeValue::is_sketch")]
    purpose: PurposeValue,
}

/// A figure of a group.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FigureValue {
    /// What it shows and where: anything but a note, a marker or a group. The points of a dimension
    /// line follow no track.
    shape: ShapeValue,
    /// How it looks; without it, it looks as usual.
    #[serde(default, skip_serializing_if = "LookValue::is_usual")]
    look: LookValue,
    /// What it stands for; without it, it only explains the plan.
    #[serde(default, skip_serializing_if = "PurposeValue::is_sketch")]
    purpose: PurposeValue,
}

/// What a drawing object shows.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum ShapeValue {
    /// A line.
    Line {
        /// The two ends, which lie apart.
        ends_mm: [Point; 2],
    },
    /// A line that gives the distance of two points.
    Dimension {
        /// The points, which lie apart.
        ends_mm: [Point; 2],
        /// The place on the track that each point follows; `null` for one that follows none.
        #[serde(default, skip_serializing_if = "follows_nothing")]
        anchors: [Option<AnchorValue>; 2],
        /// How far the line runs to the left of the points, seen from the first to the second.
        offset_mm: Millimetres,
        /// The font size of the figures, above 0.
        text_size_mm: Millimetres,
    },
    /// A rectangle.
    Rectangle {
        /// The centre, looking along the width.
        centre: PoseValue,
        /// The width and the height, both above 0.
        size_mm: [Millimetres; 2],
    },
    /// An ellipse, which is a circle if it is as wide as it is high.
    Ellipse {
        /// The centre, looking along the width.
        centre: PoseValue,
        /// The width and the height, both above 0.
        size_mm: [Millimetres; 2],
    },
    /// A line of straight and curved parts, or the area within it.
    Path {
        /// The parts in their order, at least one. The end of one lies at the start of the next.
        curves: List<CurveValue, { DrawingPath::MOST_CURVES }>,
    },
    /// Text on the plan.
    Text {
        /// The start of the first line on its baseline, looking along the line.
        start: PoseValue,
        /// The font size, above 0.
        text_size_mm: Millimetres,
        /// The text, which is not blank. A line feed begins another line.
        text: Text,
    },
    /// A note.
    Note {
        /// The point that the note is about.
        at_mm: Point,
        /// The text, which may be empty.
        text: Text,
        /// The address of a web page, which starts with `https://` or `http://`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        link: Option<Text>,
        /// The files that belong to the note, at most 100.
        #[serde(default, skip_serializing_if = "List::is_empty")]
        files: List<FileValue, { Note::MOST_FILES }>,
    },
    /// The place of an object, such as a building, that an imported layout only names.
    Marker {
        /// The place.
        at_mm: Point,
        /// What the file of the other program says about the object.
        imported_as: ImportedValue,
    },
    /// Several figures that are one object, such as the outline of a building.
    Group {
        /// The figures, the lowest first, at least one and at most 10,000.
        figures: List<FigureValue, { Group::MOST_FIGURES }>,
        /// What the file of another program says about the object that it was imported as.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        imported_as: Option<ImportedValue>,
    },
}

deserialize_tagged! {
    ShapeValue by kind {
        ends_mm: [Point; 2],
        anchors: [Option<AnchorValue>; 2],
        offset_mm: Millimetres,
        text_size_mm: Millimetres,
        centre: PoseValue,
        size_mm: [Millimetres; 2],
        curves: List<CurveValue, { DrawingPath::MOST_CURVES }>,
        start: PoseValue,
        text: Text,
        at_mm: Point,
        link: Text,
        files: List<FileValue, { Note::MOST_FILES }>,
        imported_as: ImportedValue,
        figures: List<FigureValue, { Group::MOST_FIGURES }>,
    }
    Line { ends_mm }
    Dimension { ends_mm, offset_mm, text_size_mm;; anchors }
    Rectangle { centre, size_mm }
    Ellipse { centre, size_mm }
    Path { curves }
    Text { start, text_size_mm, text }
    Note { at_mm, text; link; files }
    Marker { at_mm, imported_as }
    Group { figures; imported_as }
}

/// A place on a piece, which moves with it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum AnchorValue {
    /// An endpoint.
    End {
        /// The piece.
        piece: Id,
        /// The place of the endpoint in the list of its geometry, from 0.
        endpoint: u32,
    },
    /// Another point on the track.
    Within {
        /// The piece.
        piece: Id,
        /// The point about the origin of the piece, before its placement.
        at_mm: Point,
    },
}

deserialize_tagged! {
    AnchorValue by kind {
        piece: Id,
        endpoint: u32,
        at_mm: Point,
    }
    End { piece, endpoint }
    Within { piece, at_mm }
}

/// A file that belongs to a note.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FileValue {
    /// The SHA-256 of the attachment in lower-case hexadecimal digits.
    sha256: String,
    /// What the user calls it, at most 200 characters; it may be empty.
    title: Text,
    /// What stands for an image where it cannot be seen. Without it nobody has said yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alternative: Option<AlternativeValue>,
}

/// What stands for an image where it cannot be seen.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(test, derive(schemars::JsonSchema))]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
enum AlternativeValue {
    /// Nothing, because the image says nothing that the text does not.
    Decorative,
    /// A text, which is not blank.
    Text {
        /// The text.
        text: Text,
    },
}

deserialize_tagged! {
    AlternativeValue by kind {
        text: Text,
    }
    Decorative {}
    Text { text }
}

impl From<&DrawingObject> for DrawingValue {
    fn from(drawing: &DrawingObject) -> Self {
        Self {
            id: drawing.id.into(),
            layer: drawing.layer.into(),
            locked: drawing.is_locked,
            shape: (&drawing.shape).into(),
            look: drawing.look.into(),
            purpose: drawing.purpose.into(),
        }
    }
}

impl From<&NewDrawing> for FigureValue {
    fn from(figure: &NewDrawing) -> Self {
        Self {
            shape: (&figure.shape).into(),
            look: figure.look.into(),
            purpose: figure.purpose.into(),
        }
    }
}

impl From<&DrawingShape> for ShapeValue {
    fn from(shape: &DrawingShape) -> Self {
        let size = |frame: &Frame| [frame.width, frame.height].map(Millimetres::from);
        match shape {
            DrawingShape::Line(ends) => Self::Line {
                ends_mm: ends.map(point),
            },
            DrawingShape::Dimension(dimension) => Self::Dimension {
                ends_mm: dimension.ends.map(point),
                anchors: dimension
                    .anchors
                    .map(|anchor| anchor.map(AnchorValue::from)),
                offset_mm: dimension.offset.into(),
                text_size_mm: dimension.text_size.into(),
            },
            DrawingShape::Rectangle(frame) => Self::Rectangle {
                centre: frame.centre.into(),
                size_mm: size(frame),
            },
            DrawingShape::Ellipse(frame) => Self::Ellipse {
                centre: frame.centre.into(),
                size_mm: size(frame),
            },
            DrawingShape::Path(path) => Self::Path {
                curves: path.curves().iter().map(CurveValue::from).collect(),
            },
            DrawingShape::Text(label) => Self::Text {
                start: label.start.into(),
                text_size_mm: label.text_size.into(),
                text: label.text.as_str().into(),
            },
            DrawingShape::Note(note) => Self::Note {
                at_mm: point(note.at),
                text: note.text.as_str().into(),
                link: note.link.as_ref().map(|link| link.as_str().into()),
                files: note.files.iter().map(FileValue::from).collect(),
            },
            DrawingShape::Marker(marker) => Self::Marker {
                at_mm: point(marker.at),
                imported_as: ImportedValue::from(&*marker.imported_as),
            },
            DrawingShape::Group(group) => Self::Group {
                figures: group.figures.iter().map(FigureValue::from).collect(),
                imported_as: group.imported_as.as_deref().map(ImportedValue::from),
            },
        }
    }
}

impl TryFrom<DrawingValue> for DrawingObject {
    type Error = Invalid;

    fn try_from(drawing: DrawingValue) -> Result<Self, Invalid> {
        Ok(Self {
            id: drawing.id.try_into()?,
            layer: drawing.layer.try_into()?,
            is_locked: drawing.locked,
            shape: drawing.shape.try_into()?,
            look: drawing.look.into(),
            purpose: drawing.purpose.into(),
        })
    }
}

impl TryFrom<FigureValue> for NewDrawing {
    type Error = Invalid;

    fn try_from(figure: FigureValue) -> Result<Self, Invalid> {
        Ok(Self {
            shape: figure.shape.try_into()?,
            look: figure.look.into(),
            purpose: figure.purpose.into(),
        })
    }
}

impl TryFrom<ShapeValue> for DrawingShape {
    type Error = Invalid;

    fn try_from(shape: ShapeValue) -> Result<Self, Invalid> {
        let frame = |centre: PoseValue, [width, height]: [Millimetres; 2]| Frame {
            centre: centre.into(),
            width: width.length(),
            height: height.length(),
        };
        Ok(match shape {
            ShapeValue::Line { ends_mm } => Self::Line(ends_mm.map(vector)),
            ShapeValue::Dimension {
                ends_mm,
                anchors: [first, second],
                offset_mm,
                text_size_mm,
            } => Self::Dimension(Dimension {
                ends: ends_mm.map(vector),
                anchors: [
                    first.map(Anchor::try_from).transpose()?,
                    second.map(Anchor::try_from).transpose()?,
                ],
                offset: offset_mm.length(),
                text_size: text_size_mm.length(),
            }),
            ShapeValue::Rectangle { centre, size_mm } => Self::Rectangle(frame(centre, size_mm)),
            ShapeValue::Ellipse { centre, size_mm } => Self::Ellipse(frame(centre, size_mm)),
            ShapeValue::Path { curves } => {
                let curves = curves.into_iter().map(Curve::try_from);
                let path = DrawingPath::new(curves.collect::<Result<_, _>>()?);
                Self::Path(path.ok_or(Invalid)?)
            }
            ShapeValue::Text {
                start,
                text_size_mm,
                text,
            } => Self::Text(Label {
                start: start.into(),
                text_size: text_size_mm.length(),
                text: text.0,
            }),
            ShapeValue::Note {
                at_mm,
                text,
                link,
                files,
            } => Self::Note(Note {
                at: vector(at_mm),
                text: text.0,
                link: match link {
                    Some(link) => Some(WebAddress::parse(&link.0).ok_or(Invalid)?),
                    None => None,
                },
                files: files
                    .into_iter()
                    .map(NoteFile::try_from)
                    .collect::<Result<_, _>>()?,
            }),
            ShapeValue::Marker { at_mm, imported_as } => Self::Marker(Marker {
                at: vector(at_mm),
                imported_as: Arc::new(imported_as.into()),
            }),
            ShapeValue::Group {
                figures,
                imported_as,
            } => {
                let figures = figures.into_iter().map(NewDrawing::try_from);
                Self::Group(Group {
                    figures: figures.collect::<Result<_, _>>()?,
                    imported_as: imported_as.map(|own| Arc::new(own.into())),
                })
            }
        })
    }
}

const fn follows_nothing(anchors: &[Option<AnchorValue>; 2]) -> bool {
    matches!(anchors, [None, None])
}

impl From<Anchor> for AnchorValue {
    fn from(anchor: Anchor) -> Self {
        let piece = anchor.piece.into();
        match anchor.place {
            // No article has so many endpoints that the number would not fit.
            AnchorPlace::End(index) => Self::End {
                piece,
                endpoint: u32::try_from(index.0).unwrap_or(u32::MAX),
            },
            AnchorPlace::Within(at) => Self::Within {
                piece,
                at_mm: point(at),
            },
        }
    }
}

impl TryFrom<AnchorValue> for Anchor {
    type Error = Invalid;

    fn try_from(anchor: AnchorValue) -> Result<Self, Invalid> {
        let (piece, place) = match anchor {
            AnchorValue::End { piece, endpoint } => {
                let index = usize::try_from(endpoint).or(Err(Invalid))?;
                (piece, AnchorPlace::End(EndpointIndex(index)))
            }
            AnchorValue::Within { piece, at_mm } => (piece, AnchorPlace::Within(vector(at_mm))),
        };
        Ok(Self {
            piece: piece.try_into()?,
            place,
        })
    }
}

impl From<&NoteFile> for FileValue {
    fn from(file: &NoteFile) -> Self {
        Self {
            sha256: file.content.to_string(),
            title: file.title.as_str().into(),
            alternative: match &file.alternative {
                Alternative::Missing => None,
                Alternative::Decorative => Some(AlternativeValue::Decorative),
                Alternative::Text(text) => Some(AlternativeValue::Text {
                    text: text.as_str().into(),
                }),
            },
        }
    }
}

impl TryFrom<FileValue> for NoteFile {
    type Error = Invalid;

    fn try_from(file: FileValue) -> Result<Self, Invalid> {
        Ok(Self {
            content: ContentHash::parse(&file.sha256).ok_or(Invalid)?,
            title: file.title.0,
            alternative: match file.alternative {
                None => Alternative::Missing,
                Some(AlternativeValue::Decorative) => Alternative::Decorative,
                Some(AlternativeValue::Text { text }) => Alternative::Text(text.0),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use serde::de::DeserializeOwned;

    use super::*;
    use crate::parts::articles::UseValue;
    use crate::parts::drawing_look::WidthValue;

    fn error_of<T: DeserializeOwned>(json: &str) -> String {
        let read = serde_json::from_str::<T>(json);
        read.err().expect("the JSON is refused").to_string()
    }

    #[test]
    fn an_unknown_member_is_refused_before_it_is_read() {
        const JSON: &str = r#"{"spare":[0,0"#;
        for error in [
            error_of::<ShapeValue>(JSON),
            error_of::<AnchorValue>(JSON),
            error_of::<AlternativeValue>(JSON),
            error_of::<PurposeValue>(JSON),
            error_of::<WidthValue>(JSON),
            error_of::<UseValue>(JSON),
        ] {
            assert!(error.contains("unknown field `spare`"), "{error}");
        }
    }

    #[test]
    fn a_list_is_read_up_to_its_limit() {
        let point = r#"{"kind":"bezier","pointsMm":[[0,0],[0,0],[0,0],[0,0]]},"#;
        let figure = r#"{"shape":{"kind":"line","endsMm":[[0,0],[0,0]]}},"#;
        let file = r#"{"sha256":"","title":""},"#;
        for (name, entry, most) in [
            ("curves", point, DrawingPath::MOST_CURVES),
            ("figures", figure, Group::MOST_FIGURES),
            ("files", file, Note::MOST_FILES),
        ] {
            let json = format!(r#"{{"{name}":[{}"#, entry.repeat(most + 1));
            let error = error_of::<ShapeValue>(&json);
            let expected = format!("more than {most} entries");
            assert!(error.contains(&expected), "{name}: {error}");
        }
    }
}

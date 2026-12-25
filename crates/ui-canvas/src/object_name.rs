// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user calls the objects of a plan.

use std::collections::BTreeMap;

use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::DrawingObject;
use spwk_track::api::DrawingShape;
use spwk_track::api::Object;
use spwk_track::api::Purpose;

use crate::figure::Figure;
use crate::piece_name;
use crate::piece_name::piece_name;

/// The most characters of a text that a name repeats.
const EXCERPT: usize = 40;

/// The name of `object`, such as "Turnout 12, 24611" or "Text 7: Station".
#[must_use]
pub fn object_name(project: &Project, object: Object<'_>, translator: &Translator) -> String {
    match object {
        Object::Piece(piece) => piece_name(project, piece, translator),
        Object::Drawing(drawing) => drawing_name(drawing, translator),
    }
}

/// What is special about `object`, or `None` if nothing is.
#[must_use]
pub fn object_state(
    object: Object<'_>,
    is_selected: bool,
    translator: &Translator,
) -> Option<String> {
    let state = match (is_selected, object.is_locked()) {
        (true, true) => MessageId::new("piece-selected-and-locked"),
        (true, false) => MessageId::new("piece-selected"),
        (false, true) => MessageId::new("piece-locked"),
        (false, false) => return None,
    };
    Some(translator.text(state).into_owned())
}

/// Sorts objects as a reader expects of their names: by kind and then by number.
#[derive(Clone, Debug)]
pub struct ObjectOrder {
    /// A name of each kind with the same number.
    names: BTreeMap<&'static str, String>,
}

impl ObjectOrder {
    /// The order of the names in the language of `translator`.
    #[must_use]
    pub fn new(translator: &Translator) -> Self {
        let name = |message: MessageId, kind: &'static str| {
            let arguments = Arguments::new().text("kind", kind).text("number", "");
            (kind, translator.text_with(message, &arguments))
        };
        let pieces = piece_name::KINDS.map(|kind| name(MessageId::new("piece-name"), kind));
        let kinds = Figure::ALL.map(kind).into_iter().chain(OTHERS);
        let drawings = kinds.map(|kind| name(MessageId::new("drawing-name"), kind));
        Self {
            names: pieces.into_iter().chain(drawings).collect(),
        }
    }

    /// A key that sorts `object`.
    #[must_use]
    pub fn key(&self, project: &Project, object: Object<'_>) -> (Option<&str>, ObjectId) {
        let kind = match object {
            Object::Piece(piece) => piece_name::kind_in(project, piece),
            Object::Drawing(drawing) => kind_of(drawing),
        };
        (self.names.get(kind).map(String::as_str), object.id())
    }
}

fn drawing_name(drawing: &DrawingObject, translator: &Translator) -> String {
    let number = drawing.id.number().to_string();
    let names = Arguments::new()
        .text("kind", kind_of(drawing))
        .text("number", &number);
    let text = match &drawing.shape {
        DrawingShape::Text(label) => excerpt(&label.text),
        DrawingShape::Note(note) => excerpt(&note.text),
        DrawingShape::Marker(marker) => excerpt(&marker.words()),
        DrawingShape::Group(group) => {
            let title = group.imported_as.as_ref().map(|own| own.title());
            let title = title.filter(|title| !title.is_empty());
            excerpt(&title.unwrap_or_else(|| group.words()))
        }
        DrawingShape::Line(_)
        | DrawingShape::Dimension(_)
        | DrawingShape::Rectangle(_)
        | DrawingShape::Ellipse(_)
        | DrawingShape::Path(_) => String::new(),
    };
    if text.is_empty() {
        return translator.text_with(MessageId::new("drawing-name"), &names);
    }
    let names = names.text("text", &text);
    translator.text_with(MessageId::new("drawing-name-with-text"), &names)
}

/// The first words of a text in one line.
fn excerpt(text: &str) -> String {
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if words.chars().count() <= EXCERPT {
        return words;
    }
    let start = words.chars().take(EXCERPT).chain(['…']);
    start.collect()
}

/// The kind of a path as the messages select by it.
const PATH: &str = "path";
/// The kind of a marker.
const MARKER: &str = "marker";

/// The kind of several figures that are one object.
const GROUP: &str = "group";
/// The kinds of objects that stand for something on the layout.
const TABLE_EDGE: &str = "table-edge";
const BENCHWORK: &str = "benchwork";
const BUILDING: &str = "building";
/// The kinds that are no [`Figure`].
const OTHERS: [&str; 6] = [PATH, MARKER, GROUP, TABLE_EDGE, BENCHWORK, BUILDING];

fn kind_of(drawing: &DrawingObject) -> &'static str {
    match (drawing.purpose, &drawing.shape) {
        (Purpose::TableEdge, _) => TABLE_EDGE,
        (Purpose::Benchwork(_), _) => BENCHWORK,
        (Purpose::Building, _) => BUILDING,
        (Purpose::Sketch, DrawingShape::Marker(_)) => MARKER,
        (Purpose::Sketch, DrawingShape::Group(_)) => GROUP,
        (Purpose::Sketch, shape) => Figure::of(shape).map_or(PATH, kind),
    }
}

/// The kind as the messages select by it.
const fn kind(figure: Figure) -> &'static str {
    match figure {
        Figure::Line => "line",
        Figure::Dimension => "dimension",
        Figure::Rectangle => "rectangle",
        Figure::Ellipse => "ellipse",
        Figure::Text => "text",
        Figure::Note => "note",
    }
}

#[cfg(test)]
mod tests {
    use spwk_l10n::api::Languages;

    use super::*;
    use crate::test_plan::every_kind;

    #[test]
    fn every_kind_of_track_has_its_place_in_the_order() {
        let translator = Translator::new(&Languages::bundled().unwrap(), "en-GB").unwrap();
        let order = ObjectOrder::new(&translator);
        let project = every_kind();
        for object in project.track().objects() {
            let (kind, _) = order.key(&project, object);
            assert!(kind.is_some(), "{object:?}");
        }
    }

    #[test]
    fn a_long_text_is_cut_and_its_lines_join() {
        assert_eq!(excerpt("Main\n  station "), "Main station");
        let long = "a".repeat(EXCERPT + 1);
        assert_eq!(excerpt(&long).chars().count(), EXCERPT + 1);
        assert!(excerpt(&long).ends_with('…'));
    }
}

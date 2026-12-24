// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of every object of the plan (design system 14 §6).

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Layer;
use spwk_track::api::Piece;
use spwk_ui_canvas::api::PieceOrder;
use spwk_ui_canvas::api::PlanRequest;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::piece_name;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::SortDirection;
use spwk_ui_kit::api::Sorting;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::layout_views::ViewContext;
use crate::project_desk::ProjectAccess;

/// What a column of the list tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Property {
    Name,
    Layer,
    State,
}

impl Property {
    const ALL: [Self; 3] = [Self::Name, Self::Layer, Self::State];

    const fn title(self) -> MessageId {
        match self {
            Self::Name => MessageId::new("objects-name"),
            Self::Layer => MessageId::new("objects-layer"),
            Self::State => MessageId::new("objects-state"),
        }
    }

    /// The width compared with the other columns.
    const fn share(self) -> f32 {
        match self {
            Self::Name => 2.0,
            Self::Layer | Self::State => 1.0,
        }
    }
}

/// The list as the user sees it, kept from frame to frame.
#[derive(Debug)]
pub(crate) struct ObjectList {
    sorted_by: Property,
    direction: SortDirection,
    /// `None` until the next frame sorts the objects.
    rows: Option<SortedRows>,
}

/// The objects in the order of the list.
#[derive(Debug)]
struct SortedRows {
    project: Arc<Project>,
    language: String,
    objects: Vec<ObjectId>,
    places: HashMap<ObjectId, usize>,
}

impl Default for ObjectList {
    fn default() -> Self {
        Self {
            sorted_by: Property::Name,
            direction: SortDirection::Ascending,
            rows: None,
        }
    }
}

impl ObjectList {
    /// Fills `ui` with the list and follows what the user does in it.
    pub(crate) fn show(
        &mut self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        selection: &mut Selection,
    ) -> Option<PlanRequest> {
        let translator = context.translator;
        let project = &context.state.project;
        let rows = self.rows.take();
        let rows = rows.filter(|rows| {
            Arc::ptr_eq(&rows.project, project) && rows.language == translator.tag()
        });
        let rows = rows.unwrap_or_else(|| self.sort(project, translator));
        if rows.objects.is_empty() {
            let text = translator.text(MessageId::new("objects-empty"));
            Paragraph::new("empty", &text).show(ui, context.kit);
            return None;
        }

        let titles = Property::ALL.map(|property| translator.text(property.title()));
        let columns: Vec<_> = Property::ALL
            .iter()
            .zip(&titles)
            .map(|(property, title)| Column {
                title,
                kind: ColumnKind::Text,
                share: property.share(),
            })
            .collect();
        let label = translator.text(MessageId::new("panel-objects"));
        let selected = translator.text(MessageId::new("piece-selected"));
        let sorted = self.sorting_label(translator);
        let table = Table::new("objects", &label, &columns, &selected).sorting(Sorting {
            column: self.column(),
            direction: self.direction,
            label: &sorted,
        });
        let focused = selection.focused();
        let focused = focused.and_then(|object| rows.places.get(&object).copied());
        let request = {
            let shown = ShownRows {
                rows: &rows,
                translator,
                selection,
            };
            table.show(ui, context.kit, &shown, focused)
        };
        let is_editable = context.state.access == ProjectAccess::Editable;
        let order = (self.sorted_by, self.direction);
        let asked = request.and_then(|request| self.follow(request, &rows, selection));
        if order == (self.sorted_by, self.direction) {
            self.rows = Some(rows);
        } else {
            ui.request_repaint();
        }
        asked.filter(|asked| is_editable || matches!(asked, PlanRequest::Inspect))
    }

    fn column(&self) -> usize {
        let mut all = Property::ALL.iter();
        all.position(|property| *property == self.sorted_by)
            .unwrap_or_default()
    }

    /// The title of the sorted column with the order in words.
    fn sorting_label(&self, translator: &Translator) -> String {
        let title = translator.text(self.sorted_by.title());
        let id = match self.direction {
            SortDirection::Ascending => MessageId::new("column-sorted-ascending"),
            SortDirection::Descending => MessageId::new("column-sorted-descending"),
        };
        translator.text_with(id, &Arguments::new().text("title", &title))
    }

    /// Does what the user asked of the table.
    fn follow(
        &mut self,
        request: TableRequest,
        rows: &SortedRows,
        selection: &mut Selection,
    ) -> Option<PlanRequest> {
        let object = |row: usize| rows.objects.get(row).copied();
        match request {
            TableRequest::Focus(row) => selection.focus(object(row)?),
            TableRequest::Choose(row) => selection.choose(object(row)?),
            TableRequest::Toggle(row) => selection.toggle(object(row)?),
            TableRequest::Extend {
                rows: range,
                focused,
            } => {
                let objects = rows.objects.get(range)?.iter().copied();
                selection.replace(objects, object(focused)?);
            }
            TableRequest::Open(row) => {
                selection.choose(object(row)?);
                return Some(PlanRequest::Inspect);
            }
            TableRequest::Remove if selection.is_editable(rows.project.track()) => {
                return Some(PlanRequest::Edit(Edit::Remove(selection.objects().clone())));
            }
            TableRequest::Sort(column) => self.sort_by(*Property::ALL.get(column)?),
            TableRequest::Remove | _ => {}
        }
        None
    }

    fn sort_by(&mut self, property: Property) {
        self.direction = match self.direction {
            SortDirection::Ascending if self.sorted_by == property => SortDirection::Descending,
            SortDirection::Ascending | SortDirection::Descending => SortDirection::Ascending,
        };
        self.sorted_by = property;
    }

    /// The objects on layers that are shown, in the chosen order.
    fn sort(&self, project: &Arc<Project>, translator: &Translator) -> SortedRows {
        let track = project.track();
        let layers = track.layers().iter().filter(|layer| layer.is_visible);
        let ranks: HashMap<_, _> = layers
            .enumerate()
            .map(|(rank, one)| (one.id, rank))
            .collect();
        let pieces = track
            .pieces()
            .filter(|piece| ranks.contains_key(&piece.layer));
        let mut pieces: Vec<_> = pieces.collect();
        match self.sorted_by {
            Property::Name => {
                let order = PieceOrder::new(translator);
                pieces
                    .sort_by(|one, other| order.key(project, one).cmp(&order.key(project, other)));
            }
            Property::Layer => pieces.sort_by_key(|piece| (ranks.get(&piece.layer), piece.id)),
            Property::State => {
                pieces.sort_by_key(|piece| (piece.geometry.is_some(), !piece.is_locked, piece.id));
            }
        }
        if self.direction == SortDirection::Descending {
            pieces.reverse();
        }
        let objects: Vec<_> = pieces.iter().map(|piece| piece.id).collect();
        let places = objects.iter().enumerate();
        SortedRows {
            project: Arc::clone(project),
            language: translator.tag().to_owned(),
            places: places.map(|(place, object)| (*object, place)).collect(),
            objects,
        }
    }
}

/// The rows with what their texts are made of.
struct ShownRows<'a> {
    rows: &'a SortedRows,
    translator: &'a Translator,
    selection: &'a Selection,
}

impl ShownRows<'_> {
    fn piece(&self, row: usize) -> Option<&Piece> {
        let object = self.rows.objects.get(row)?;
        self.rows.project.track().piece(*object).map(Arc::as_ref)
    }
}

impl TableRows for ShownRows<'_> {
    fn count(&self) -> usize {
        self.rows.objects.len()
    }

    fn id(&self, row: usize) -> u64 {
        let object = self.rows.objects.get(row);
        object.map_or(0, |object| object.number())
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let (Some(piece), Some(property)) = (self.piece(row), Property::ALL.get(column)) else {
            return Cow::default();
        };
        let project = &self.rows.project;
        match property {
            Property::Name => piece_name(project, piece, self.translator).into(),
            Property::Layer => {
                let layer = project.track().layer(piece.layer);
                layer.map_or(Cow::default(), |layer| layer_name(layer, self.translator))
            }
            Property::State => state(piece).map_or(Cow::default(), |id| self.translator.text(id)),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        let object = self.rows.objects.get(row);
        object.is_some_and(|object| self.selection.contains(*object))
    }
}

/// What the user calls `layer`; a layer without a name goes by its number.
fn layer_name<'a>(layer: &'a Layer, translator: &Translator) -> Cow<'a, str> {
    if !layer.name.is_empty() {
        return layer.name.as_str().into();
    }
    let number = layer.id.number().to_string();
    let arguments = Arguments::new().text("number", &number);
    translator
        .text_with(MessageId::new("layer-without-name"), &arguments)
        .into()
}

/// What is special about `piece`.
fn state(piece: &Piece) -> Option<MessageId> {
    match (piece.geometry.is_none(), piece.is_locked) {
        (true, true) => Some(MessageId::new("objects-missing-and-locked")),
        (true, false) => Some(MessageId::new("objects-missing")),
        (false, true) => Some(MessageId::new("piece-locked")),
        (false, false) => None,
    }
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Curve;
    use spwk_l10n::api::Languages;
    use spwk_project::api::Editor;

    use super::*;

    #[test]
    fn numbers_in_names_sort_by_value() {
        let mut editor = Editor::unsaved(Project::default());
        let layer = editor.project().track().layers()[0].id;
        let straight = Curve::between((0.0, 0.0).into(), (100.0, 0.0).into()).unwrap();
        let curves = vec![straight; 12];
        editor.execute(Edit::PlaceFree { curves, layer }).unwrap();
        let project = Arc::new(editor.project().clone());
        let translator = Translator::new(&Languages::bundled().unwrap(), "en-GB").unwrap();
        let rows = ObjectList::default().sort(&project, &translator);
        let numbers: Vec<_> = rows.objects.iter().map(|object| object.number()).collect();
        assert!(numbers.is_sorted(), "{numbers:?}");
        assert_eq!(numbers.len(), 12);
    }
}

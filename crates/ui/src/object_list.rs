// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The list of every object of the plan (design system 14 §6).

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Insulation;
use spwk_track::api::Object;
use spwk_track::api::TrackPlan;
use spwk_ui_canvas::api::ObjectOrder;
use spwk_ui_canvas::api::PlanRequest;
use spwk_ui_canvas::api::Selection;
use spwk_ui_canvas::api::object_name;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::SortDirection;
use spwk_ui_kit::api::Sorting;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;

use crate::insulation_text;
use crate::layer_filter::LayerFilter;
use crate::layer_name::layer_name;
use crate::layout_views::ViewContext;
use crate::project_desk::ProjectAccess;

/// What a column of the list tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Property {
    Name,
    Layer,
    State,
    Insulation,
}

impl Property {
    /// The columns for `track`; joints have one only while some are insulated.
    fn columns(track: &TrackPlan) -> &'static [Self] {
        let mut joints = track.connections();
        if joints.any(|joint| joint.insulation() != Insulation::None) {
            &[Self::Name, Self::Layer, Self::State, Self::Insulation]
        } else {
            &[Self::Name, Self::Layer, Self::State]
        }
    }

    const fn title(self) -> MessageId {
        match self {
            Self::Name => MessageId::new("objects-name"),
            Self::Layer => MessageId::new("objects-layer"),
            Self::State => MessageId::new("objects-state"),
            Self::Insulation => MessageId::new("objects-insulation"),
        }
    }

    /// The width compared with the other columns.
    const fn share(self) -> f32 {
        match self {
            Self::Name => 2.0,
            Self::Layer | Self::State | Self::Insulation => 1.0,
        }
    }
}

/// The list as the user sees it, kept from frame to frame.
#[derive(Debug)]
pub(crate) struct ObjectList {
    sorted_by: Property,
    direction: SortDirection,
    layers: LayerFilter,
    /// `None` until the next frame sorts the objects.
    rows: Option<SortedRows>,
}

/// The objects in the order of the list.
#[derive(Debug)]
struct SortedRows {
    project: Arc<Project>,
    language: String,
    layers: LayerFilter,
    columns: &'static [Property],
    objects: Vec<ObjectId>,
    places: HashMap<ObjectId, usize>,
}

impl Default for ObjectList {
    fn default() -> Self {
        Self {
            sorted_by: Property::Name,
            direction: SortDirection::Ascending,
            layers: LayerFilter::default(),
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
        self.layers = self.layers.within(project.track());
        if let Some(chosen) = self.layers.show(ui, context) {
            self.layers = chosen;
        }
        let rows = self.rows.take();
        let rows = rows.filter(|rows| {
            Arc::ptr_eq(&rows.project, project)
                && rows.language == translator.tag()
                && rows.layers == self.layers
        });
        let rows = rows.unwrap_or_else(|| self.sort(project, translator));
        if rows.objects.is_empty() {
            let text = translator.text(self.reason_for_none(project.track()));
            Paragraph::new("empty", &text).show(ui, context.kit);
            return None;
        }

        let titles = rows.columns.iter();
        let titles: Vec<_> = titles
            .map(|property| translator.text(property.title()))
            .collect();
        let columns: Vec<_> = rows
            .columns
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
        let sorting = Sorting {
            column: self.column(rows.columns),
            direction: self.direction,
            label: &sorted,
        };
        let table = Table::new("objects", &label, &columns, &selected);
        let table = table.sorting(sorting).with_menu();
        let focused = selection.focused();
        let focused = focused.and_then(|object| rows.places.get(&object).copied());
        let request = {
            let shown = ShownRows {
                rows: &rows,
                translator,
                selection,
            };
            context.table_space(ui, |ui| table.show(ui, context.kit, &shown, focused))
        };
        let is_editable = context.state.access == ProjectAccess::Editable;
        let order = (self.sorted_by, self.direction);
        let asked = request.and_then(|request| self.follow(request, &rows, selection));
        if order == (self.sorted_by, self.direction) {
            self.rows = Some(rows);
        } else {
            ui.request_repaint();
        }
        asked.filter(|asked| is_editable || !matches!(asked, PlanRequest::Edit(_)))
    }

    /// Why the list is empty.
    fn reason_for_none(&self, track: &TrackPlan) -> MessageId {
        if track.objects().next().is_none() {
            return MessageId::new("objects-empty");
        }
        match self.layers {
            LayerFilter::Shown => MessageId::new("objects-all-hidden"),
            LayerFilter::Only(_) => MessageId::new("objects-none-on-layer"),
        }
    }

    fn column(&self, columns: &[Property]) -> usize {
        columns
            .iter()
            .position(|property| *property == self.sorted_by)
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
            TableRequest::Sort(column) => self.sort_by(*rows.columns.get(column)?),
            TableRequest::Menu { row, place } => {
                let object = object(row)?;
                if selection.contains(object) {
                    selection.focus(object);
                } else {
                    selection.choose(object);
                }
                return Some(PlanRequest::Menu(place));
            }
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

    /// The objects on the chosen layers, in the chosen order.
    fn sort(&mut self, project: &Arc<Project>, translator: &Translator) -> SortedRows {
        let track = project.track();
        let columns = Property::columns(track);
        if !columns.contains(&self.sorted_by) {
            self.sorted_by = Property::Name;
        }
        let layers = track
            .layers()
            .iter()
            .filter(|layer| self.layers.takes(layer));
        let ranks: HashMap<_, _> = layers
            .enumerate()
            .map(|(rank, one)| (one.id, rank))
            .collect();
        let objects = track.objects();
        let objects = objects.filter(|object| ranks.contains_key(&object.layer()));
        let mut objects: Vec<_> = objects.collect();
        match self.sorted_by {
            Property::Name => {
                let order = ObjectOrder::new(translator);
                let key = |object: &Object<'_>| order.key(project, *object);
                objects.sort_by(|one, other| key(one).cmp(&key(other)));
            }
            Property::Layer => {
                objects.sort_by_key(|object| (ranks.get(&object.layer()), object.id()));
            }
            Property::State => {
                objects
                    .sort_by_key(|object| (object.has_shape(), !object.is_locked(), object.id()));
            }
            Property::Insulation => {
                objects.sort_by_key(|object| (insulation(track, *object).is_none(), object.id()));
            }
        }
        if self.direction == SortDirection::Descending {
            objects.reverse();
        }
        let objects: Vec<_> = objects.into_iter().map(Object::id).collect();
        let places = objects.iter().enumerate();
        SortedRows {
            project: Arc::clone(project),
            language: translator.tag().to_owned(),
            layers: self.layers,
            columns,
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
    fn object(&self, row: usize) -> Option<Object<'_>> {
        let object = self.rows.objects.get(row)?;
        self.rows.project.track().object(*object)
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
        let (Some(object), Some(property)) = (self.object(row), self.rows.columns.get(column))
        else {
            return Cow::default();
        };
        let project = &self.rows.project;
        match property {
            Property::Name => object_name(project, object, self.translator).into(),
            Property::Layer => {
                let layer = project.track().layer(object.layer());
                layer.map_or(Cow::default(), |layer| layer_name(layer, self.translator))
            }
            Property::State => state(object).map_or(Cow::default(), |id| self.translator.text(id)),
            Property::Insulation => insulation(project.track(), object)
                .map_or(Cow::default(), |id| self.translator.text(id)),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        let object = self.rows.objects.get(row);
        object.is_some_and(|object| self.selection.contains(*object))
    }
}

/// What is special about `object`.
fn state(object: Object<'_>) -> Option<MessageId> {
    match (!object.has_shape(), object.is_locked()) {
        (true, true) => Some(MessageId::new("objects-missing-and-locked")),
        (true, false) => Some(MessageId::new("objects-missing")),
        (false, true) => Some(MessageId::new("piece-locked")),
        (false, false) => None,
    }
}

/// Which rails the joints of `object` interrupt.
fn insulation(track: &TrackPlan, object: Object<'_>) -> Option<MessageId> {
    let joints = track.connections_of(object.id());
    let insulated = joints
        .map(|(end, _)| track.insulation(end))
        .filter(|insulation| *insulation != Insulation::None);
    let kinds: BTreeSet<_> = insulated.map(insulation_text::name).collect();
    let several = MessageId::new("objects-insulated-several");
    let mut kinds = kinds.into_iter();
    let first = kinds.next()?;
    Some(kinds.next().map_or(first, |_| several))
}

#[cfg(test)]
mod tests {
    use spwk_geometry::api::Curve;
    use spwk_l10n::api::Languages;
    use spwk_project::api::Editor;

    use super::*;

    #[test]
    fn numbers_in_names_sort_by_value() {
        let mut editor = Editor::new(Project::default());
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

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The layers of the plan and the values of the active one (R-TRK-10, design system 14 §2).

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;

use eframe::egui::ScrollArea;
use eframe::egui::Ui;
use eframe::egui::UiBuilder;
use eframe::egui::vec2;
use spwk_l10n::api::Translator;
use spwk_ports_platform::api::Marked;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_theme::api::Colour as ThemeColour;
use spwk_theme::api::ColourToken;
use spwk_theme::api::LengthToken;
use spwk_track::api::Colour;
use spwk_track::api::Layer;
use spwk_track::api::TrackPlan;
use spwk_ui_kit::api::Button;
use spwk_ui_kit::api::CheckBox;
use spwk_ui_kit::api::Column;
use spwk_ui_kit::api::ColumnKind;
use spwk_ui_kit::api::FieldAccess;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;
use spwk_ui_kit::api::Section;
use spwk_ui_kit::api::Table;
use spwk_ui_kit::api::TableRequest;
use spwk_ui_kit::api::TableRows;
use spwk_ui_kit::api::TextField;

use crate::layer_name::layer_name;
use crate::layout_views::ViewContext;
use crate::project_desk::ProjectAccess;

/// The largest share of the panel that the table takes from the values below it.
const LARGEST_TABLE: f32 = 0.5;
/// The contrast that a line needs to be seen (WCAG 2.2 SC 1.4.11).
const LEAST_CONTRAST: f64 = 3.0;

/// What a column of the table tells.
#[derive(Clone, Copy, Debug)]
enum Property {
    Name,
    Objects,
    State,
}

impl Property {
    const ALL: [Self; 3] = [Self::Name, Self::Objects, Self::State];

    const fn title(self) -> MessageId {
        match self {
            Self::Name => MessageId::new("layers-name"),
            Self::Objects => MessageId::new("layers-objects"),
            Self::State => MessageId::new("layers-state"),
        }
    }

    const fn kind(self) -> ColumnKind {
        match self {
            Self::Objects => ColumnKind::Number,
            Self::Name | Self::State => ColumnKind::Text,
        }
    }

    /// The width compared with the other columns.
    const fn share(self) -> f32 {
        match self {
            Self::Name | Self::State => 2.0,
            Self::Objects => 1.0,
        }
    }
}

/// The panel with the layer that the user works on.
#[derive(Debug, Default)]
pub(crate) struct LayerPanel {
    /// The layer that the user chose, or `None` for the first one that takes track.
    chosen: Option<ObjectId>,
    /// The last ID before a layer was asked for that is to be chosen.
    awaited: Option<ObjectId>,
    /// A text that is no colour, with the layer that it was entered for.
    wrong_colour: Option<(ObjectId, String)>,
    /// The number of objects on each layer of a Project.
    counts: Option<(Arc<Project>, Vec<usize>)>,
}

impl LayerPanel {
    /// Follows the layers of `track`.
    pub(crate) fn follow(&mut self, track: &TrackPlan) {
        let newest = track.layers().iter().map(|layer| layer.id).max();
        if let Some(newest) = newest
            && self.awaited.is_some_and(|before| newest > before)
        {
            self.chosen = Some(newest);
            self.awaited = None;
        }
        self.chosen = self.chosen.filter(|layer| track.layer(*layer).is_some());
    }

    /// The layer that the user works on.
    fn active<'a>(&self, track: &'a TrackPlan) -> Option<&'a Layer> {
        let chosen = self.chosen.and_then(|layer| track.layer(layer));
        let layers = track.layers();
        chosen
            .or_else(|| layers.iter().find(|layer| takes_track(layer)))
            .or_else(|| layers.first())
    }

    /// The layer that takes new track, or `None` while the active one is hidden or locked.
    pub(crate) fn of_new_track(&self, track: &TrackPlan) -> Option<ObjectId> {
        let active = self.active(track).filter(|layer| takes_track(layer));
        active.map(|layer| layer.id)
    }

    /// Fills `ui` with the panel and returns the edit that the user asks for.
    pub(crate) fn show(&mut self, ui: &mut Ui, context: ViewContext<'_>) -> Option<Edit> {
        let project = &context.state.project;
        let track = project.track();
        let counts = self.counts.take();
        let counts = counts.filter(|(of, _)| Arc::ptr_eq(of, project));
        let counts = counts.unwrap_or_else(|| (Arc::clone(project), objects_of_layers(track)));
        let active = self.active(track)?;
        let place = track.layers().iter().position(|one| one.id == active.id);
        let removed = self.table(ui, context, &counts.1, place);
        let form = LayerForm {
            context,
            layer: active,
            is_removable: can_remove(track, &counts.1, place),
        };
        ui.add_space(context.kit.length(LengthToken::Space2));
        let pressed = form.buttons(ui);
        ui.add_space(context.kit.length(LengthToken::Space2));
        let scroll = ScrollArea::vertical().show(ui, |ui| {
            // Fields of another layer are other fields.
            ui.scope_builder(UiBuilder::new().id_salt(active.id), |ui| {
                form.show(ui, &mut self.wrong_colour)
            })
            .inner
        });
        self.counts = Some(counts);
        let edit = scroll.inner.or(pressed).or(removed)?;
        if matches!(edit, Edit::AddLayer(_)) {
            self.awaited = Some(track.last_id());
        }
        Some(edit)
    }

    /// Shows a row for every layer; the active one is the current row.
    fn table(
        &mut self,
        ui: &mut Ui,
        context: ViewContext<'_>,
        counts: &[usize],
        active: Option<usize>,
    ) -> Option<Edit> {
        let translator = context.translator;
        let layers = context.state.project.track().layers();
        let titles = Property::ALL.map(|property| translator.text(property.title()));
        let columns: Vec<_> = Property::ALL
            .iter()
            .zip(&titles)
            .map(|(property, title)| Column {
                title,
                kind: property.kind(),
                share: property.share(),
            })
            .collect();
        let label = translator.text(MessageId::new("panel-layers"));
        let selected = translator.text(MessageId::new("layers-active"));
        let table = Table::new("layers", &label, &columns, &selected);
        let rows = ShownRows {
            layers,
            counts,
            active,
            translator,
        };
        let lines = rows.count() + 1;
        let row = context.kit.length(LengthToken::SizeRowDense);
        let wanted = std::iter::repeat_n(row, lines).sum::<f32>();
        let height = wanted.min(ui.available_height() * LARGEST_TABLE);
        let space = vec2(ui.available_width(), height);
        let request = ui.allocate_ui(space, |ui| table.show(ui, context.kit, &rows, active));
        match request.inner? {
            TableRequest::Focus(row)
            | TableRequest::Choose(row)
            | TableRequest::Toggle(row)
            | TableRequest::Open(row) => {
                self.chosen = Some(layers.get(row)?.id);
                ui.request_repaint();
                None
            }
            TableRequest::Extend { focused, .. } => {
                self.chosen = Some(layers.get(focused)?.id);
                ui.request_repaint();
                None
            }
            TableRequest::Remove => {
                let can_remove = context.state.access == ProjectAccess::Editable
                    && can_remove(context.state.project.track(), counts, active);
                let layer = layers.get(active?)?;
                can_remove.then_some(Edit::RemoveLayer(layer.id))
            }
            TableRequest::Sort(_) | _ => None,
        }
    }
}

/// Whether new track can go on `layer`.
const fn takes_track(layer: &Layer) -> bool {
    layer.is_visible && !layer.is_locked
}

fn objects_of_layers(track: &TrackPlan) -> Vec<usize> {
    let mut counts = HashMap::new();
    for object in track.objects() {
        *counts.entry(object.layer()).or_default() += 1;
    }
    let layers = track.layers().iter();
    let counts = layers.map(|layer| counts.get(&layer.id).copied().unwrap_or_default());
    counts.collect()
}

/// Whether the layer at `place` is empty and not the last one.
fn can_remove(track: &TrackPlan, counts: &[usize], place: Option<usize>) -> bool {
    let count = place.and_then(|place| counts.get(place));
    count == Some(&0) && track.layers().len() > 1
}

/// The rows with what their texts are made of.
struct ShownRows<'a> {
    layers: &'a [Layer],
    counts: &'a [usize],
    active: Option<usize>,
    translator: &'a Translator,
}

impl TableRows for ShownRows<'_> {
    fn count(&self) -> usize {
        self.layers.len()
    }

    fn id(&self, row: usize) -> u64 {
        self.layers.get(row).map_or(0, |layer| layer.id.number())
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let (Some(layer), Some(property)) = (self.layers.get(row), Property::ALL.get(column))
        else {
            return Cow::default();
        };
        match property {
            Property::Name => layer_name(layer, self.translator),
            Property::Objects => {
                let count = self.counts.get(row).copied().unwrap_or_default();
                count.to_string().into()
            }
            Property::State => {
                state(layer).map_or(Cow::default(), |state| self.translator.text(state))
            }
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        self.active == Some(row)
    }
}

/// What keeps the user from working on `layer`.
const fn state(layer: &Layer) -> Option<MessageId> {
    match (layer.is_visible, layer.is_locked) {
        (true, false) => None,
        (true, true) => Some(MessageId::new("layers-locked")),
        (false, false) => Some(MessageId::new("layers-hidden")),
        (false, true) => Some(MessageId::new("layers-hidden-and-locked")),
    }
}

/// The values of the active layer.
struct LayerForm<'a> {
    context: ViewContext<'a>,
    layer: &'a Layer,
    is_removable: bool,
}

impl LayerForm<'_> {
    fn show(&self, ui: &mut Ui, wrong_colour: &mut Option<(ObjectId, String)>) -> Option<Edit> {
        let kit = self.context.kit;
        let title = layer_name(self.layer, self.context.translator);
        let mut changed = self.layer.clone();
        Section::new("layer", &title).show(ui, kit, |ui| {
            if let Some(name) = self.name(ui) {
                changed.name = name;
            }
            for (label, value) in [
                (MessageId::new("layer-visible"), &mut changed.is_visible),
                (MessageId::new("layer-locked"), &mut changed.is_locked),
                (MessageId::new("layer-module"), &mut changed.is_module),
            ] {
                *value = self.marked(ui, label, *value).unwrap_or(*value);
            }
            changed.colour = self.colour(ui, wrong_colour);
        });
        (changed != *self.layer).then_some(Edit::ChangeLayer(changed))
    }
    fn name(&self, ui: &mut Ui) -> Option<String> {
        let label = self.text(MessageId::new("layer-name"));
        let field = TextField::new("name", &label).access(self.access());
        let name = field.show(ui, self.context.kit, &self.layer.name)?;
        Some(name.trim().to_owned())
    }

    fn marked(&self, ui: &mut Ui, label: MessageId, is_marked: bool) -> Option<bool> {
        let text = self.text(label);
        let hint = (label == MessageId::new("layer-module"))
            .then(|| self.text(MessageId::new("layer-module-hint")));
        let mut field = CheckBox::new(label.as_str(), &text);
        if let Some(hint) = &hint {
            field = field.hint(hint);
        }
        let state = if is_marked { Marked::Yes } else { Marked::No };
        let marked = self.enabled(ui, |ui| field.show(ui, self.context.kit, state))?;
        Some(marked == Marked::Yes)
    }

    /// Shows the colour of the objects and returns what it is to be; without one they have the
    /// colour of the theme.
    fn colour(&self, ui: &mut Ui, wrong: &mut Option<(ObjectId, String)>) -> Option<Colour> {
        let kit = self.context.kit;
        let entered = wrong.as_ref().filter(|(layer, _)| *layer == self.layer.id);
        let shown = entered.map(|(_, text)| text.clone());
        let is_wrong = shown.is_some();
        let shown = shown
            .or_else(|| self.layer.colour.map(|colour| colour.to_string()))
            .unwrap_or_default();

        let label = self.text(MessageId::new("layer-objects-colour"));
        let hint = self.text(MessageId::new("layer-colour-hint"));
        let error = self.text(MessageId::new("layer-colour-wrong"));
        let field = TextField::new("colour", &label)
            .hint(&hint)
            .error(is_wrong.then_some(&*error))
            .access(self.access());
        let changed = field.show(ui, kit, &shown);
        let ground = kit.theme().colour(ColourToken::CanvasBackground);
        let is_faint = self.layer.colour.is_some_and(|Colour([red, green, blue])| {
            ThemeColour::opaque(red, green, blue).contrast_on(ground) < LEAST_CONTRAST
        });
        if is_faint {
            let faint = self.text(MessageId::new("layer-colour-faint"));
            Paragraph::new("faint", &faint)
                .kind(ParagraphKind::Hint)
                .show(ui, kit);
        }

        let Some(changed) = changed else {
            return self.layer.colour;
        };
        let text = changed.trim();
        *wrong = None;
        if text.is_empty() {
            return None;
        }
        let colour = Colour::from_hex(text);
        if colour.is_none() {
            *wrong = Some((self.layer.id, changed));
            return self.layer.colour;
        }
        colour
    }

    fn buttons(&self, ui: &mut Ui) -> Option<Edit> {
        let kit = self.context.kit;
        let add = self.text(MessageId::new("layer-add"));
        let remove = self.text(MessageId::new("layer-remove"));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = kit.length(LengthToken::Space2);
            let is_added = self.enabled(ui, |ui| Button::new("add", &add).show(ui, kit).clicked());
            let is_removed = ui.add_enabled_ui(self.is_removable, |ui| {
                self.enabled(ui, |ui| {
                    Button::new("remove", &remove).show(ui, kit).clicked()
                })
            });
            if is_added {
                Some(Edit::AddLayer(String::new()))
            } else {
                let id = self.layer.id;
                is_removed.inner.then_some(Edit::RemoveLayer(id))
            }
        })
        .inner
    }

    fn text(&self, id: MessageId) -> Cow<'_, str> {
        self.context.translator.text(id)
    }

    fn access(&self) -> FieldAccess {
        match self.context.state.access {
            ProjectAccess::Editable => FieldAccess::Editable,
            ProjectAccess::ReadOnly(_) => FieldAccess::ReadOnly,
        }
    }

    fn enabled<T>(&self, ui: &mut Ui, content: impl FnOnce(&mut Ui) -> T) -> T {
        let can_edit = self.access() == FieldAccess::Editable;
        ui.add_enabled_ui(can_edit, content).inner
    }
}

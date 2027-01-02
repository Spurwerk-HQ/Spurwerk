// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that lays track beside other track (R-TRK-3).

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use eframe::egui::Ui;
use spwk_catalogue::api::NominalSize;
use spwk_catalogue::api::TrackDistance;
use spwk_catalogue::api::TrackUse;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Side;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Project;
use spwk_project::api::ProjectSettings;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Beside;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;

use crate::choice::Choice;
use crate::measure_text::MeasureForm;
use crate::project_desk::ProjectState;
use crate::standard_text;

const DISTANCES: RangeInclusive<Length> =
    Length::from_millimetres(1.0)..=Length::from_millimetres(10_000.0);
/// The distance for a scale without a standard one.
const DISTANCE: Length = Length::from_millimetres(50.0);
const MOST_TRACKS: u32 = 12;

/// What the user has chosen so far.
#[derive(Clone, Debug)]
pub(crate) struct ParallelDialog {
    beside: Beside,
    /// The distances of the track systems that the pieces belong to, each with its name.
    systems: Vec<(String, Length)>,
    /// The track that the choice makes.
    curves: Vec<Curve>,
}

/// The track that gets parallels.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Given<'a> {
    pub(crate) project: &'a Project,
    pub(crate) pieces: &'a BTreeSet<ObjectId>,
    /// The piece that says which side is which.
    pub(crate) lead: ObjectId,
    /// The layer of the new track.
    pub(crate) layer: ObjectId,
}

impl Given<'_> {
    fn beside(&self, beside: Beside) -> Result<Vec<Curve>, GeometryError> {
        self.project.track().beside(self.pieces, self.lead, beside)
    }
}

impl ParallelDialog {
    /// The dialog for `pieces`, which starts with the distance of their track system or else of the
    /// scale.
    pub(crate) fn new(
        state: &ProjectState,
        pieces: &BTreeSet<ObjectId>,
        translator: &Translator,
    ) -> Self {
        let systems = system_distances(state, pieces, translator);
        let settings = state.project.settings();
        let standard = standard_distances(settings);
        let distance = standard.first().map(|known| known.distance);
        let own = systems.first().map(|(_, distance)| *distance);
        Self {
            beside: Beside {
                side: Side::Left,
                distance: own.or(distance).unwrap_or(DISTANCE),
                count: 1,
            },
            systems,
            curves: Vec::new(),
        }
    }

    /// The track that the user would get now.
    pub(crate) fn curves(&self) -> &[Curve] {
        &self.curves
    }

    /// Shows the dialog until the user lays the track.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        form: MeasureForm<'_>,
        given: Given<'_>,
    ) -> DialogOutcome<Edit> {
        let translator = form.translator;
        let title = translator.text(MessageId::new("parallel-title"));
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let lay = translator.text(MessageId::new("parallel-lay"));
        let outcome = Dialog::new("parallel", &title, &cancel)
            .action(ActionKind::Default, &lay, ())
            .show(ui, form.kit, |ui| {
                self.fields(ui, form, given.project.settings());
                let laid = given.beside(self.beside);
                if laid.is_err() {
                    let error = translator.text(MessageId::new("parallel-too-far"));
                    Paragraph::new("error", &error)
                        .kind(ParagraphKind::Error)
                        .show(ui, form.kit);
                }
                self.curves = laid.unwrap_or_default();
            });
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) if self.curves.is_empty() => DialogOutcome::Open,
            DialogOutcome::Chosen(()) => DialogOutcome::Chosen(Edit::PlaceFree {
                curves: self.curves.clone(),
                layer: given.layer,
            }),
        }
    }

    fn fields(&mut self, ui: &mut Ui, form: MeasureForm<'_>, settings: &ProjectSettings) {
        let (kit, translator) = (form.kit, form.translator);
        let text = |id| translator.text(id).into_owned();
        let sides = [
            (text(MessageId::new("parallel-left")), Side::Left),
            (text(MessageId::new("parallel-right")), Side::Right),
        ];
        let hint = text(MessageId::new("parallel-side-hint"));
        let field = Choice::new(MessageId::new("parallel-side")).hint(Some(&hint));
        if let Some(side) = field.show(ui, (kit, translator), sides, self.beside.side) {
            self.beside.side = side;
        }

        let counts = (1..=MOST_TRACKS).map(|count| {
            let number = Number {
                value: f64::from(count),
                decimals: 0,
            };
            (translator.conventions().format_number(number), count)
        });
        let field = Choice::new(MessageId::new("parallel-count"));
        if let Some(count) = field.show(ui, (kit, translator), counts, self.beside.count) {
            self.beside.count = count;
        }

        self.standard_distance(ui, form, settings);
        let label = MessageId::new("parallel-distance");
        if let Some(distance) = form.show(ui, label, Some(self.beside.distance), DISTANCES) {
            self.beside.distance = distance;
        }
        let hint = text(MessageId::new("parallel-distance-hint"));
        Paragraph::new("distance-hint", &hint)
            .kind(ParagraphKind::Hint)
            .show(ui, kit);
    }

    /// The distances of the track systems and those of the standards for the scale of the Project.
    fn standard_distance(
        &mut self,
        ui: &mut Ui,
        form: MeasureForm<'_>,
        settings: &ProjectSettings,
    ) {
        let translator = form.translator;
        let standard = standard_distances(settings);
        let chosen = standard
            .iter()
            .find(|known| known.distance == self.beside.distance);
        let hint = chosen.map(|known| standard_text::origin(known.standard, translator));
        let known = standard
            .iter()
            .map(|known| (use_name(known, translator), known.distance));
        let known: Vec<_> = self.systems.iter().cloned().chain(known).collect();
        if known.is_empty() {
            return;
        }
        let own = translator.text(MessageId::new("parallel-own-distance"));
        let field = Choice::new(MessageId::new("parallel-place"))
            .hint(hint.as_deref())
            .no_choice(&own);
        let look = (form.kit, form.translator);
        if let Some(distance) = field.show(ui, look, known, self.beside.distance) {
            self.beside.distance = distance;
        }
    }
}

/// The distances of the standards for the scale of the Project; the first is the usual one.
fn standard_distances(settings: &ProjectSettings) -> Vec<TrackDistance> {
    let size = settings.scale().and_then(NominalSize::of);
    size.map_or_else(Vec::new, NominalSize::track_distances)
}

/// What a distance is for, with the standard that has it.
fn use_name(known: &TrackDistance, translator: &Translator) -> String {
    let id = match known.track_use {
        TrackUse::OpenLine => MessageId::new("parallel-open-line"),
        TrackUse::Station => MessageId::new("parallel-station"),
        TrackUse::Since1969 => MessageId::new("parallel-since-1969"),
        TrackUse::Since1920 => MessageId::new("parallel-since-1920"),
        TrackUse::Before1920 | _ => MessageId::new("parallel-before-1920"),
    };
    translator.text(id).into_owned()
}

/// The distance between tracks for which each track system of `pieces` is made, with its name.
fn system_distances(
    state: &ProjectState,
    pieces: &BTreeSet<ObjectId>,
    translator: &Translator,
) -> Vec<(String, Length)> {
    let (project, catalogue) = (&state.project, &state.catalogue);
    let pieces = pieces.iter().filter_map(|id| project.track().piece(*id));
    let articles: BTreeSet<_> = pieces.filter_map(|piece| piece.source.article()).collect();
    let articles = articles
        .into_iter()
        .filter_map(|id| project.whole_article(id, catalogue));
    let systems: BTreeSet<_> = articles
        .flat_map(|article| article.track.systems.iter().copied())
        .collect();
    let systems = systems.into_iter().filter_map(|id| catalogue.system(id));
    let distances = systems.filter_map(|system| {
        let distance = *system.track_spacing.known()?;
        let name = system.name(translator.tag())?;
        let arguments = Arguments::new().text("name", name);
        let label = translator.text_with(MessageId::new("parallel-system"), &arguments);
        DISTANCES.contains(&distance).then_some((label, distance))
    });
    distances.collect()
}

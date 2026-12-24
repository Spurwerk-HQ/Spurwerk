// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that lays track beside other track (R-TRK-3).

use std::collections::BTreeSet;
use std::ops::RangeInclusive;

use eframe::egui::Ui;
use spwk_catalogue::api::NominalSize;
use spwk_catalogue::api::TrackPlace;
use spwk_geometry::api::Curve;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Side;
use spwk_l10n::api::Number;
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

const DISTANCES: RangeInclusive<Length> =
    Length::from_millimetres(1.0)..=Length::from_millimetres(10_000.0);
/// The distance for a scale without a standard one.
const DISTANCE: Length = Length::from_millimetres(50.0);
const MOST_TRACKS: u32 = 12;

/// What the user has chosen so far.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ParallelDialog {
    beside: Beside,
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
    /// The dialog for a Project with these settings.
    pub(crate) fn new(settings: &ProjectSettings) -> Self {
        let size = settings.scale().and_then(NominalSize::of);
        let distance = size.and_then(|size| size.track_distance(TrackPlace::OpenLine));
        Self {
            beside: Beside {
                side: Side::Left,
                distance: distance.unwrap_or(DISTANCE),
                count: 1,
            },
        }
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
        let mut curves = None;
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
                curves = laid.ok();
            });
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => curves.map_or(DialogOutcome::Open, |curves| {
                let layer = given.layer;
                DialogOutcome::Chosen(Edit::PlaceFree { curves, layer })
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

    /// The distances that NEM 112 has for the scale of the Project.
    fn standard_distance(
        &mut self,
        ui: &mut Ui,
        form: MeasureForm<'_>,
        settings: &ProjectSettings,
    ) {
        let Some(size) = settings.scale().and_then(NominalSize::of) else {
            return;
        };
        let text = |id| form.translator.text(id).into_owned();
        let places = [
            (MessageId::new("parallel-open-line"), TrackPlace::OpenLine),
            (MessageId::new("parallel-station"), TrackPlace::Station),
        ];
        let known = places
            .into_iter()
            .filter_map(|(name, place)| Some((text(name), size.track_distance(place)?)));
        let known: Vec<_> = known.collect();
        if known.is_empty() {
            return;
        }
        let own = text(MessageId::new("parallel-own-distance"));
        let field = Choice::new(MessageId::new("parallel-place")).no_choice(&own);
        let look = (form.kit, form.translator);
        if let Some(distance) = field.show(ui, look, known, self.beside.distance) {
            self.beside.distance = distance;
        }
    }
}

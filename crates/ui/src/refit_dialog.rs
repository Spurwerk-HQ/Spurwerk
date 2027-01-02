// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialog that makes a straight run longer or shorter, or slides a turnout along its line
//! (R-TRK-22).

use std::collections::BTreeSet;
use std::ops::RangeInclusive;
use std::sync::Arc;

use eframe::egui::Ui;
use spwk_catalogue::api::Article;
use spwk_geometry::api::Curve;
use spwk_project::api::Command as Edit;
use spwk_project::api::CommandError;
use spwk_project::api::Project;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Refit;
use spwk_track::api::Refusal;
use spwk_track::api::Stock;
use spwk_ui_kit::api::ActionKind;
use spwk_ui_kit::api::Dialog;
use spwk_ui_kit::api::DialogOutcome;
use spwk_ui_kit::api::Paragraph;
use spwk_ui_kit::api::ParagraphKind;

use crate::choice::Choice;
use crate::measure_text::MeasureForm;
use crate::project_desk::ProjectState;
use crate::refusal_text;

const LENGTHS: RangeInclusive<Length> =
    Length::from_millimetres(1.0)..=Length::from_millimetres(4_000.0);
const DISTANCES: RangeInclusive<Length> =
    Length::from_millimetres(-2_000.0)..=Length::from_millimetres(2_000.0);

/// What gets another length.
#[derive(Clone, Debug)]
enum Target {
    /// A straight run of these pieces.
    Run(BTreeSet<ObjectId>),
    /// The track on both sides of this turnout.
    Turnout(ObjectId),
}

/// What the user has chosen so far.
#[derive(Debug)]
pub(crate) struct RefitDialog {
    target: Target,
    stock: Stock,
    /// The length or the distance that the user would like.
    wish: Length,
    /// What the track can do next to the wish, or why it cannot do anything.
    offers: Result<Vec<(Length, Refit)>, Refusal>,
    /// The offer that the user takes.
    chosen: Option<Length>,
    /// The track as the choice leaves it.
    curves: Vec<Curve>,
}

impl RefitDialog {
    /// The dialog for the length of a straight run, or `None` if `pieces` are none.
    pub(crate) fn of_run(state: &ProjectState, pieces: &BTreeSet<ObjectId>) -> Option<Self> {
        let wish = state.project.track().straight_length(pieces)?;
        Some(Self::new(state, Target::Run(pieces.clone()), wish))
    }

    /// The dialog for the place of `turnout` on its line.
    pub(crate) fn of_turnout(state: &ProjectState, turnout: ObjectId) -> Self {
        Self::new(state, Target::Turnout(turnout), Length::ZERO)
    }

    fn new(state: &ProjectState, target: Target, wish: Length) -> Self {
        let project = &state.project;
        let pieces = match &target {
            Target::Run(pieces) => pieces.clone(),
            Target::Turnout(turnout) => {
                let track = project.track();
                let beside = track.connections_of(*turnout);
                let beside = beside.map(|(_, other)| other.piece);
                beside.chain([*turnout]).collect()
            }
        };
        let mut dialog = Self {
            target,
            stock: stock_beside(state, &pieces),
            wish,
            offers: Ok(Vec::new()),
            chosen: None,
            curves: Vec::new(),
        };
        dialog.look(project);
        dialog
    }

    /// The track that the user would get now.
    pub(crate) fn curves(&self) -> &[Curve] {
        &self.curves
    }

    /// Finds what the track can do next to the wish, and takes the nearest of it.
    fn look(&mut self, project: &Project) {
        let track = project.track();
        self.offers = match &self.target {
            Target::Run(pieces) => {
                let offers = track.lengthenings(pieces, &self.stock, self.wish);
                offers.map(|offers| {
                    let offers = offers.into_iter();
                    offers.map(|offer| (offer.length, offer.refit)).collect()
                })
            }
            Target::Turnout(turnout) => {
                let gap = project.settings().tolerance().gap;
                let offers = track.slides(*turnout, &self.stock, self.wish, gap);
                offers.map(|offers| {
                    let offers = offers.into_iter();
                    offers.map(|offer| (offer.distance, offer.refit)).collect()
                })
            }
        };
        let offers = self.offers.iter().flatten().map(|(length, _)| *length);
        let distance = |length: &Length| (*length - self.wish).abs();
        self.chosen = offers.min_by(|one, other| distance(one).total_cmp(&distance(other)));
        self.show_choice(project);
    }

    fn show_choice(&mut self, project: &Project) {
        let refit = self.refit();
        self.curves = refit.map_or_else(Vec::new, |refit| refit.curves(project.track()));
    }

    fn refit(&self) -> Option<&Refit> {
        let mut offers = self.offers.iter().flatten();
        let (_, refit) = offers.find(|(length, _)| Some(*length) == self.chosen)?;
        Some(refit)
    }

    /// Shows the dialog until the user changes the track.
    pub(crate) fn show(
        &mut self,
        ui: &Ui,
        form: MeasureForm<'_>,
        project: &Project,
    ) -> DialogOutcome<Edit> {
        let translator = form.translator;
        let (title, apply) = match self.target {
            Target::Run(_) => (
                MessageId::new("lengthen-title"),
                MessageId::new("lengthen-apply"),
            ),
            Target::Turnout(_) => (MessageId::new("slide-title"), MessageId::new("slide-apply")),
        };
        let title = translator.text(title);
        let cancel = translator.text(MessageId::new("dialog-cancel"));
        let apply = translator.text(apply);
        let mut dialog = Dialog::new("refit", &title, &cancel);
        if self.chosen.is_some() {
            dialog = dialog.action(ActionKind::Default, &apply, ());
        }
        let outcome = dialog.show(ui, form.kit, |ui| self.fields(ui, form, project));
        match outcome {
            DialogOutcome::Open => DialogOutcome::Open,
            DialogOutcome::Cancelled => DialogOutcome::Cancelled,
            DialogOutcome::Chosen(()) => self.refit().map_or(DialogOutcome::Open, |refit| {
                DialogOutcome::Chosen(Edit::Refit(refit.clone()))
            }),
        }
    }

    fn fields(&mut self, ui: &mut Ui, form: MeasureForm<'_>, project: &Project) {
        let (kit, translator) = (form.kit, form.translator);
        let (wish, range, offers, hint) = match self.target {
            Target::Run(_) => (
                MessageId::new("lengthen-wish"),
                LENGTHS,
                MessageId::new("lengthen-offers"),
                MessageId::new("lengthen-hint"),
            ),
            Target::Turnout(_) => (
                MessageId::new("slide-wish"),
                DISTANCES,
                MessageId::new("slide-offers"),
                MessageId::new("slide-hint"),
            ),
        };
        if let Err(refusal) = &self.offers {
            let reason = refusal_text::refused(CommandError::Track(*refusal), translator);
            Paragraph::new("refused", &reason)
                .kind(ParagraphKind::Error)
                .show(ui, kit);
            return;
        }
        if let Some(length) = form.show(ui, wish, Some(self.wish), range) {
            self.wish = length;
            self.look(project);
        }
        let Some(chosen) = self.chosen else {
            let nothing = translator.text(MessageId::new("refit-nothing"));
            Paragraph::new("nothing", &nothing)
                .kind(ParagraphKind::Error)
                .show(ui, kit);
            return;
        };
        let lengths = self.offers.iter().flatten().map(|(length, _)| *length);
        let lengths =
            lengths.map(|length| (translator.length_with_unit(length, form.unit), length));
        let lengths: Vec<_> = lengths.collect();
        let hint = translator.text(hint);
        let field = Choice::new(offers).hint(Some(&hint));
        if let Some(length) = field.show(ui, (kit, translator), lengths, chosen) {
            self.chosen = Some(length);
            self.show_choice(project);
        }
    }
}

/// The straights that go with the articles of `pieces`.
fn stock_beside(state: &ProjectState, pieces: &BTreeSet<ObjectId>) -> Stock {
    let articles = articles_of(state, pieces);
    state.project.straights_like(&articles, &state.catalogue)
}

/// The articles of `pieces`, as far as everything about them is known.
pub(crate) fn articles_of(state: &ProjectState, pieces: &BTreeSet<ObjectId>) -> Vec<Arc<Article>> {
    let (project, catalogue) = (&state.project, &state.catalogue);
    let pieces = pieces.iter().filter_map(|id| project.track().piece(*id));
    let articles: BTreeSet<_> = pieces.filter_map(|piece| piece.source.article()).collect();
    let articles = articles.into_iter();
    let articles = articles.filter_map(|id| project.whole_article(id, catalogue));
    articles.map(Arc::clone).collect()
}

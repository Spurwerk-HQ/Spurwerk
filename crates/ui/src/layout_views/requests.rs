// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user wants in one view and gets in another.

use spwk_ui_canvas::api::PlanRequest;

use super::LayoutViews;
use crate::catalogue_panel::CatalogueRequest;
use crate::context_menu::PanelMenu;
use crate::cut_dialog::CutDialog;
use crate::docking::panel::Panel;
use crate::finding_list::FindingRequest;
use crate::project_desk::ProjectState;
use crate::view_request::ViewRequest;

impl LayoutViews {
    /// Does what the user wants in the plan or in the list of objects.
    pub(super) fn follow_request(
        &mut self,
        request: Option<PlanRequest>,
        panel: Panel,
        state: &ProjectState,
    ) {
        match request {
            Some(PlanRequest::Menu(place)) => self.menu = Some(PanelMenu { panel, place }),
            Some(PlanRequest::Edit(edit)) => self.requests.push(ViewRequest::Edit(edit)),
            Some(PlanRequest::Inspect) => {
                self.requests.push(ViewRequest::Enter(Panel::Inspector));
            }
            Some(PlanRequest::OpenFinding(row)) => {
                self.choose_finding(row, state);
                self.requests.push(ViewRequest::Enter(Panel::Findings));
            }
            Some(PlanRequest::Annotate(figure, place)) => {
                self.requests.push(ViewRequest::Annotate(figure, place));
            }
            Some(PlanRequest::CutArticle(piece, point)) => {
                self.requests
                    .push(ViewRequest::Cut(CutDialog { piece, point }));
            }
            Some(PlanRequest::FitIn {
                article,
                placement,
                line,
            }) => self
                .requests
                .push(ViewRequest::FitIn(article, placement, line)),
            Some(_) | None => {}
        }
    }

    pub(super) fn follow_finding(&mut self, request: Option<FindingRequest>, state: &ProjectState) {
        match request {
            Some(FindingRequest::Show(row)) => self.choose_finding(row, state),
            Some(FindingRequest::Enter(row)) => {
                self.choose_finding(row, state);
                self.requests.push(ViewRequest::Enter(Panel::TrackPlan));
            }
            None => {}
        }
    }

    pub(super) fn follow_catalogue(&mut self, request: Option<CatalogueRequest>) {
        match request {
            Some(CatalogueRequest::Take(article)) => {
                self.requests.push(ViewRequest::Place(article));
            }
            Some(CatalogueRequest::Describe(article)) => {
                self.requests.push(ViewRequest::Describe(article));
            }
            Some(CatalogueRequest::ShowDataSets) => self.requests.push(ViewRequest::ShowDataSets),
            None => {}
        }
    }

    /// Selects the pieces of a finding and brings its place into view.
    fn choose_finding(&mut self, row: usize, state: &ProjectState) {
        let Some(finding) = self.findings.choose(row) else {
            return;
        };
        let pieces = [finding.piece].into_iter().chain(finding.other);
        self.selection.replace(pieces, finding.piece);
        self.selection.keep_known(state.project.track());
        self.canvas.reveal(finding.place);
    }
}

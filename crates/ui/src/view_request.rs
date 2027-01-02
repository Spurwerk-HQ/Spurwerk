// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user wants beyond the views of the layout.

use std::sync::Arc;

use glam::DVec2;
use spwk_catalogue::api::Article;
use spwk_geometry::api::Placement;
use spwk_project::api::Command as Edit;
use spwk_shared_kernel::api::ObjectId;
use spwk_ui_canvas::api::Figure;

use crate::command::Command;
use crate::cut_dialog::CutDialog;
use crate::docking::panel::Panel;
use crate::parts_file::PartsFileRequest;
use crate::price_form::PriceForm;
use crate::vehicle_list::VehicleRequest;

/// What the user wants beyond the views.
#[derive(Clone, Debug)]
pub(crate) enum ViewRequest {
    /// Changes the Project.
    Edit(Edit),
    /// Goes on in another panel.
    Enter(Panel),
    /// Goes on in the plan with a piece of this article in hand.
    Place(Arc<Article>),
    /// Asks for the text of a new drawing object of this kind at this place.
    Annotate(Figure, DVec2),
    /// Shows everything that is known about this article.
    Describe(Arc<Article>),
    /// Goes to the imported data sets.
    ShowDataSets,
    /// Asks for the price of a part.
    Price(PriceForm),
    /// Asks for a list of parts, or puts the opened one away.
    PartsFile(PartsFileRequest),
    /// Adds, shows, changes or removes vehicles of the Collection.
    Vehicles(VehicleRequest),
    /// Asks whether to cut an article.
    Cut(CutDialog),
    /// Fits a turnout, which is held at this place, into the line of this piece.
    FitIn(Arc<Article>, Placement, ObjectId),
    /// Starts a command.
    Run(Command),
}

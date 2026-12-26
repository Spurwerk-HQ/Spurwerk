// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs that the user opens from the menus.

use spwk_geometry::api::Curve;
use spwk_ui_theme_tools::api::Gallery;

use crate::article_dialog::ArticleDialog;
use crate::cut_dialog::CutDialog;
use crate::drawing_dialog::DrawingDialog;
use crate::easement_dialog::EasementDialog;
use crate::join_dialog::JoinDialog;
use crate::parallel_dialog::ParallelDialog;
use crate::paste_dialog::PasteDialog;
use crate::refit_dialog::RefitDialog;
use crate::settings_dialog::SettingsDialog;
use crate::shape_dialog::ShapeDialog;
use crate::update_dialog::UpdateDialog;
use crate::vehicle_form::VehicleForm;

/// A dialog that stays open until the user closes it.
#[derive(Debug)]
pub(super) enum OpenDialog {
    /// The settings of the program.
    Settings(SettingsDialog),
    /// The settings of the Project.
    ProjectSettings,
    /// Track beside the selection.
    Parallel(ParallelDialog),
    /// The shape of new track or of the selected piece.
    Shape(ShapeDialog),
    /// The easement between the selected pieces.
    Easement(EasementDialog),
    /// A new drawing object or the selected one.
    Drawing(DrawingDialog),
    /// The details of an article.
    Article(ArticleDialog),
    /// Other versions of articles in use.
    Update(UpdateDialog),
    /// The track between two ends.
    Join(JoinDialog),
    /// The length of a run or the place of a turnout.
    Refit(RefitDialog),
    /// The question before an article is cut.
    Cut(CutDialog),
    /// A new vehicle of the Collection or the chosen one.
    Vehicle(Box<VehicleForm>),
    /// The question before pieces of another scale are pasted.
    Paste(PasteDialog),
    /// An example of every element.
    Gallery(Box<Gallery>),
}

impl OpenDialog {
    /// The track that the dialog would lay now.
    pub(super) fn preview(&self) -> &[Curve] {
        match self {
            Self::Parallel(dialog) => dialog.curves(),
            Self::Shape(dialog) => dialog.curves(),
            Self::Join(dialog) => dialog.curves(),
            Self::Refit(dialog) => dialog.curves(),
            Self::Settings(_)
            | Self::ProjectSettings
            | Self::Easement(_)
            | Self::Drawing(_)
            | Self::Article(_)
            | Self::Update(_)
            | Self::Cut(_)
            | Self::Vehicle(_)
            | Self::Paste(_)
            | Self::Gallery(_) => &[],
        }
    }
}

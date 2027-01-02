// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user copied (R-TRK-20).

use std::collections::BTreeSet;

use glam::DVec2;
use spwk_catalogue::api::ArticleId;
use spwk_geometry::api::Placement;
use spwk_l10n::api::Translator;
use spwk_project::api::Command as Edit;
use spwk_project::api::Copied;
use spwk_project::api::CopyError;
use spwk_shared_kernel::api::Angle;
use spwk_shared_kernel::api::ObjectId;
use spwk_shared_kernel::api::Scale;
use spwk_ui_canvas::api::object_name;

use crate::project_desk::ProjectState;

/// Copied objects, which stay when the user goes on to another Project.
#[derive(Debug, Default)]
pub(crate) struct Clipboard {
    held: Option<Held>,
}

#[derive(Debug)]
struct Held {
    copied: Copied,
    /// The scale of the Project that it was copied from, if that has one.
    scale: Option<Scale>,
    /// The Project that the next copies lie beside the last ones in.
    opening: u64,
    /// How many copies or originals lie there already.
    count: u32,
}

/// Whether the user knows that copies come from a Project of another scale.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScaleCheck {
    Needed,
    Answered,
}

/// What comes of pasting.
#[derive(Debug)]
pub(crate) enum Pasting {
    /// Copies go to this place, whose middle is worth showing.
    Edit { edit: Edit, middle: DVec2 },
    /// The pieces were copied in the first scale and the Project has the second one.
    OtherScale([Scale; 2]),
    /// The Project uses other versions of these articles.
    OtherVersion(BTreeSet<ArticleId>),
    /// Nothing was copied.
    Nothing,
}

impl Clipboard {
    pub(crate) const fn is_empty(&self) -> bool {
        self.held.is_none()
    }

    /// Copies `objects`; returns their names, one in each line, for the clipboard of the platform.
    ///
    /// # Errors
    ///
    /// The error says why they cannot be copied. What was copied before then stays.
    pub(crate) fn copy(
        &mut self,
        state: &ProjectState,
        objects: &BTreeSet<ObjectId>,
        translator: &Translator,
    ) -> Result<String, CopyError> {
        let project = &state.project;
        let copied = project.copy(objects, &state.catalogue)?;
        self.held = Some(Held {
            copied,
            scale: project.settings().scale(),
            opening: state.opening,
            count: 1,
        });
        let known = objects.iter().filter_map(|id| project.track().object(*id));
        let names = known.map(|object| object_name(project, object, translator));
        Ok(names.collect::<Vec<_>>().join("\n"))
    }

    /// Places copies on `layer`: where the originals lie, or beside them and earlier copies in
    /// steps of the grid.
    pub(crate) fn paste(
        &mut self,
        state: &ProjectState,
        layer: ObjectId,
        check: ScaleCheck,
    ) -> Pasting {
        let Some(held) = &mut self.held else {
            return Pasting::Nothing;
        };
        let project = &state.project;
        let articles = held.copied.articles.iter();
        let others = articles.filter(|article| !project.takes(article));
        let others: BTreeSet<_> = others.map(|article| article.id).collect();
        if !others.is_empty() {
            return Pasting::OtherVersion(others);
        }
        if check == ScaleCheck::Needed
            && let (Some(from), Some(to)) = (held.scale, project.settings().scale())
            && from != to
        {
            return Pasting::OtherScale([from, to]);
        }
        if held.opening != state.opening {
            held.opening = state.opening;
            held.count = 0;
        }
        let step = project.settings().grid_spacing().millimetres();
        let offset = (DVec2::X - DVec2::Y) * step * f64::from(held.count);
        held.count = held.count.saturating_add(1);
        let middle = held.copied.track.bounds();
        Pasting::Edit {
            middle: middle.map_or(offset, |bounds| bounds.centre() + offset),
            edit: Edit::Paste {
                copied: held.copied.clone(),
                movement: Placement::new(offset, Angle::ZERO),
                layer,
            },
        }
    }
}

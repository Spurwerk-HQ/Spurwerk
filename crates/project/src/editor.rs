// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Editing a Project with undo and redo.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::sync::Arc;

use glam::DVec2;
use spwk_attachment::api::Attachment;
use spwk_catalogue::api::Article;
use spwk_catalogue::api::ArticleId;
use spwk_catalogue::api::Catalogue;
use spwk_geometry::api::GeometryError;
use spwk_geometry::api::Placement;
use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Change;
use spwk_track::api::Counterpart;
use spwk_track::api::DrawingShape;
use spwk_track::api::Edit;
use spwk_track::api::Layer;
use spwk_track::api::NewPiece;
use spwk_track::api::NoteFile;
use spwk_track::api::Refusal;

use crate::article_update;
use crate::article_use::ArticleUse;
use crate::command::Command;
use crate::command::CommandError;
use crate::edit_summary::EditSummary;
use crate::project::Project;
use crate::settings::ProjectSettings;
use crate::step;
use crate::step::BothSides;
use crate::step::Changes;
use crate::step::Direction;
use crate::step::Step;

/// What a command did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    /// The changes of the track plan.
    pub track: Edit,
}

impl Outcome {
    /// The pieces and drawing objects that the command added.
    pub fn new_objects(&self) -> impl Iterator<Item = ObjectId> {
        self.track
            .changes()
            .iter()
            .filter_map(|change| match change {
                Change::Piece {
                    id, before: None, ..
                }
                | Change::Drawing {
                    id, before: None, ..
                } => Some(*id),
                Change::Piece { .. } | Change::Drawing { .. } | _ => None,
            })
    }
}

/// A Project with the history of its edits.
#[derive(Clone, Debug)]
pub struct Editor {
    project: Project,
    done: Vec<Step>,
    undone: Vec<Step>,
    /// The number of the last step made, which no other step gets.
    last_number: u64,
    /// The state that needs no saving, or `None` if every one does.
    saved: Option<u64>,
    last_id: ObjectId,
}

/// The number of the state before the first step.
const START: u64 = 0;

impl Editor {
    /// A Project as its file holds it, or an empty one, which needs no file yet.
    #[must_use]
    pub fn new(project: Project) -> Self {
        Self::with(project, Some(START))
    }

    /// A Project that holds something that no file does.
    #[must_use]
    pub fn recovered(project: Project) -> Self {
        Self::with(project, None)
    }

    fn with(project: Project, saved: Option<u64>) -> Self {
        Self {
            last_id: project.last_id(),
            project,
            done: Vec::new(),
            undone: Vec::new(),
            last_number: START,
            saved,
        }
    }

    /// The Project as it stands.
    #[must_use]
    pub const fn project(&self) -> &Project {
        &self.project
    }

    /// The number of the state, which returns when the state does.
    #[must_use]
    pub fn state(&self) -> u64 {
        self.done.last().map_or(START, |step| step.number)
    }

    /// Whether the Project holds something that no file does.
    #[must_use]
    pub fn is_changed(&self) -> bool {
        self.saved != Some(self.state())
    }

    /// Notes that a file holds the state with this number.
    pub const fn mark_saved(&mut self, state: u64) {
        self.saved = Some(state);
    }

    /// The edit that [`undo`](Self::undo) would undo.
    #[must_use]
    pub fn next_undo(&self) -> Option<EditSummary> {
        self.done.last().map(|step| step.summary)
    }

    /// The edit that [`redo`](Self::redo) would do again.
    #[must_use]
    pub fn next_redo(&self) -> Option<EditSummary> {
        self.undone.last().map(|step| step.summary)
    }

    /// Gives the pieces without a shape, also those of the history, the shapes that `catalogue`
    /// holds for them. That is no edit, because the file of the Project stays the same.
    pub fn resolve(&mut self, catalogue: &Catalogue) {
        self.project = self.project.resolved(catalogue);
        let articles = &self.project.articles;
        step::resolve(&mut self.done, Direction::Past, articles.clone(), catalogue);
        step::resolve(
            &mut self.undone,
            Direction::Future,
            articles.clone(),
            catalogue,
        );
    }

    /// Does what a command asks for, as one step of the history.
    ///
    /// # Errors
    ///
    /// The error says why the Project stays as it is.
    pub fn execute(&mut self, command: Command) -> Result<Outcome, CommandError> {
        let summary = EditSummary::of(&command);
        let mut changes = self.changes(command)?;
        changes.track = self.project.track.followed(changes.track);
        if changes.is_empty() {
            return Ok(Outcome::default());
        }
        if !changes.track.is_within_reach() {
            return Err(Refusal::OutOfRange.into());
        }
        if !self.project.track.has_room_for(&changes.track) {
            return Err(Refusal::Full.into());
        }
        self.last_number += 1;
        let step = Step {
            number: self.last_number,
            summary,
            changes,
        };
        step.changes.apply(&mut self.project);
        self.last_id = self.last_id.max(self.project.last_id());
        let outcome = Outcome {
            track: step.changes.track.clone(),
        };
        self.done.push(step);
        self.undone.clear();
        Ok(outcome)
    }

    /// Undoes the last edit; returns what that changed, or `None` if there is none.
    pub fn undo(&mut self) -> Option<Outcome> {
        let step = self.done.pop()?;
        let track = step.changes.revert(&mut self.project);
        self.undone.push(step);
        Some(Outcome { track })
    }

    /// Does the last undone edit again; returns what that changed, or `None` if there is none.
    pub fn redo(&mut self) -> Option<Outcome> {
        let step = self.undone.pop()?;
        step.changes.apply(&mut self.project);
        let track = step.changes.track.clone();
        self.done.push(step);
        Some(Outcome { track })
    }

    /// Places pieces of `articles`, numbered from `first_id` on.
    fn place(
        &mut self,
        pieces: Vec<NewPiece>,
        articles: &[Arc<Article>],
        first_id: ObjectId,
    ) -> Result<Edit, CommandError> {
        let tolerance = self.project.settings.tolerance();
        let edit = self.project.track.place(pieces, first_id, tolerance)?;
        self.use_articles(articles)?;
        Ok(edit)
    }

    fn changes(&mut self, command: Command) -> Result<Changes, CommandError> {
        let plan = &self.project.track;
        let tolerance = self.project.settings.tolerance();
        // IDs are never given again, so an undone piece cannot meet its successor.
        let new_id = self.last_id.next().ok_or(Refusal::Full);
        let edit = match command {
            Command::ChangeSettings(after) => return Ok(self.settings_changed(after)),
            Command::UpdateArticles(articles) => return self.articles_updated(&articles),
            Command::PlaceArticle {
                article,
                placement,
                layer,
            } => {
                let piece = NewPiece::of_article(&article, placement, layer);
                self.place(vec![piece], &[article], new_id?)?
            }
            Command::PlaceFlex {
                article,
                curve,
                layer,
            } => {
                let piece = NewPiece::flex(article.id, curve, layer);
                self.place(vec![piece], &[article], new_id?)?
            }
            Command::PlaceFree { curves, layer } => {
                let pieces = curves.into_iter().map(|curve| NewPiece::free(curve, layer));
                self.place(pieces.collect(), &[], new_id?)?
            }
            Command::PlaceMany { articles, pieces } => self.place(pieces, &articles, new_id?)?,
            Command::Paste {
                copied,
                movement,
                layer,
            } => {
                let edit = plan.paste(&copied.track, movement, layer, new_id?, tolerance)?;
                self.check_room(&copied.attachments)?;
                self.use_articles(&copied.articles)?;
                self.keep_attachments(copied.attachments);
                edit
            }
            Command::Attach { note, attachment } => self.attach(note, attachment)?,
            Command::Annotate { shape, layer } => {
                self.check_files(&shape)?;
                plan.annotate([shape], layer, new_id?)?
            }
            Command::Redraw { object, shape } => {
                self.check_files(&shape)?;
                plan.redraw(object, shape)?
            }
            Command::SetPurpose { object, purpose } => plan.set_purpose(object, purpose)?,
            Command::Ungroup(groups) => plan.ungroup(&groups, new_id?)?,
            Command::Remove(pieces) => plan.remove(&pieces)?,
            Command::Move { pieces, movement } => plan.move_pieces(&pieces, movement, tolerance)?,
            Command::Arrange(groups) => plan.move_groups(&groups, tolerance)?,
            Command::Mirror {
                pieces,
                movement,
                counterparts,
            } => self.mirror(&pieces, movement, counterparts)?,
            Command::Connect(one, other) => plan.connect(one, other, tolerance)?,
            Command::Disconnect(end) => plan.disconnect(end)?,
            Command::Insulate(end, insulation) => plan.insulate(end, insulation)?,
            Command::SetHeight(end, height) => plan.set_height(end, height)?,
            Command::ChangeBed { pieces, change } => plan.set_bed(&pieces, change)?,
            Command::Separate(pieces) => plan.separate(&pieces)?,
            Command::Bridge { ends, kind } => {
                let minimum = self.project.settings().minimum_radius();
                plan.bridge(ends, kind, new_id?, minimum, tolerance)?
            }
            Command::Split {
                piece,
                point,
                cutting,
            } => plan.split(piece, DVec2::from(point), new_id?, cutting)?,
            Command::Merge(end) => plan.merge(end)?,
            Command::Reshape { piece, curves } => plan.reshape(piece, curves, tolerance)?,
            Command::Refit(refit) => {
                let edit = plan.refit(&refit, new_id?, tolerance)?;
                self.use_articles(refit.articles())?;
                edit
            }
            Command::Ease { pieces, length } => {
                let joint = plan.eased_joint(&pieces);
                let joint = joint.ok_or(Refusal::Curve(GeometryError::NoEasement))?;
                plan.ease(&joint, length, new_id?)?
            }
            Command::SetLocked { pieces, is_locked } => plan.set_locked(&pieces, is_locked)?,
            Command::MoveToLayer { pieces, layer } => plan.move_to_layer(&pieces, layer)?,
            Command::AddLayer(name) => plan.put_layer(Layer::new(new_id?, name)),
            Command::ChangeLayer(layer) => {
                plan.layer(layer.id).ok_or(Refusal::UnknownLayer)?;
                plan.put_layer(layer)
            }
            Command::RemoveLayer(layer) => plan.remove_layer(layer)?,
        };
        Ok(edit.into())
    }

    fn mirror(
        &mut self,
        pieces: &BTreeSet<ObjectId>,
        movement: Placement,
        counterparts: BTreeMap<ArticleId, Arc<Article>>,
    ) -> Result<Edit, CommandError> {
        let known = counterparts.iter().map(|(id, article)| {
            let geometry = Arc::new(article.track.geometry.clone());
            let article = article.id;
            (*id, Counterpart { article, geometry })
        });
        let tolerance = self.project.settings.tolerance();
        let plan = &self.project.track;
        let edit = plan.mirror_pieces(pieces, movement, &known.collect(), tolerance)?;
        let articles: Vec<_> = counterparts.into_values().collect();
        self.use_articles(&articles)?;
        Ok(edit)
    }

    fn settings_changed(&self, after: ProjectSettings) -> Changes {
        let before = self.project.settings.clone();
        Changes {
            settings: (before != after).then_some(BothSides { before, after }),
            ..Changes::default()
        }
    }

    fn articles_updated(&self, articles: &[Arc<Article>]) -> Result<Changes, CommandError> {
        let changed = articles.iter().filter_map(|article| {
            let before = self.project.article(article.id)?.clone();
            let after = ArticleUse::of(article);
            (before != after).then_some(BothSides { before, after })
        });
        let tolerance = self.project.settings.tolerance();
        let shapes = article_update::shapes_of(articles);
        Ok(Changes {
            articles: changed.collect(),
            track: self.project.track.exchange(&shapes, tolerance)?,
            ..Changes::default()
        })
    }

    fn attach(&mut self, note: ObjectId, attachment: Attachment) -> Result<Edit, CommandError> {
        let plan = &self.project.track;
        let shape = plan.note_with_file(note, NoteFile::new(attachment.hash()));
        let edit = plan.redraw(note, shape.ok_or(Refusal::UnknownPiece)?)?;
        let attachments = vec![attachment];
        self.check_room(&attachments)?;
        self.keep_attachments(attachments);
        Ok(edit)
    }

    /// Checks that the file of the Project can hold `attachments` too.
    fn check_room(&self, attachments: &[Attachment]) -> Result<(), CommandError> {
        if self.project.takes_attachments(attachments) {
            Ok(())
        } else {
            Err(CommandError::TooManyFiles)
        }
    }

    /// Checks that the Project holds the files that `shape` names.
    fn check_files(&self, shape: &DrawingShape) -> Result<(), CommandError> {
        let mut files = shape.files().iter();
        if files.all(|file| self.project.attachment(file.content).is_some()) {
            Ok(())
        } else {
            Err(CommandError::UnknownFile)
        }
    }

    /// Keeps contents for as long as the Project is open, so that an undone edit finds them again.
    fn keep_attachments(&mut self, attachments: Vec<Attachment>) {
        let attachments = attachments.into_iter().map(|one| (one.hash(), one));
        self.project.attachments.extend(attachments);
    }

    /// Keeps what the Project needs of `articles`, all of them or none.
    fn use_articles(&mut self, articles: &[Arc<Article>]) -> Result<(), CommandError> {
        if !articles.iter().all(|article| self.project.takes(article)) {
            return Err(CommandError::OtherVersion);
        }
        let known = &mut self.project.articles;
        known.extend(
            articles
                .iter()
                .map(|article| (article.id, ArticleUse::of(article))),
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests;

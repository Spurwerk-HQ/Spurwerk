// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The objects that the user chose and the one that the keyboard acts on.

use std::collections::BTreeSet;

use spwk_shared_kernel::api::ObjectId;
use spwk_track::api::Object;
use spwk_track::api::TrackPlan;

/// What all views of a Project have selected together (design system 14 §4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    objects: BTreeSet<ObjectId>,
    focused: Option<ObjectId>,
}

impl Selection {
    /// The selected objects.
    #[must_use]
    pub const fn objects(&self) -> &BTreeSet<ObjectId> {
        &self.objects
    }

    /// The object that the keyboard acts on.
    #[must_use]
    pub const fn focused(&self) -> Option<ObjectId> {
        self.focused
    }

    /// Whether `object` is selected.
    #[must_use]
    pub fn contains(&self, object: ObjectId) -> bool {
        self.objects.contains(&object)
    }

    /// Whether something is selected and `plan` lets all of it be changed.
    #[must_use]
    pub fn is_editable(&self, plan: &TrackPlan) -> bool {
        !self.objects.is_empty() && self.objects.iter().all(|object| plan.is_editable(*object))
    }

    /// Moves the focus, but selects nothing.
    pub const fn focus(&mut self, object: ObjectId) {
        self.focused = Some(object);
    }

    /// Selects `object` alone and focuses it.
    pub fn choose(&mut self, object: ObjectId) {
        self.objects = BTreeSet::from([object]);
        self.focused = Some(object);
    }

    /// Selects `object` too, or no longer, and focuses it.
    pub fn toggle(&mut self, object: ObjectId) {
        if !self.objects.remove(&object) {
            self.objects.insert(object);
        }
        self.focused = Some(object);
    }

    /// Selects `objects` and nothing else, and focuses `focused`.
    pub fn replace(&mut self, objects: impl IntoIterator<Item = ObjectId>, focused: ObjectId) {
        self.objects = objects.into_iter().collect();
        self.focused = Some(focused);
    }

    /// Selects `objects` too.
    pub fn add(&mut self, objects: impl IntoIterator<Item = ObjectId>) {
        self.objects.extend(objects);
    }

    /// Selects those of `objects` that take input, and nothing else.
    pub fn choose_open(&mut self, plan: &TrackPlan, objects: &BTreeSet<ObjectId>) {
        let layers = plan.layers().iter();
        let open = layers.filter(|layer| layer.is_visible && !layer.is_locked);
        let open: BTreeSet<_> = open.map(|layer| layer.id).collect();
        let objects = objects.iter().filter_map(|id| plan.object(*id));
        let objects = objects.filter(|object| open.contains(&object.layer()));
        self.objects = objects.map(Object::id).collect();
    }

    /// Selects nothing; the focus stays.
    pub fn clear(&mut self) {
        self.objects.clear();
    }

    /// Forgets the objects that `plan` no longer has.
    pub fn keep_known(&mut self, plan: &TrackPlan) {
        self.objects.retain(|object| plan.object(*object).is_some());
        self.focused = self.focused.filter(|object| plan.object(*object).is_some());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_plan::piece_id;
    use crate::test_plan::three_layers;

    #[test]
    fn objects_that_are_gone_are_forgotten() {
        let gone = ObjectId::new(7).unwrap();
        let mut selection = Selection::default();
        selection.choose(gone);
        selection.keep_known(&TrackPlan::default());
        assert_eq!(selection, Selection::default());
    }

    #[test]
    fn pieces_on_hidden_and_locked_layers_stay_out() {
        let editor = three_layers();
        let project = editor.project();
        let mut selection = Selection::default();
        let pieces = project.track().pieces().map(|piece| piece.id).collect();
        selection.choose_open(project.track(), &pieces);
        assert_eq!(*selection.objects(), BTreeSet::from([piece_id(project, 0)]));
    }

    #[test]
    fn toggling_twice_leaves_only_the_focus() {
        let object = ObjectId::new(7).unwrap();
        let mut selection = Selection::default();
        selection.toggle(object);
        assert!(selection.contains(object));
        selection.toggle(object);
        assert!(selection.objects().is_empty());
        assert_eq!(selection.focused(), Some(object));
    }
}

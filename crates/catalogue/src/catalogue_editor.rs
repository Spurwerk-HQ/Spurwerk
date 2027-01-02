// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the user changes in the Catalogue, with undo and redo.

use std::mem;
use std::sync::Arc;

use crate::data_set::ImportedSet;
use crate::ids::DataSetId;

/// A change of what is imported.
#[derive(Clone, Debug)]
pub enum CatalogueCommand {
    /// Adds a data set as the latest one, or makes it the latest if it is there already.
    Import(Arc<ImportedSet>),
    /// Takes a data set out.
    RemoveImport(DataSetId),
}

/// What an edit of the Catalogue did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CatalogueEdit {
    /// It brought a data set.
    Import,
    /// It took one away.
    Removal,
}

/// The edits that can be taken back and done again.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CatalogueHistory {
    /// The edit that undo takes back.
    pub undo: Option<CatalogueEdit>,
    /// The edit that redo does again.
    pub redo: Option<CatalogueEdit>,
}

/// The imported data sets with the history of their edits since the start of the program.
#[derive(Clone, Debug, Default)]
pub struct CatalogueEditor {
    /// The latest last.
    imports: Vec<Arc<ImportedSet>>,
    undo: Vec<Step>,
    redo: Vec<Step>,
}

/// An edit with the data sets on its other side, which share their articles.
#[derive(Clone, Debug)]
struct Step {
    edit: CatalogueEdit,
    imports: Vec<Arc<ImportedSet>>,
}

impl CatalogueEditor {
    /// An editor of these data sets, the latest last, without a history.
    #[must_use]
    pub const fn new(imports: Vec<Arc<ImportedSet>>) -> Self {
        Self {
            imports,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// The data sets, the latest last.
    #[must_use]
    pub fn imports(&self) -> &[Arc<ImportedSet>] {
        &self.imports
    }

    /// What can be undone and done again.
    #[must_use]
    pub fn history(&self) -> CatalogueHistory {
        CatalogueHistory {
            undo: self.undo.last().map(|step| step.edit),
            redo: self.redo.last().map(|step| step.edit),
        }
    }

    /// Carries out `command`. One that changes nothing leaves no trace in the history.
    pub fn execute(&mut self, command: CatalogueCommand) {
        let (id, edit, added) = match command {
            CatalogueCommand::Import(set) => (set.id(), CatalogueEdit::Import, Some(set)),
            CatalogueCommand::RemoveImport(id) => (id, CatalogueEdit::Removal, None),
        };
        let others = self.imports.iter().filter(|set| set.id() != id);
        let imports: Vec<_> = others.map(Arc::clone).chain(added).collect();
        let ids = |sets: &[Arc<ImportedSet>]| sets.iter().map(|set| set.id()).collect::<Vec<_>>();
        if ids(&imports) == ids(&self.imports) {
            return;
        }
        let imports = mem::replace(&mut self.imports, imports);
        self.undo.push(Step { edit, imports });
        self.redo.clear();
    }

    /// Takes the last edit back, if there is one.
    pub fn undo(&mut self) {
        if let Some(step) = self.undo.pop() {
            let step = self.exchange(step);
            self.redo.push(step);
        }
    }

    /// Does the edit again that was taken back last, if there is one.
    pub fn redo(&mut self) {
        if let Some(step) = self.redo.pop() {
            let step = self.exchange(step);
            self.undo.push(step);
        }
    }

    /// Takes the data sets of `step`; returns the way back.
    fn exchange(&mut self, step: Step) -> Step {
        Step {
            edit: step.edit,
            imports: mem::replace(&mut self.imports, step.imports),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::origin::ThirdPartySource;

    fn set(version: &str) -> Arc<ImportedSet> {
        let source = ThirdPartySource {
            tool: "Example tool".to_owned(),
            collection: "Example H0".to_owned(),
            licence: None,
            version: version.to_owned(),
        };
        Arc::new(ImportedSet::new(source, []))
    }

    fn versions(editor: &CatalogueEditor) -> String {
        let imports = editor.imports().iter();
        imports.map(|set| set.source().version.as_str()).collect()
    }

    #[test]
    fn every_edit_is_taken_back_and_done_again_in_its_place() {
        let mut editor = CatalogueEditor::new(["1", "2", "3"].map(set).to_vec());
        assert_eq!(editor.history(), CatalogueHistory::default());
        editor.execute(CatalogueCommand::RemoveImport(set("2").id()));
        editor.execute(CatalogueCommand::Import(set("1")));
        editor.execute(CatalogueCommand::Import(set("4")));
        assert_eq!(versions(&editor), "314");
        for expected in ["31", "13", "123", "123"] {
            editor.undo();
            assert_eq!(versions(&editor), expected);
        }
        let redo = Some(CatalogueEdit::Removal);
        assert_eq!(editor.history(), CatalogueHistory { undo: None, redo });
        for expected in ["13", "31", "314", "314"] {
            editor.redo();
            assert_eq!(versions(&editor), expected);
        }
    }

    #[test]
    fn an_edit_that_changes_nothing_leaves_no_trace() {
        let mut editor = CatalogueEditor::new(vec![set("1")]);
        editor.execute(CatalogueCommand::Import(set("1")));
        editor.execute(CatalogueCommand::RemoveImport(set("2").id()));
        assert_eq!(editor.history(), CatalogueHistory::default());
    }

    #[test]
    fn a_new_edit_ends_what_could_be_done_again() {
        let mut editor = CatalogueEditor::default();
        editor.execute(CatalogueCommand::Import(set("1")));
        editor.undo();
        editor.execute(CatalogueCommand::Import(set("2")));
        let undo = Some(CatalogueEdit::Import);
        assert_eq!(editor.history(), CatalogueHistory { undo, redo: None });
    }
}

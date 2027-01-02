// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The prices of the user on the disk (R-BLD-1).

use std::sync::Arc;

use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_prices::api::PriceCommand;
use spwk_prices::api::PriceEditor;
use spwk_prices::api::PriceHistory;
use spwk_prices::api::PriceList;
use spwk_store_prices::api::PriceProblem;
use spwk_store_prices::api::PriceStore;
use spwk_ui::api::UnreadPrices;

use crate::file_problem::FileProblem;
use crate::log::event::Event;
use crate::log::event::Loggable;
use crate::log::logger::Logger;

impl Loggable for PriceProblem {}

/// A change of the prices that the user wants.
#[derive(Clone, Debug)]
pub(crate) enum PriceChange {
    Execute(PriceCommand),
    Undo,
    Redo,
}

/// The prices after a change.
#[derive(Clone, Debug)]
pub(crate) struct ChangedPrices {
    pub(crate) prices: Arc<PriceList>,
    pub(crate) history: PriceHistory,
}

/// Reads and changes the prices of the user.
pub(crate) struct PriceKeeper<'a> {
    files: &'a dyn FileService,
    /// `None` if the data root has no folder for prices.
    store: Option<PriceStore>,
    editor: PriceEditor,
}

impl<'a> PriceKeeper<'a> {
    /// Reads the prices in `folder`; also returns them, or that their file cannot be used.
    pub(crate) fn open(
        files: &'a dyn FileService,
        log: &Logger,
        folder: Option<FileLocation>,
    ) -> (Self, Result<Arc<PriceList>, UnreadPrices>) {
        let opened = folder.map(|folder| PriceStore::open(files, folder));
        let (store, prices, problem) = match opened {
            Some((store, prices, problem)) => (Some(store), prices, problem),
            None => (None, PriceList::default(), None),
        };
        let keeper = Self {
            files,
            store,
            editor: PriceEditor::new(prices),
        };
        let read = match problem {
            None => Ok(Arc::clone(keeper.prices())),
            Some(problem) => {
                let event = Event::warning("prices", "the prices were not read");
                log.record(event.with_cause(&problem));
                Err(UnreadPrices)
            }
        };
        (keeper, read)
    }

    pub(crate) const fn prices(&self) -> &Arc<PriceList> {
        self.editor.prices()
    }

    /// Changes the prices on the disk and returns the new ones.
    pub(crate) fn change(&mut self, change: PriceChange) -> Result<ChangedPrices, FileProblem> {
        let store = self.store.as_mut().ok_or(FileError::NotFound)?;
        let mut editor = self.editor.clone();
        match change {
            PriceChange::Execute(command) => editor.execute(command)?,
            PriceChange::Undo => editor.undo(),
            PriceChange::Redo => editor.redo(),
        }
        store.save(self.files, editor.prices())?;
        self.editor = editor;
        Ok(ChangedPrices {
            prices: Arc::clone(self.prices()),
            history: self.editor.history(),
        })
    }
}

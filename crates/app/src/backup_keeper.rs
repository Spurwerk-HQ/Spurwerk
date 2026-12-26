// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Backups of the user's data, each request on a thread of its own, because a disk may take its
//! time.

use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::TryRecvError;
use std::thread;

use spwk_backup::api::BackupFile;
use spwk_backup::api::Progress;
use spwk_ui::api::BackupAnswer;
use spwk_ui::api::BackupDesk;
use spwk_ui::api::BackupFailure;
use spwk_ui::api::BackupRequest;

use crate::backup_work::BackupPlaces;

/// What a thread found out.
#[derive(Debug)]
pub(crate) struct Outcome {
    pub(crate) answer: BackupAnswer,
    /// The backup from which can be restored now.
    pub(crate) opened: Option<BackupFile>,
}

/// Backs up the data root and restores into it.
#[derive(Debug)]
pub(crate) struct BackupKeeper {
    places: BackupPlaces,
    opened: Option<BackupFile>,
    progress: Arc<Progress>,
    result: Option<Receiver<Outcome>>,
}

impl BackupKeeper {
    pub(crate) fn new(places: BackupPlaces) -> Self {
        Self {
            places,
            opened: None,
            progress: Arc::default(),
            result: None,
        }
    }
}

impl BackupDesk for BackupKeeper {
    fn ask(&mut self, request: BackupRequest) {
        let (sender, result) = mpsc::channel();
        let before = self.result.replace(result);
        let places = self.places.clone();
        let opened = self.opened.take();
        self.progress = Arc::default();
        let progress = Arc::clone(&self.progress);
        // Without a thread the channel closes, which counts as a failure.
        let _started = thread::Builder::new()
            .name("backup".to_owned())
            .spawn(move || {
                // The one before may still be at work.
                let _outcome = before.map(|before| before.recv());
                let outcome = places.run(request, opened, &progress);
                // The program may be ending.
                let _received = sender.send(outcome);
            });
    }

    fn take_answer(&mut self) -> Option<BackupAnswer> {
        let outcome = match self.result.as_ref()?.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Outcome {
                answer: BackupAnswer::Failed(BackupFailure::Disk),
                opened: None,
            },
        };
        self.result = None;
        self.opened = outcome.opened;
        Some(outcome.answer)
    }

    fn percent(&self) -> u8 {
        self.progress.percent()
    }

    fn cancel(&mut self) {
        self.progress.cancel();
    }
}

#[cfg(test)]
mod tests;

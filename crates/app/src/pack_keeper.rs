// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Themes and languages of the user, each request on a thread of its own, because a disk may take
//! its time.

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::TryRecvError;
use std::thread;

use spwk_ports_platform::api::FileLocation;
use spwk_ui::api::InstalledPack;
use spwk_ui::api::PackAnswer;
use spwk_ui::api::PackDesk;
use spwk_ui::api::PackRequest;

use crate::pack_work;
use crate::pack_work::Memory;
use crate::pack_work::PackFailure;
use crate::pack_work::PackPlaces;
use crate::pack_work::ReadyPack;

/// What a thread found out.
#[derive(Debug)]
struct Outcome {
    answer: PackAnswer,
    /// The packs of the user, if they were read.
    installed: Option<Vec<InstalledPack>>,
    /// The pack that can be installed now.
    ready: Option<ReadyPack>,
    memory: Memory,
}

/// Keeps the packs in the data root.
#[derive(Debug)]
pub(crate) struct PackKeeper {
    places: PackPlaces,
    installed: Vec<InstalledPack>,
    ready: Option<ReadyPack>,
    memory: Memory,
    result: Option<Receiver<Outcome>>,
}

impl PackKeeper {
    /// Begins to read the packs, so that their present state is kept from the start.
    pub(crate) fn start(places: PackPlaces) -> Self {
        let mut keeper = Self {
            places,
            installed: Vec::new(),
            ready: None,
            memory: Memory::default(),
            result: None,
        };
        keeper.ask(PackRequest::Reload);
        keeper
    }
}

impl PackDesk for PackKeeper {
    fn installed(&self) -> &[InstalledPack] {
        &self.installed
    }

    fn ask(&mut self, request: PackRequest) {
        let (sender, result) = mpsc::channel();
        let before = self.result.replace(result);
        let places = self.places.clone();
        let ready = self.ready.take();
        let mut memory = self.memory.clone();
        // Without a thread the channel closes, which counts as a failure.
        let _started = thread::Builder::new()
            .name("packs".to_owned())
            .spawn(move || {
                // The one before may still be at work.
                if let Some(Ok(outcome)) = before.map(|before| before.recv()) {
                    memory = outcome.memory;
                }
                let outcome = run(&places, request, ready, &mut memory);
                let outcome = outcome.unwrap_or_else(|failure| failed(&failure));
                let outcome = Outcome { memory, ..outcome };
                // The program may be ending.
                let _received = sender.send(outcome);
            });
    }

    fn take_answer(&mut self) -> Option<PackAnswer> {
        let outcome = match self.result.as_ref()?.try_recv() {
            Ok(outcome) => outcome,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => Outcome {
                memory: self.memory.clone(),
                ..failed(&PackFailure::Program)
            },
        };
        self.result = None;
        if let Some(installed) = outcome.installed {
            self.installed = installed;
        }
        self.ready = outcome.ready;
        self.memory = outcome.memory;
        Some(outcome.answer)
    }
}

fn failed(failure: &PackFailure) -> Outcome {
    only(PackAnswer::Failed(failure.to_string()))
}

fn only(answer: PackAnswer) -> Outcome {
    Outcome {
        answer,
        installed: None,
        ready: None,
        memory: Memory::default(),
    }
}

fn run(
    places: &PackPlaces,
    request: PackRequest,
    ready: Option<ReadyPack>,
    memory: &mut Memory,
) -> Result<Outcome, PackFailure> {
    match request {
        PackRequest::Check(file) => {
            let (checked, ready) = places.check(&file, memory)?;
            return Ok(Outcome {
                ready,
                ..only(PackAnswer::Checked(checked))
            });
        }
        PackRequest::WriteTemplate(kind, folder) => {
            pack_work::write_template(kind, &folder)?;
            let name = FileLocation::name(&folder);
            return Ok(only(PackAnswer::TemplateWritten(name)));
        }
        PackRequest::Install => {
            let ready = ready.ok_or(PackFailure::NothingChecked)?;
            places.install(&ready)?;
        }
        PackRequest::Remove(kind, id) => places.remove(kind, &id)?,
        PackRequest::Reload => {}
    }
    let library = places.load(memory)?;
    Ok(Outcome {
        installed: Some(library.installed),
        ..only(PackAnswer::Loaded(Box::new(library.loaded)))
    })
}

#[cfg(test)]
mod tests;

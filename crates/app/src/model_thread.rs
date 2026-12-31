// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread that owns the open Projects, and the window's end of its channels (04 §5.4).

use std::collections::VecDeque;
use std::io;
use std::sync::Arc;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::RecvError;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::Sender;
use std::thread;
use std::thread::Scope;
use std::time::Duration;
use std::time::Instant;

use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Storage;
use spwk_project::api::Project;
use spwk_ui::api::ProjectDesk;
use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectRequest;
use spwk_ui::api::ProjectState;
use spwk_ui::api::Work;

use crate::catalogue_keeper::CatalogueKeeper;
use crate::collection_keeper::CollectionFolders;
use crate::collection_keeper::CollectionKeeper;
use crate::exporters::Exporters;
use crate::importers::Importers;
use crate::list_importers::ListImporters;
use crate::log::logger::Logger;
use crate::model::Message;
use crate::model::Model;
use crate::model::Reaction;
use crate::plan_checker;
use crate::price_keeper::PriceKeeper;
use crate::project_files::FileJob;
use crate::project_files::FileWorker;
use crate::project_files::Start;
use crate::session::VERSION_NAME;
use crate::vehicle_importers::VehicleImporters;
use crate::version_keeper::VersionKeeper;

/// What reads and writes the files of the user.
#[derive(Debug)]
pub(crate) struct Formats {
    pub(crate) storage: Box<dyn Storage<Scope = Project>>,
    pub(crate) exporters: Exporters,
    pub(crate) importers: Importers,
    pub(crate) lists: ListImporters,
    pub(crate) vehicles: VehicleImporters,
}

/// The folders that the program reads and writes, as far as they can be used.
#[derive(Debug, Default)]
pub(crate) struct Folders {
    /// Holds the user's part of the Catalogue.
    pub(crate) catalogue: Option<FileLocation>,
    /// Holds the prices of the user.
    pub(crate) prices: Option<FileLocation>,
    /// Holds the data sets that come with the program, if there are any.
    pub(crate) shipped: Option<FileLocation>,
    /// Holds earlier versions of Projects.
    pub(crate) versions: Option<FileLocation>,
    pub(crate) collection: CollectionFolders,
}

/// What the model thread tells the window after a message.
#[derive(Debug)]
struct Published {
    state: ProjectState,
    /// How many requests of the window are done or handed to the file thread.
    handled: u64,
    messages: Vec<ProjectMessage>,
}

/// The window's end; the threads finish what was asked for and end once it is dropped.
#[derive(Debug)]
pub(crate) struct ModelThread {
    requests: Sender<Message>,
    published: Receiver<Published>,
    asked: u64,
    handled: u64,
    state: ProjectState,
    messages: VecDeque<ProjectMessage>,
}

impl ModelThread {
    /// Starts the model thread, the thread of the checks and the file thread, which keeps its files in
    /// `folders`; `scope` ends only after the last file is written.
    pub(crate) fn start<'scope>(
        scope: &'scope Scope<'scope, '_>,
        files: &'scope dyn FileService,
        formats: Formats,
        folders: Folders,
        log: &'scope Logger,
    ) -> io::Result<Self> {
        let (requests, waiting) = mpsc::channel();
        let (window, published) = mpsc::channel();
        let (jobs, waiting_jobs) = mpsc::channel();
        let (checks, waiting_checks) = mpsc::channel();
        let (done, checked) = (requests.clone(), requests.clone());
        thread::Builder::new()
            .name("project files".to_owned())
            .spawn_scoped(scope, move || {
                let _end = FileThreadEnd(done.clone());
                let versions = VersionKeeper::open(files, log, folders.versions);
                let importers = formats.importers;
                let places = (folders.catalogue, folders.shipped);
                let (catalogue, unread) = CatalogueKeeper::open(files, log, importers, places);
                let (prices, read) = PriceKeeper::open(files, log, folders.prices);
                let (collection, found) =
                    CollectionKeeper::open(files, log, folders.collection, VERSION_NAME);
                let start = Start {
                    catalogue: catalogue.catalogue(),
                    unread,
                    prices: read,
                    collection: found,
                };
                let worker = FileWorker {
                    files,
                    storage: formats.storage,
                    exporters: formats.exporters,
                    log,
                    versions,
                    catalogue,
                    lists: formats.lists,
                    vehicles: formats.vehicles,
                    prices,
                    collection,
                };
                worker.work(start, &waiting_jobs, &done);
            })?;
        thread::Builder::new()
            .name("plan checks".to_owned())
            .spawn_scoped(scope, move || {
                plan_checker::work(&plan_checker::built_in(), &waiting_checks, &checked);
            })?;
        let others = Others {
            jobs,
            checks,
            window,
        };
        thread::Builder::new()
            .name("model".to_owned())
            .spawn_scoped(scope, move || run(&waiting, &others))?;
        Ok(Self {
            requests,
            published,
            asked: 0,
            handled: 0,
            state: ProjectState::default(),
            messages: VecDeque::new(),
        })
    }

    fn update(&mut self) {
        for published in self.published.try_iter() {
            self.state = published.state;
            self.handled = published.handled;
            self.messages.extend(published.messages);
        }
        if self.handled < self.asked {
            self.state.work = Work::Busy;
        }
    }
}

impl ProjectDesk for ModelThread {
    fn ask(&mut self, request: ProjectRequest) {
        self.asked += 1;
        // The thread ends only after this end of the channel.
        let _received = self.requests.send(Message::Request(request));
    }

    fn state(&mut self) -> &ProjectState {
        self.update();
        &self.state
    }

    fn take_message(&mut self) -> Option<ProjectMessage> {
        self.update();
        self.messages.pop_front()
    }
}

impl Drop for ModelThread {
    fn drop(&mut self) {
        // The other threads keep senders too, so the channel does not close by itself.
        let _received = self.requests.send(Message::End);
    }
}

/// Tells the model thread that the file thread ends, by a fault too.
#[derive(Debug)]
struct FileThreadEnd(Sender<Message>);

impl Drop for FileThreadEnd {
    fn drop(&mut self) {
        // Without a fault the model thread has ended before.
        let _received = self.0.send(Message::FilesLost);
    }
}

/// When the next version of the Project is due.
#[derive(Debug, Default)]
struct Schedule {
    interval: Option<Duration>,
    due: Option<Instant>,
}

impl Schedule {
    /// Takes over the interval of the user; a new one starts over.
    fn follow(&mut self, interval: Option<Duration>) {
        if interval != self.interval {
            self.interval = interval;
            self.due = interval.map(|interval| Instant::now() + interval);
        }
    }

    /// The next message, or `None` once a version is due.
    fn next(&mut self, waiting: &Receiver<Message>) -> Result<Option<Message>, RecvError> {
        let Some((due, interval)) = self.due.zip(self.interval) else {
            return waiting.recv().map(Some);
        };
        let now = Instant::now();
        if now < due {
            match waiting.recv_timeout(due - now) {
                Ok(message) => return Ok(Some(message)),
                Err(RecvTimeoutError::Disconnected) => return Err(RecvError),
                Err(RecvTimeoutError::Timeout) => {}
            }
        }
        self.due = Some(Instant::now() + interval);
        Ok(None)
    }
}

/// The ways to the threads that the model thread gives work or news.
#[derive(Debug)]
struct Others {
    jobs: Sender<FileJob>,
    checks: Sender<Arc<Project>>,
    window: Sender<Published>,
}

/// Handles messages in their order and publishes the state after each. In between, it hands over
/// versions of the open Projects whenever they are due.
fn run(waiting: &Receiver<Message>, others: &Others) {
    let mut model = Model::default();
    let mut schedule = Schedule::default();
    let mut handled = 0;
    while let Ok(message) = schedule.next(waiting) {
        let Reaction { jobs, messages } = match message {
            None => Reaction {
                jobs: model.autosave(),
                messages: Vec::new(),
            },
            Some(Message::Request(request)) => {
                handled += 1;
                model.request(request)
            }
            Some(Message::File(result, versions)) => model.file_done(*result, versions),
            Some(Message::Checked(project, findings)) => {
                model.checked(&project, findings);
                Reaction::default()
            }
            Some(Message::FilesLost) => model.files_lost(),
            Some(Message::End) => {
                // Changes are left only if the window ended without asking the user.
                for job in model.autosave() {
                    let _received = others.jobs.send(job);
                }
                return;
            }
        };
        schedule.follow(model.autosave_interval());
        for job in jobs {
            // Without the file thread its end is among the messages.
            let _received = others.jobs.send(job);
        }
        if let Some(project) = model.refresh() {
            // The thread of the checks ends only after this one.
            let _received = others.checks.send(project);
        }
        let published = Published {
            state: model.state(),
            handled,
            messages,
        };
        // The window may be gone while the last files are written.
        let _received = others.window.send(published);
    }
}

#[cfg(test)]
mod tests;

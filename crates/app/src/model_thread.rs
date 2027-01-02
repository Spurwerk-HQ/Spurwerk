// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The thread that owns the open Project, and the window's end of its channels (04 §5.4).

use std::collections::VecDeque;
use std::io;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::thread;
use std::thread::Scope;

use spwk_ports_platform::api::FileService;
use spwk_ports_storage::api::Storage;
use spwk_project::api::Project;
use spwk_ui::api::ProjectDesk;
use spwk_ui::api::ProjectMessage;
use spwk_ui::api::ProjectRequest;
use spwk_ui::api::ProjectState;
use spwk_ui::api::Work;

use crate::log::logger::Logger;
use crate::model::Message;
use crate::model::Model;
use crate::model::Reaction;
use crate::project_files;
use crate::project_files::FileJob;

/// What the model thread tells the window after a message.
#[derive(Debug)]
struct Published {
    state: ProjectState,
    /// How many requests of the window are done or handed to the file thread.
    handled: u64,
    message: Option<ProjectMessage>,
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
    /// Starts the model thread and the file thread; `scope` ends only after the last file is
    /// written.
    pub(crate) fn start<'scope>(
        scope: &'scope Scope<'scope, '_>,
        files: &'scope dyn FileService,
        mut storage: Box<dyn Storage<Scope = Project>>,
        log: &'scope Logger,
    ) -> io::Result<Self> {
        let (requests, waiting) = mpsc::channel();
        let (window, published) = mpsc::channel();
        let (jobs, waiting_jobs) = mpsc::channel();
        let done = requests.clone();
        thread::Builder::new()
            .name("project files".to_owned())
            .spawn_scoped(scope, move || {
                project_files::work(files, storage.as_mut(), log, &waiting_jobs, &done);
            })?;
        thread::Builder::new()
            .name("model".to_owned())
            .spawn_scoped(scope, move || run(&waiting, &jobs, &window))?;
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
            self.messages.extend(published.message);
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
        // The file thread keeps a sender too, so the channel does not close by itself.
        let _received = self.requests.send(Message::End);
    }
}

/// Handles messages in their order and publishes the state after each.
fn run(waiting: &Receiver<Message>, jobs: &Sender<FileJob>, window: &Sender<Published>) {
    let mut model = Model::default();
    let mut handled = 0;
    for message in waiting {
        let Reaction { job, message } = match message {
            Message::Request(request) => {
                handled += 1;
                model.request(request)
            }
            Message::File(result) => model.file_done(result),
            Message::End => return,
        };
        if let Some(job) = job {
            // The file thread ends only after this one.
            let _received = jobs.send(job);
        }
        let published = Published {
            state: model.state(),
            handled,
            message,
        };
        // The window may be gone while the last files are written.
        let _received = window.send(published);
    }
}

#[cfg(test)]
mod tests;

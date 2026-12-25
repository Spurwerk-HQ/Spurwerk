// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Asking the user for files on a thread of its own, so that the window never waits for a dialog.

use std::io;
use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::sync::mpsc::TryRecvError;
use std::thread;

use spwk_platform_native::api::FileDialogs;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FileChooser;
use spwk_ports_platform::api::FileQuestion;
use spwk_ui::api::Window;

/// Hands questions to the thread that shows the dialogs.
#[derive(Debug)]
pub(crate) struct FileChooserThread {
    questions: Sender<FileQuestion>,
    answers: Receiver<FileAnswer>,
}

impl FileChooserThread {
    /// Starts the thread for the dialogs of the platform, which belong to the window that the
    /// returned function gets.
    pub(crate) fn for_platform() -> io::Result<(Self, impl FnOnce(&Window) + 'static)> {
        let (window, opened) = mpsc::channel();
        let chooser = Self::start(opened)?;
        let connect = move |main: &Window| {
            let dialogs = FileDialogs::new(main);
            // Without the thread the chooser says that there are no dialogs.
            let _received = window.send(move |question: &FileQuestion| dialogs.choose(question));
        };
        Ok((chooser, connect))
    }
    /// Starts the thread, which gets its way to `choose` once there is a window for the dialogs.
    ///
    /// The thread may outlive the window, because a dialog may.
    fn start<F>(choose: Receiver<F>) -> io::Result<Self>
    where
        F: Fn(&FileQuestion) -> FileAnswer + Send + 'static,
    {
        let (questions, asked) = mpsc::channel();
        let (answered, answers) = mpsc::channel();
        thread::Builder::new()
            .name("file dialogs".to_owned())
            .spawn(move || run(&choose, &asked, &answered))?;
        Ok(Self { questions, answers })
    }
}

impl FileChooser for FileChooserThread {
    fn ask(&mut self, question: FileQuestion) {
        // Without the thread the channel of the answers is closed too, which `answer` tells.
        let _received = self.questions.send(question);
    }

    fn answer(&mut self) -> FileAnswer {
        match self.answers.try_recv() {
            Ok(answer) => answer,
            Err(TryRecvError::Empty) => FileAnswer::Waiting,
            Err(TryRecvError::Disconnected) => FileAnswer::Failed,
        }
    }
}

/// Answers every question until the window is gone.
fn run<F>(choose: &Receiver<F>, asked: &Receiver<FileQuestion>, answered: &Sender<FileAnswer>)
where
    F: Fn(&FileQuestion) -> FileAnswer,
{
    let Ok(choose) = choose.recv() else {
        return;
    };
    for question in asked {
        if answered.send(choose(&question)).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;
    use std::time::Instant;

    use spwk_ports_platform::api::FilePurpose;

    use super::*;

    const PATIENCE: Duration = Duration::from_secs(10);

    fn question() -> FileQuestion {
        FileQuestion {
            purpose: FilePurpose::Folder,
            title: "Folder with Projects".to_owned(),
        }
    }

    /// Asks as often as the window does until there is an answer.
    fn wait(chooser: &mut FileChooserThread) -> FileAnswer {
        let start = Instant::now();
        loop {
            let answer = chooser.answer();
            if answer != FileAnswer::Waiting {
                return answer;
            }
            assert!(start.elapsed() < PATIENCE, "no answer");
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    fn the_window_goes_on_while_a_dialog_is_open() {
        let (close, closed) = mpsc::channel();
        let (window, opened) = mpsc::channel();
        let mut chooser = FileChooserThread::start(opened).unwrap();
        chooser.ask(question());
        assert_eq!(chooser.answer(), FileAnswer::Waiting);
        let choose = move |_: &FileQuestion| closed.recv().unwrap();
        window.send(choose).unwrap();
        assert_eq!(chooser.answer(), FileAnswer::Waiting);
        close.send(FileAnswer::Cancelled).unwrap();
        assert_eq!(wait(&mut chooser), FileAnswer::Cancelled);
        chooser.ask(question());
        close.send(FileAnswer::Failed).unwrap();
        assert_eq!(wait(&mut chooser), FileAnswer::Failed);
    }

    #[test]
    fn without_a_window_there_is_no_dialog() {
        let (window, opened) = mpsc::channel::<fn(&FileQuestion) -> FileAnswer>();
        let mut chooser = FileChooserThread::start(opened).unwrap();
        drop(window);
        chooser.ask(question());
        assert_eq!(wait(&mut chooser), FileAnswer::Failed);
    }
}

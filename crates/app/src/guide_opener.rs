// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening the user guide on a thread of its own, so that the window never waits for the browser.

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::TryRecvError;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use spwk_l10n::api::SOURCE_LANGUAGE;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileOpener;
use spwk_ports_platform::api::OpenError;
use spwk_ui::api::Guide;
use spwk_ui::api::GuideFailure;
use spwk_ui::api::GuideState;
use spwk_ui::api::GuideTopic;

/// How long the platform may take to refuse. Some take the page over and answer only once the
/// browser ends.
const PATIENCE: Duration = Duration::from_secs(10);

/// Finds the page for a topic in the guide of this installation and hands it to the browser.
#[derive(Debug)]
pub(crate) struct GuideOpener {
    /// The folder with one folder per language.
    folder: Option<FileLocation>,
    opener: &'static dyn FileOpener,
    attempt: Option<Attempt>,
}

#[derive(Debug)]
struct Attempt {
    result: Receiver<Result<(), GuideFailure>>,
    since: Instant,
}

impl GuideOpener {
    pub(crate) const fn new(folder: Option<FileLocation>, opener: &'static dyn FileOpener) -> Self {
        Self {
            folder,
            opener,
            attempt: None,
        }
    }
}

impl Guide for GuideOpener {
    fn open(&mut self, topic: GuideTopic, language: &str) {
        let (done, result) = mpsc::channel();
        let since = Instant::now();
        self.attempt = Some(Attempt { result, since });
        let pages = pages(self.folder.as_ref(), topic, language);
        let opener = self.opener;
        // The thread may outlive the window, because the browser may. Without a thread the
        // channel closes, which counts as a failure.
        let _started = thread::Builder::new()
            .name("guide".to_owned())
            .spawn(move || {
                // The window that would show the result may be gone.
                let _received = done.send(open_first(opener, &pages));
            });
    }

    fn state(&mut self) -> GuideState {
        let Some(attempt) = &self.attempt else {
            return GuideState::Opened;
        };
        let state = match attempt.result.try_recv() {
            Ok(Err(failure)) => GuideState::Failed(failure),
            Err(TryRecvError::Disconnected) => GuideState::Failed(GuideFailure::Missing),
            Err(TryRecvError::Empty) if attempt.since.elapsed() < PATIENCE => GuideState::Opening,
            Ok(Ok(())) | Err(TryRecvError::Empty) => GuideState::Opened,
        };
        if state != GuideState::Opening {
            self.attempt = None;
        }
        state
    }
}

/// Opens the first page that exists.
fn open_first(opener: &dyn FileOpener, pages: &[FileLocation]) -> Result<(), GuideFailure> {
    for page in pages {
        match opener.open(page) {
            Ok(()) => return Ok(()),
            Err(OpenError::NotFound) => {}
            Err(_) => {
                let page = page.as_path().display().to_string();
                return Err(GuideFailure::NotOpened(page));
            }
        }
    }
    Err(GuideFailure::Missing)
}

/// The page for `topic` in the language itself, in its general form and in English.
fn pages(folder: Option<&FileLocation>, topic: GuideTopic, language: &str) -> Vec<FileLocation> {
    let general = language.split('-').next().unwrap_or(language);
    let folders = [language, general, SOURCE_LANGUAGE];
    let page = page(topic);
    let folder = folder.into_iter();
    folder
        .flat_map(|folder| folders.map(|name| folder.join(name).join(page)))
        .collect()
}

/// The page that leads to the section about `topic`; its name is part of the guide's `book.toml`.
const fn page(topic: GuideTopic) -> &'static str {
    match topic {
        GuideTopic::Project => "help-project.html",
        GuideTopic::ProjectSettings => "help-project-settings.html",
        GuideTopic::Plan => "help-plan.html",
        GuideTopic::Settings => "help-settings.html",
        GuideTopic::Data => "help-data.html",
        GuideTopic::Workbench | _ => "help-workbench.html",
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use spwk_testkit::api::TestFolder;

    use super::*;

    /// Leaves a mark beside every page that it opens, and refuses pages that say "no".
    #[derive(Debug)]
    struct MarkingOpener;

    impl FileOpener for MarkingOpener {
        fn open(&self, file: &FileLocation) -> Result<(), OpenError> {
            let Ok(content) = fs::read_to_string(file.as_path()) else {
                return Err(OpenError::NotFound);
            };
            if content == "no" {
                return Err(OpenError::NotOpened);
            }
            fs::write(file.as_path().with_extension("opened"), "").unwrap();
            Ok(())
        }
    }

    fn write_page(folder: &TestFolder, language: &str, page: &str, content: &str) {
        let language = folder.location(language);
        fs::create_dir_all(language.as_path()).unwrap();
        fs::write(language.join(page).as_path(), content).unwrap();
    }

    fn finish(guide: &mut GuideOpener) -> GuideState {
        loop {
            let state = guide.state();
            if state != GuideState::Opening {
                return state;
            }
            thread::yield_now();
        }
    }

    #[test]
    fn opens_the_page_in_the_language_or_in_english() {
        for (language, folder_name) in [
            ("de-AT", "de"),
            ("de-DE", "de"),
            ("en-GB", "en-GB"),
            ("nl-NL", "en-GB"),
        ] {
            let folder = TestFolder::new();
            write_page(&folder, "de", "help-data.html", "yes");
            write_page(&folder, "en-GB", "help-data.html", "yes");
            let mut guide = GuideOpener::new(Some(folder.location("")), &MarkingOpener);
            guide.open(GuideTopic::Data, language);
            assert_eq!(finish(&mut guide), GuideState::Opened);
            let mark = folder.location(folder_name).join("help-data.opened");
            assert!(mark.as_path().is_file(), "{language}");
        }
    }

    #[test]
    fn tells_why_no_page_opened() {
        let folder = TestFolder::new();
        for place in [None, Some(folder.location(""))] {
            let mut guide = GuideOpener::new(place, &MarkingOpener);
            guide.open(GuideTopic::Workbench, "en-GB");
            let expected = GuideState::Failed(GuideFailure::Missing);
            assert_eq!(finish(&mut guide), expected);
        }
        write_page(&folder, "en-GB", "help-workbench.html", "no");
        let mut guide = GuideOpener::new(Some(folder.location("")), &MarkingOpener);
        guide.open(GuideTopic::Workbench, "en-GB");
        let state = finish(&mut guide);
        assert!(
            matches!(&state, GuideState::Failed(GuideFailure::NotOpened(page))
                if page.ends_with("help-workbench.html")),
            "{state:?}"
        );
    }

    #[test]
    fn every_topic_has_a_page_in_the_guide() {
        let book = include_str!("../../../docs/user/book.toml");
        for topic in [
            GuideTopic::Workbench,
            GuideTopic::Project,
            GuideTopic::ProjectSettings,
            GuideTopic::Plan,
            GuideTopic::Settings,
            GuideTopic::Data,
        ] {
            assert!(book.contains(page(topic)), "{topic:?}");
        }
    }
}

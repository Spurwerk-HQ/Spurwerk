// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Opening pages on a thread of its own, so that the window never waits for the browser.

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::TryRecvError;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use spwk_l10n::api::SOURCE_LANGUAGE;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::OpenError;
use spwk_ports_platform::api::Opener;
use spwk_ui::api::Browser;
use spwk_ui::api::GuideTopic;
use spwk_ui::api::Page;
use spwk_ui::api::PageFailure;
use spwk_ui::api::PageState;

/// How long the platform may take to refuse. Some take the page over and answer only once the
/// browser ends.
const PATIENCE: Duration = Duration::from_secs(10);

/// Hands pages to the browser that the user has chosen on the platform.
#[derive(Debug)]
pub(crate) struct SystemBrowser {
    /// The folder of the guide with one folder per language.
    guide: Option<FileLocation>,
    opener: &'static dyn Opener,
    attempt: Option<Attempt>,
}

#[derive(Debug)]
struct Attempt {
    result: Receiver<Result<(), PageFailure>>,
    since: Instant,
    /// What the user is told when no thread could try it.
    not_tried: PageFailure,
}

impl SystemBrowser {
    pub(crate) const fn new(guide: Option<FileLocation>, opener: &'static dyn Opener) -> Self {
        Self {
            guide,
            opener,
            attempt: None,
        }
    }

    /// Runs `open` on a thread that may outlive the window, because the browser may.
    fn attempt(
        &mut self,
        not_tried: PageFailure,
        open: impl FnOnce(&dyn Opener) -> Result<(), PageFailure> + Send + 'static,
    ) {
        let (done, result) = mpsc::channel();
        self.attempt = Some(Attempt {
            result,
            since: Instant::now(),
            not_tried,
        });
        let opener = self.opener;
        // Without a thread the channel closes, which counts as a failure.
        let _started = thread::Builder::new()
            .name("browser".to_owned())
            .spawn(move || {
                // The window that would show the result may be gone.
                let _received = done.send(open(opener));
            });
    }
}

impl Browser for SystemBrowser {
    fn open(&mut self, page: Page) {
        match page {
            Page::Guide { topic, language } => {
                let pages = pages(self.guide.as_ref(), topic, &language);
                self.attempt(PageFailure::NoGuide, move |opener| {
                    open_first(opener, &pages)
                });
            }
            Page::Web(address) => {
                let failure = PageFailure::WebNotOpened(address.clone());
                self.attempt(failure.clone(), move |opener| {
                    opener.open_page(&address).or(Err(failure))
                });
            }
        }
    }

    fn state(&mut self) -> PageState {
        let Some(attempt) = &self.attempt else {
            return PageState::Opened;
        };
        let state = match attempt.result.try_recv() {
            Ok(Err(failure)) => PageState::Failed(failure),
            Err(TryRecvError::Disconnected) => PageState::Failed(attempt.not_tried.clone()),
            Err(TryRecvError::Empty) if attempt.since.elapsed() < PATIENCE => PageState::Opening,
            Ok(Ok(())) | Err(TryRecvError::Empty) => PageState::Opened,
        };
        if state != PageState::Opening {
            self.attempt = None;
        }
        state
    }
}

/// Opens the first page of the guide that exists.
fn open_first(opener: &dyn Opener, pages: &[FileLocation]) -> Result<(), PageFailure> {
    for page in pages {
        match opener.open_file(page) {
            Ok(()) => return Ok(()),
            Err(OpenError::NotFound) => {}
            Err(_) => {
                let page = page.as_path().display().to_string();
                return Err(PageFailure::GuideNotOpened(page));
            }
        }
    }
    Err(PageFailure::NoGuide)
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
        GuideTopic::ProjectFiles => "help-project-files.html",
        GuideTopic::Versions => "help-versions.html",
        GuideTopic::ImportedLayouts => "help-imported-layouts.html",
        GuideTopic::Plan => "help-plan.html",
        GuideTopic::Placing => "help-placing.html",
        GuideTopic::FreeTrack => "help-free-track.html",
        GuideTopic::Easements => "help-easements.html",
        GuideTopic::Drawing => "help-drawing.html",
        GuideTopic::Joining => "help-joining.html",
        GuideTopic::StraightTrack => "help-straight-track.html",
        GuideTopic::Objects => "help-objects.html",
        GuideTopic::Moving => "help-moving.html",
        GuideTopic::Values => "help-values.html",
        GuideTopic::Layers => "help-layers.html",
        GuideTopic::Findings => "help-findings.html",
        GuideTopic::Imports => "help-imports.html",
        GuideTopic::ArticleDetails => "help-article-details.html",
        GuideTopic::MissingArticles => "help-missing-articles.html",
        GuideTopic::ArticleUpdates => "help-article-updates.html",
        GuideTopic::Parts => "help-parts.html",
        GuideTopic::PartsFile => "help-parts-file.html",
        GuideTopic::Prices => "help-prices.html",
        GuideTopic::Collection => "help-collection.html",
        GuideTopic::Export => "help-export.html",
        GuideTopic::Settings => "help-settings.html",
        GuideTopic::Packs => "help-packs.html",
        GuideTopic::Backups => "help-backups.html",
        GuideTopic::Data => "help-data.html",
        GuideTopic::Workbench | _ => "help-workbench.html",
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use spwk_shared_kernel::api::WebAddress;
    use spwk_testkit::api::TestFolder;

    use super::*;

    /// Leaves a mark beside every page that it opens, and refuses pages that say "no".
    #[derive(Debug)]
    struct MarkingOpener;

    impl Opener for MarkingOpener {
        fn open_file(&self, file: &FileLocation) -> Result<(), OpenError> {
            let Ok(content) = fs::read_to_string(file.as_path()) else {
                return Err(OpenError::NotFound);
            };
            if content == "no" {
                return Err(OpenError::NotOpened);
            }
            fs::write(file.as_path().with_extension("opened"), "").unwrap();
            Ok(())
        }

        fn open_page(&self, page: &WebAddress) -> Result<(), OpenError> {
            let is_known = page.as_str().starts_with("https://example.org");
            if is_known {
                Ok(())
            } else {
                Err(OpenError::NotOpened)
            }
        }
    }

    fn write_page(folder: &TestFolder, language: &str, page: &str, content: &str) {
        let language = folder.location(language);
        fs::create_dir_all(language.as_path()).unwrap();
        fs::write(language.join(page).as_path(), content).unwrap();
    }

    fn guide_page(topic: GuideTopic, language: &str) -> Page {
        let language = language.to_owned();
        Page::Guide { topic, language }
    }

    fn finish(browser: &mut SystemBrowser) -> PageState {
        loop {
            let state = browser.state();
            if state != PageState::Opening {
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
            let mut browser = SystemBrowser::new(Some(folder.location("")), &MarkingOpener);
            browser.open(guide_page(GuideTopic::Data, language));
            assert_eq!(finish(&mut browser), PageState::Opened);
            let mark = folder.location(folder_name).join("help-data.opened");
            assert!(mark.as_path().is_file(), "{language}");
        }
    }

    #[test]
    fn tells_why_no_page_opened() {
        let folder = TestFolder::new();
        for place in [None, Some(folder.location(""))] {
            let mut browser = SystemBrowser::new(place, &MarkingOpener);
            browser.open(guide_page(GuideTopic::Workbench, "en-GB"));
            let expected = PageState::Failed(PageFailure::NoGuide);
            assert_eq!(finish(&mut browser), expected);
        }
        write_page(&folder, "en-GB", "help-workbench.html", "no");
        let mut browser = SystemBrowser::new(Some(folder.location("")), &MarkingOpener);
        browser.open(guide_page(GuideTopic::Workbench, "en-GB"));
        let state = finish(&mut browser);
        assert!(
            matches!(&state, PageState::Failed(PageFailure::GuideNotOpened(page))
                if page.ends_with("help-workbench.html")),
            "{state:?}"
        );
    }

    #[test]
    fn a_page_of_the_web_opens_or_is_named() {
        let mut browser = SystemBrowser::new(None, &MarkingOpener);
        let known = WebAddress::parse("https://example.org/signal").unwrap();
        browser.open(Page::Web(known));
        assert_eq!(finish(&mut browser), PageState::Opened);
        let unknown = WebAddress::parse("https://example.net").unwrap();
        browser.open(Page::Web(unknown.clone()));
        let failure = PageFailure::WebNotOpened(unknown);
        assert_eq!(finish(&mut browser), PageState::Failed(failure));
    }

    #[test]
    fn every_topic_has_a_page_in_the_guide() {
        let book = include_str!("../../../docs/user/book.toml");
        for topic in [
            GuideTopic::Workbench,
            GuideTopic::Project,
            GuideTopic::ProjectSettings,
            GuideTopic::ProjectFiles,
            GuideTopic::Versions,
            GuideTopic::Plan,
            GuideTopic::Placing,
            GuideTopic::FreeTrack,
            GuideTopic::Easements,
            GuideTopic::Drawing,
            GuideTopic::Joining,
            GuideTopic::StraightTrack,
            GuideTopic::Objects,
            GuideTopic::Moving,
            GuideTopic::Values,
            GuideTopic::Layers,
            GuideTopic::Findings,
            GuideTopic::Imports,
            GuideTopic::ImportedLayouts,
            GuideTopic::ArticleDetails,
            GuideTopic::MissingArticles,
            GuideTopic::ArticleUpdates,
            GuideTopic::Parts,
            GuideTopic::PartsFile,
            GuideTopic::Prices,
            GuideTopic::Packs,
            GuideTopic::Backups,
            GuideTopic::Collection,
            GuideTopic::Export,
            GuideTopic::Settings,
            GuideTopic::Data,
        ] {
            assert!(book.contains(page(topic)), "{topic:?}");
        }
    }
}

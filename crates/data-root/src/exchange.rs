// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Exchanging whole sections for others, such as those of a backup (ADR-0015 rule 7).
//!
//! The new sections are laid down in a folder of their own. The next start puts them in the place of
//! the present ones before anything reads them, and keeps the present ones as the safety copy. A
//! crash in between is made good at the start after it.

use std::fs;
use std::io;
use std::io::ErrorKind;

use serde::Deserialize;
use serde::Serialize;
use spwk_ports_platform::api::ByteLimit;
use spwk_ports_platform::api::FileError;
use spwk_ports_platform::api::FileLocation;
use spwk_ports_platform::api::FileService;

use crate::data_root;
use crate::error::DataRootError;
use crate::error::Problem;
use crate::layout::Section;

/// The sections of a backup until the next start.
const INCOMING: &str = "restore";
/// The safety copies, each in a folder with its number.
const SAFETY_COPIES: &str = "safety-copies";
/// Says that an exchange is due.
const ORDER_FILE: &str = "restore.toml";
const ORDER_LIMIT: ByteLimit = ByteLimit::new(4096);

/// The sections that can be exchanged.
const SECTIONS: [Section; 6] = [
    Section::Settings,
    Section::Collection,
    Section::Catalogue,
    Section::Prices,
    Section::Languages,
    Section::Themes,
];

/// What a start found to exchange.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exchanged {
    /// Nothing was due.
    Nothing,
    /// The new sections are in place, and the ones before are the safety copy.
    Done,
    /// The disk did not allow it, so everything is as before.
    Failed,
}

/// Prepares exchanges in one data root. Only one part of the program may do so at a time.
#[derive(Clone, Debug)]
pub struct Exchanges {
    folder: FileLocation,
}

/// New sections that are not due yet. Without [`schedule`](Self::schedule) they never take effect.
#[derive(Debug)]
pub struct Incoming {
    folder: FileLocation,
    sections: Vec<Section>,
}

/// An exchange that is due.
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Order {
    /// The number of the safety copy to go back to, or none for the sections of a backup.
    safety_copy: Option<u32>,
    /// The number of the safety copy that comes out of it.
    next_safety_copy: u32,
    sections: Vec<String>,
}

impl Exchanges {
    pub(crate) const fn new(folder: FileLocation) -> Self {
        Self { folder }
    }

    /// Begins with new sections and gives up those of an exchange that is still due.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when the disk does not take them.
    pub fn begin(&self) -> Result<Incoming, DataRootError> {
        self.call_off()?;
        Ok(Incoming {
            folder: self.folder.clone(),
            sections: Vec::new(),
        })
    }

    /// Whether an exchange is due at the next start.
    #[must_use]
    pub fn is_due(&self) -> bool {
        self.folder.join(ORDER_FILE).as_path().exists()
    }

    /// Gives up an exchange that is due or was begun, with its new sections.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when the disk does not allow it.
    pub fn call_off(&self) -> Result<(), DataRootError> {
        let order = self.folder.join(ORDER_FILE);
        remove_order(&self.folder).map_err(|error| DataRootError::new(&order, error))?;
        let incoming = self.folder.join(INCOMING);
        remove_folder(&incoming).map_err(|error| DataRootError::new(&incoming, error))
    }

    /// Whether there is a safety copy to go back to.
    #[must_use]
    pub fn has_safety_copy(&self) -> bool {
        newest_safety_copy(&self.folder).is_some()
    }

    /// Has the next start bring back the safety copy; the present sections become the new one.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when there is no safety copy or the disk does not take the order.
    pub fn go_back(&self, files: &dyn FileService) -> Result<(), DataRootError> {
        let missing = || DataRootError::new(&self.folder, io::Error::from(ErrorKind::NotFound));
        let number = newest_safety_copy(&self.folder).ok_or_else(missing)?;
        let copy = safety_copy(&self.folder, number);
        let is_kept = |section: &Section| copy.join(section.folder_name()).as_path().is_dir();
        let sections: Vec<_> = SECTIONS.into_iter().filter(is_kept).collect();
        write_order(files, &self.folder, Some(number), &sections)
    }
}

impl Incoming {
    /// The empty folder for the new files of `section`.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when the folder cannot be made.
    pub fn section(&mut self, section: Section) -> Result<FileLocation, DataRootError> {
        let folder = self.folder.join(INCOMING).join(section.folder_name());
        data_root::create(folder.as_path()).map_err(|error| DataRootError::new(&folder, error))?;
        self.sections.push(section);
        Ok(folder)
    }

    /// Has the next start put the new sections in the place of the present ones.
    ///
    /// # Errors
    ///
    /// Returns [`DataRootError`] when the disk does not take the order; nothing is due then.
    pub fn schedule(self, files: &dyn FileService) -> Result<(), DataRootError> {
        write_order(files, &self.folder, None, &self.sections)
    }
}

/// Carries out the exchange that is due in `folder`, or takes back what was done of it.
///
/// # Errors
///
/// Returns [`DataRootError`] when neither is possible now. Nothing is lost then, and the next start
/// tries again, so the program must not use the sections meanwhile.
pub(crate) fn complete(
    files: &dyn FileService,
    folder: &FileLocation,
) -> Result<Exchanged, DataRootError> {
    let order = match files.read(&folder.join(ORDER_FILE), ORDER_LIMIT) {
        Ok(content) => Order::parse(&content, folder),
        Err(FileError::NotFound) => return Ok(Exchanged::Nothing),
        Err(FileError::TooLarge) => None,
        Err(error) => return Err(DataRootError::new(&folder.join(ORDER_FILE), error)),
    };
    let Some(order) = order else {
        let _removed = remove_order(folder);
        return Ok(Exchanged::Failed);
    };
    let from = order.source(folder);
    let to = safety_copy(folder, order.next_safety_copy);
    let sections = SECTIONS.into_iter().filter(|one| order.names(*one));
    let moves: Vec<_> = sections
        .map(|section| Move::new(folder, &from, &to, section))
        .collect();
    let is_done =
        data_root::create(to.as_path()).is_ok() && moves.iter().all(|one| one.run().is_ok());
    if !is_done {
        // One that cannot go back does not keep the others from it.
        let stuck = moves.iter().filter(|one| one.take_back().is_err()).count();
        if stuck > 0 {
            return Err(DataRootError::new(folder, Problem::Unfinished));
        }
    }
    // Without the order, what is deleted here is in nobody's way if some of it stays.
    if remove_order(folder).is_ok() {
        let _removed = remove_folder(&folder.join(INCOMING));
        if is_done {
            let others = safety_copies(folder).into_iter();
            for number in others.filter(|number| *number != order.next_safety_copy) {
                let _removed = remove_folder(&safety_copy(folder, number));
            }
        } else {
            let _removed = remove_folder(&to);
        }
    }
    Ok(if is_done {
        Exchanged::Done
    } else {
        Exchanged::Failed
    })
}

impl Order {
    /// The order in `content`, or none if it is not one that a program wrote for `folder`.
    fn parse(content: &[u8], folder: &FileLocation) -> Option<Self> {
        let order: Self = toml::from_slice(content).ok()?;
        let is_known = |name: &String| SECTIONS.iter().any(|one| one.folder_name() == name);
        let is_whole = order.sections.iter().all(is_known)
            && order.safety_copy != Some(order.next_safety_copy)
            && order.source(folder).as_path().is_dir();
        is_whole.then_some(order)
    }

    /// Where the new sections come from.
    fn source(&self, folder: &FileLocation) -> FileLocation {
        self.safety_copy.map_or_else(
            || folder.join(INCOMING),
            |number| safety_copy(folder, number),
        )
    }

    fn names(&self, section: Section) -> bool {
        let mut names = self.sections.iter();
        names.any(|name| name == section.folder_name())
    }
}
/// The way of one section; each step can be repeated after a crash.
struct Move {
    new: FileLocation,
    present: FileLocation,
    kept: FileLocation,
}

impl Move {
    fn new(
        folder: &FileLocation,
        from: &FileLocation,
        to: &FileLocation,
        section: Section,
    ) -> Self {
        let name = section.folder_name();
        Self {
            new: from.join(name),
            present: folder.join(name),
            kept: to.join(name),
        }
    }

    fn run(&self) -> io::Result<()> {
        if !self.new.as_path().is_dir() {
            return Ok(());
        }
        if self.present.as_path().is_dir() {
            fs::rename(self.present.as_path(), self.kept.as_path())?;
        } else {
            // An empty folder says that there was nothing.
            data_root::create(self.kept.as_path())?;
        }
        fs::rename(self.new.as_path(), self.present.as_path())
    }

    fn take_back(&self) -> io::Result<()> {
        if !self.kept.as_path().is_dir() {
            return Ok(());
        }
        if self.present.as_path().is_dir() && !self.new.as_path().is_dir() {
            fs::rename(self.present.as_path(), self.new.as_path())?;
        }
        fs::rename(self.kept.as_path(), self.present.as_path())
    }
}

fn write_order(
    files: &dyn FileService,
    folder: &FileLocation,
    safety_copy: Option<u32>,
    sections: &[Section],
) -> Result<(), DataRootError> {
    let newest = newest_safety_copy(folder).unwrap_or(0);
    let sections = sections.iter().map(|section| section.folder_name());
    let order = Order {
        safety_copy,
        next_safety_copy: newest.saturating_add(1),
        sections: sections.map(str::to_owned).collect(),
    };
    let place = folder.join(ORDER_FILE);
    let text = toml::to_string(&order).or(Err(Problem::Damaged));
    let text = text.map_err(|problem| DataRootError::new(&place, problem))?;
    let saved = files.save(&place, &mut |out| out.write_all(text.as_bytes()));
    saved.map_err(|error| DataRootError::new(&place, error))
}

fn remove_order(folder: &FileLocation) -> io::Result<()> {
    or_missing(fs::remove_file(folder.join(ORDER_FILE).as_path()))
}

fn remove_folder(folder: &FileLocation) -> io::Result<()> {
    or_missing(fs::remove_dir_all(folder.as_path()))
}

/// Takes it as done if there was nothing to remove.
fn or_missing(removed: io::Result<()>) -> io::Result<()> {
    match removed {
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        removed => removed,
    }
}

fn safety_copy(folder: &FileLocation, number: u32) -> FileLocation {
    folder.join(SAFETY_COPIES).join(&number.to_string())
}

fn safety_copies(folder: &FileLocation) -> Vec<u32> {
    let entries = fs::read_dir(folder.join(SAFETY_COPIES).as_path());
    let entries = entries.into_iter().flatten().filter_map(Result::ok);
    let numbers = entries.filter_map(|entry| entry.file_name().to_str()?.parse().ok());
    numbers.collect()
}

fn newest_safety_copy(folder: &FileLocation) -> Option<u32> {
    safety_copies(folder).into_iter().max()
}

#[cfg(test)]
mod tests;

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The files of the log, limited in size and number.

use std::fs;
use std::fs::File;
use std::io;
use std::io::ErrorKind;
use std::io::Write;

use spwk_ports_platform::api::FileLocation;

/// How much room the log may take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LogLimits {
    /// The size at which a file is closed and a new one begins.
    pub(crate) file_bytes: u64,
    /// How many closed files are kept.
    pub(crate) closed_files: u32,
}

/// The file that takes the events, with the closed ones beside it.
#[derive(Debug)]
pub(crate) struct LogFile {
    folder: FileLocation,
    limits: LogLimits,
    file: File,
    size: u64,
}

impl LogFile {
    /// Continues the log in `folder`.
    pub(crate) fn open(folder: FileLocation, limits: LogLimits) -> io::Result<Self> {
        let file = open_current(&folder)?;
        let size = file.metadata()?.len();
        Ok(Self {
            folder,
            limits,
            file,
            size,
        })
    }

    /// Appends `line` as a whole and begins a new file first when it would not fit.
    pub(crate) fn append(&mut self, line: &str) -> io::Result<()> {
        let length = u64::try_from(line.len()).unwrap_or(u64::MAX);
        let new_size = self.size.saturating_add(length);
        if self.size > 0 && new_size > self.limits.file_bytes {
            self.rotate()?;
        }
        self.file.write_all(line.as_bytes())?;
        self.size = self.size.saturating_add(length);
        Ok(())
    }

    fn rotate(&mut self) -> io::Result<()> {
        let name = |number| self.folder.join(&file_name(number));
        for number in (0..self.limits.closed_files).rev() {
            let next = name(number.saturating_add(1));
            match fs::rename(name(number).as_path(), next.as_path()) {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        self.file = open_current(&self.folder)?;
        self.size = self.file.metadata()?.len();
        Ok(())
    }
}

fn open_current(folder: &FileLocation) -> io::Result<File> {
    let path = folder.join(&file_name(0));
    File::options()
        .create(true)
        .append(true)
        .open(path.as_path())
}

/// The current file has the number 0; a higher number is older.
fn file_name(number: u32) -> String {
    if number == 0 {
        "spurwerk.log".to_owned()
    } else {
        format!("spurwerk.{number}.log")
    }
}

#[cfg(test)]
mod tests {
    use spwk_testkit::api::TestFolder;

    use super::*;

    const LIMITS: LogLimits = LogLimits {
        file_bytes: 10,
        closed_files: 2,
    };

    fn open(folder: &TestFolder) -> LogFile {
        LogFile::open(folder.location(""), LIMITS).unwrap()
    }

    fn text(folder: &TestFolder, name: &str) -> String {
        fs::read_to_string(folder.location(name).as_path()).unwrap()
    }

    #[test]
    fn keeps_a_limited_number_of_limited_files() {
        let folder = TestFolder::new();
        let mut log = open(&folder);
        for line in ["11111\n", "2222\n", "33333\n", "44444\n", "55555\n"] {
            log.append(line).unwrap();
        }
        let names = ["spurwerk.1.log", "spurwerk.2.log", "spurwerk.log"];
        assert_eq!(folder.names().unwrap(), names);
        assert_eq!(text(&folder, "spurwerk.log"), "55555\n");
        assert_eq!(text(&folder, "spurwerk.1.log"), "44444\n");
        assert_eq!(text(&folder, "spurwerk.2.log"), "33333\n");
    }

    #[test]
    fn a_new_start_continues_the_file() {
        let folder = TestFolder::new();
        open(&folder).append("11\n").unwrap();
        open(&folder).append("22\n").unwrap();
        assert_eq!(text(&folder, "spurwerk.log"), "11\n22\n");
        open(&folder).append("33333\n").unwrap();
        assert_eq!(text(&folder, "spurwerk.log"), "33333\n");
    }
}

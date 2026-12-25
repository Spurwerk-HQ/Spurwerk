// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! A portal on a bus of its own that answers without a user.

use std::collections::HashMap;
use std::io::BufRead;
use std::io::BufReader;
use std::process::Child;
use std::process::Command;
use std::process::Stdio;
use std::thread;
use std::time::Duration;

use zbus::Connection;
use zbus::Message;
use zbus::connection::Builder;
use zbus::fdo;
use zbus::interface;
use zbus::message::Header;
use zbus::zvariant::OwnedObjectPath;
use zbus::zvariant::OwnedValue;
use zbus::zvariant::Value;

use super::DESKTOP;
use super::REQUEST;
use super::SERVICE;
use super::SUCCESS;
use super::request_path;
use crate::block_on::block_on;

/// How long an older portal lets the program find out the path of its request.
const LATER: Duration = Duration::from_millis(300);

/// What the portal answers to every question.
#[derive(Clone, Copy, Debug)]
pub(super) enum Answer {
    /// The offered file, or one called "chosen.spwk", in this folder.
    Folder(&'static str),
    /// This response code without a file.
    Code(u32),
    /// The offered file under a request path of the portal's own, as before version 0.9.
    OtherRequest,
    /// No dialog at all.
    Refused,
}

/// The bus with the portal, which ends with this value.
#[derive(Debug)]
pub(super) struct FakePortal {
    daemon: Child,
    address: String,
    _portal: Connection,
}

impl FakePortal {
    /// Returns `None` where no bus can be started.
    pub(super) fn start(answer: Answer) -> Option<Self> {
        let mut daemon = Command::new("dbus-daemon")
            .args(["--session", "--nofork", "--print-address"])
            .stdout(Stdio::piped())
            .spawn()
            .ok()?;
        let mut address = String::new();
        let mut output = BufReader::new(daemon.stdout.take().unwrap());
        output.read_line(&mut address).unwrap();
        let address = address.trim().to_owned();
        let portal = Builder::address(address.as_str()).unwrap();
        let portal = portal.name(SERVICE).unwrap();
        let portal = portal.serve_at(DESKTOP, FileChooser(answer)).unwrap();
        Some(Self {
            daemon,
            _portal: block_on(portal.build()).unwrap(),
            address,
        })
    }

    pub(super) fn address(&self) -> &str {
        &self.address
    }
}

impl Drop for FakePortal {
    fn drop(&mut self) {
        self.daemon.kill().unwrap();
        self.daemon.wait().unwrap();
    }
}

struct FileChooser(Answer);

impl FileChooser {
    fn answer(
        &self,
        connection: &Connection,
        header: Header<'_>,
        mut options: HashMap<String, OwnedValue>,
    ) -> fdo::Result<OwnedObjectPath> {
        let mut text = |key| String::try_from(options.remove(key)?).ok();
        let sender = header.sender().unwrap().to_owned();
        drop(header);
        let expected = request_path(&sender, &text("handle_token").unwrap());
        let other = format!("{DESKTOP}/request/other");
        let (path, code, folder) = match self.0 {
            Answer::Folder(folder) => (expected, SUCCESS, Some(folder)),
            Answer::Code(code) => (expected, code, None),
            Answer::OtherRequest => (other, SUCCESS, Some("/later")),
            Answer::Refused => return Err(fdo::Error::AccessDenied(String::new())),
        };
        let name = text("current_name").unwrap_or_else(|| "chosen.spwk".to_owned());
        let uris = folder.map(|folder| Value::from(vec![format!("file://{folder}/{name}")]));
        let results: HashMap<_, _> = uris.map(|uris| ("uris", uris)).into_iter().collect();
        let response = Message::signal(path.as_str(), REQUEST, "Response")?;
        let response = response.destination(sender)?.build(&(code, results))?;
        let is_late = matches!(self.0, Answer::OtherRequest);
        let connection = connection.clone();
        thread::spawn(move || {
            if is_late {
                thread::sleep(LATER);
            }
            block_on(connection.send(&response)).unwrap();
        });
        Ok(OwnedObjectPath::try_from(path).unwrap())
    }
}

/// Refuses a question without a title or on behalf of a window that is not there.
fn check(window: &str, title: &str) -> fdo::Result<()> {
    if window.is_empty() && !title.is_empty() {
        return Ok(());
    }
    Err(fdo::Error::InvalidArgs(format!("{window}: {title}")))
}

#[interface(name = "org.freedesktop.portal.FileChooser")]
impl FileChooser {
    fn open_file(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        window: &str,
        title: &str,
        options: HashMap<String, OwnedValue>,
    ) -> fdo::Result<OwnedObjectPath> {
        check(window, title)?;
        self.answer(connection, header, options)
    }

    fn save_file(
        &self,
        #[zbus(connection)] connection: &Connection,
        #[zbus(header)] header: Header<'_>,
        window: &str,
        title: &str,
        options: HashMap<String, OwnedValue>,
    ) -> fdo::Result<OwnedObjectPath> {
        check(window, title)?;
        self.answer(connection, header, options)
    }
}

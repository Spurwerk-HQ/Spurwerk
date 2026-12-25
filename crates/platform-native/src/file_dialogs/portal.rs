// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The dialogs of the desktop portal, `org.freedesktop.portal.FileChooser` in version 4.

#[cfg(test)]
mod fake_portal;
mod file_uri;

use std::collections::HashMap;
use std::future::poll_fn;
use std::hash::BuildHasher;
use std::hash::Hasher;
use std::hash::RandomState;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;
use std::pin::Pin;
use std::pin::pin;
use std::task::Poll;

use futures_core::Stream;
use raw_window_handle::HasDisplayHandle;
use raw_window_handle::HasWindowHandle;
use raw_window_handle::RawWindowHandle;
use spwk_ports_platform::api::FileAnswer;
use spwk_ports_platform::api::FilePurpose;
use spwk_ports_platform::api::FileQuestion;
use zbus::Connection;
use zbus::Message;
use zbus::Proxy;
use zbus::connection::Builder;
use zbus::zvariant::OwnedObjectPath;
use zbus::zvariant::OwnedValue;
use zbus::zvariant::Value;

use self::file_uri::path_of;
use crate::block_on::block_on;
use crate::file_offer::FileOffer;

const SERVICE: &str = "org.freedesktop.portal.Desktop";
const DESKTOP: &str = "/org/freedesktop/portal/desktop";
const FILE_CHOOSER: &str = "org.freedesktop.portal.FileChooser";
const REQUEST: &str = "org.freedesktop.portal.Request";

/// The response code for a choice.
const SUCCESS: u32 = 0;
/// The response code when the user closes the dialog without a choice.
const CANCELLED: u32 = 1;
/// The kind of a filter that is a pattern of names.
const PATTERN: u32 = 0;

/// The portal, asked on behalf of a window.
#[derive(Clone, Debug)]
pub(super) struct Portal {
    /// The window as the portal names it. It is empty under Wayland, where a window has no name
    /// that another program could use.
    window: String,
}

impl Portal {
    pub(super) fn new(window: &(impl HasWindowHandle + HasDisplayHandle)) -> Self {
        let handle = window.window_handle().map(|handle| handle.as_raw());
        Self {
            window: match handle {
                Ok(RawWindowHandle::Xlib(window)) => format!("x11:{:x}", window.window),
                Ok(RawWindowHandle::Xcb(window)) => format!("x11:{:x}", window.window),
                Ok(_) | Err(_) => String::new(),
            },
        }
    }

    /// Asks for a path, or says why there is none.
    pub(super) fn show(
        &self,
        question: &FileQuestion,
        offer: &FileOffer,
    ) -> Result<PathBuf, FileAnswer> {
        answer_of(Builder::session().and_then(|bus| block_on(self.ask(bus, question, offer))))
    }

    async fn ask(
        &self,
        bus: Builder<'_>,
        question: &FileQuestion,
        offer: &FileOffer,
    ) -> zbus::Result<Response> {
        let connection = bus.internal_executor(false).build().await?;
        drive(&connection, self.ask_over(&connection, question, offer)).await
    }

    async fn ask_over(
        &self,
        connection: &Connection,
        question: &FileQuestion,
        offer: &FileOffer,
    ) -> zbus::Result<Response> {
        let token = format!(
            "spurwerk_{:016x}",
            RandomState::new().build_hasher().finish()
        );
        let sender = connection.unique_name().map(ToString::to_string);
        let expected = request_path(&sender.unwrap_or_default(), &token);
        // The answer may come before the call returns.
        let request = Proxy::new(connection, SERVICE, expected.as_str(), REQUEST).await?;
        let mut responses = request.receive_signal("Response").await?;

        let method = match question.purpose {
            FilePurpose::Open(_) | FilePurpose::Folder | FilePurpose::NewFolder { .. } => {
                "OpenFile"
            }
            FilePurpose::Save { .. } => "SaveFile",
        };
        let chooser = Proxy::new(connection, SERVICE, DESKTOP, FILE_CHOOSER).await?;
        let content = (
            self.window.as_str(),
            question.title.as_str(),
            options(question, offer, &token),
        );
        let handle: OwnedObjectPath = chooser.call(method, &content).await?;
        if handle.as_str() != expected {
            let request = Proxy::new(connection, SERVICE, handle, REQUEST).await?;
            responses = request.receive_signal("Response").await?;
        }
        let message = next(&mut responses).await;
        Response::read(&message.ok_or(zbus::Error::InvalidReply)?)
    }
}

/// How the portal answered.
#[derive(Debug, PartialEq, Eq)]
struct Response {
    code: u32,
    uri: Option<String>,
}

impl Response {
    fn read(message: &Message) -> zbus::Result<Self> {
        let body = message.body();
        let (code, mut results): (u32, HashMap<String, OwnedValue>) = body.deserialize()?;
        let uris = results.remove("uris").map(Vec::<String>::try_from);
        let uris = uris.transpose()?.unwrap_or_default();
        Ok(Self {
            code,
            uri: uris.into_iter().next(),
        })
    }
}

/// The path in a response, or why there is none.
fn answer_of(response: zbus::Result<Response>) -> Result<PathBuf, FileAnswer> {
    match response {
        Ok(Response { code: SUCCESS, uri }) => {
            let path = uri.as_deref().and_then(path_of);
            path.ok_or(FileAnswer::Failed)
        }
        Ok(Response {
            code: CANCELLED, ..
        }) => Err(FileAnswer::Cancelled),
        Ok(_) | Err(_) => Err(FileAnswer::Failed),
    }
}

/// What the portal is told beside the title.
fn options<'a>(
    question: &'a FileQuestion,
    offer: &'a FileOffer,
    token: &'a str,
) -> HashMap<&'static str, Value<'a>> {
    let mut options = HashMap::from([("handle_token", Value::from(token))]);
    if let FilePurpose::Folder | FilePurpose::NewFolder { .. } = question.purpose {
        options.insert("directory", Value::from(true));
        return options;
    }
    if let Some(kind) = question.purpose.kind()
        && !kind.extensions.is_empty()
    {
        // The portal tells capital letters from small ones.
        let both = |extension: &&str| [(*extension).to_owned(), extension.to_uppercase()];
        let extensions = kind.extensions.iter().flat_map(both);
        let patterns = extensions.map(|extension| (PATTERN, format!("*.{extension}")));
        let filter = (kind.name.as_str(), patterns.collect::<Vec<_>>());
        options.insert("filters", Value::from(vec![filter]));
    }
    if let Some(name) = &offer.name {
        options.insert("current_name", Value::from(name.as_str()));
    }
    if let Some(folder) = &offer.folder {
        let mut bytes = folder.as_os_str().as_bytes().to_vec();
        bytes.push(0);
        options.insert("current_folder", Value::from(bytes));
    }
    options
}

/// Where the portal puts the request of `sender` with `token`.
fn request_path(sender: &str, token: &str) -> String {
    let sender = sender.trim_start_matches(':').replace('.', "_");
    format!("{DESKTOP}/request/{sender}/{token}")
}

/// Runs `work` together with the tasks of `connection`, which has no thread of its own.
async fn drive<T>(connection: &Connection, work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    let mut tasks = pin!(async {
        loop {
            connection.executor().tick().await;
        }
    });
    poll_fn(|context| {
        let result = work.as_mut().poll(context);
        if result.is_pending() {
            let Poll::Pending = tasks.as_mut().poll(context);
        }
        result
    })
    .await
}

/// The next message, or `None` when the connection ended.
async fn next<S: Stream + Unpin>(stream: &mut S) -> Option<S::Item> {
    poll_fn(|context| Pin::new(&mut *stream).poll_next(context)).await
}

#[cfg(test)]
mod tests {
    use std::io;
    use std::io::Write as _;

    use spwk_ports_platform::api::FileKind;

    use super::fake_portal::Answer;
    use super::fake_portal::FakePortal;
    use super::*;

    fn projects() -> FileKind {
        FileKind {
            name: "Projects".to_owned(),
            extensions: vec!["spwk"],
        }
    }

    #[test]
    fn a_request_is_named_after_its_sender() {
        assert_eq!(
            request_path(":1.42", "abc"),
            "/org/freedesktop/portal/desktop/request/1_42/abc"
        );
    }

    #[test]
    fn the_portal_is_told_the_kind_the_name_and_the_folder() {
        let question = FileQuestion {
            purpose: FilePurpose::Save {
                kind: projects(),
                suggested_name: "Harbour".to_owned(),
            },
            title: "Save Project".to_owned(),
        };
        let offer = FileOffer {
            folder: Some(PathBuf::from("/home/me")),
            name: Some("Harbour.spwk".to_owned()),
        };
        let options = options(&question, &offer, "abc");
        let signature = |key| options[key].value_signature().to_string();
        assert_eq!(signature("filters"), "a(sa(us))");
        assert_eq!(signature("current_folder"), "ay");
        assert_eq!(options["current_name"], Value::from("Harbour.spwk"));
        assert_eq!(
            options["current_folder"],
            Value::from(b"/home/me\0".to_vec())
        );
    }

    #[test]
    fn a_folder_is_asked_for_without_a_name() {
        let suggested_name = "my-theme".to_owned();
        for purpose in [
            FilePurpose::Folder,
            FilePurpose::NewFolder { suggested_name },
        ] {
            let question = FileQuestion {
                purpose,
                title: "A folder".to_owned(),
            };
            let offer = FileOffer::new(&question);
            let options = options(&question, &offer, "abc");
            assert_eq!(options["directory"], Value::from(true));
            assert!(!options.contains_key("current_name"));
        }
    }

    #[test]
    fn a_response_names_the_first_file() {
        let uris = Value::from(vec!["file:///home/me/Harbour.spwk"]);
        let results = HashMap::from([("uris", uris)]);
        let message = Message::signal(DESKTOP, REQUEST, "Response").unwrap();
        let message = message.build(&(SUCCESS, results)).unwrap();
        let uri = Some("file:///home/me/Harbour.spwk".to_owned());
        let expected = Response { code: SUCCESS, uri };
        assert_eq!(Response::read(&message).unwrap(), expected);
    }

    /// What a portal that answers so makes of a question.
    fn asked(answer: Answer, purpose: FilePurpose) -> Option<Result<PathBuf, FileAnswer>> {
        let bus = FakePortal::start(answer)?;
        let question = FileQuestion {
            purpose,
            title: "A title".to_owned(),
        };
        let portal = Portal {
            window: String::new(),
        };
        let offer = FileOffer::new(&question);
        let builder = Builder::address(bus.address()).unwrap();
        Some(answer_of(block_on(portal.ask(builder, &question, &offer))))
    }

    #[test]
    fn a_portal_answers_with_a_path_or_a_reason() {
        let save = || FilePurpose::Save {
            kind: projects(),
            suggested_name: "Harbour".to_owned(),
        };
        let cases = [
            (
                Answer::Folder("/home/me"),
                save(),
                Ok("/home/me/Harbour.spwk"),
            ),
            (
                Answer::Folder("/a%20b"),
                FilePurpose::Open(projects()),
                Ok("/a b/chosen.spwk"),
            ),
            (Answer::OtherRequest, save(), Ok("/later/Harbour.spwk")),
            (Answer::Code(CANCELLED), save(), Err(FileAnswer::Cancelled)),
            (Answer::Code(2), save(), Err(FileAnswer::Failed)),
            (
                Answer::Refused,
                FilePurpose::Open(projects()),
                Err(FileAnswer::Failed),
            ),
        ];
        for (answer, purpose, expected) in cases {
            let Some(result) = asked(answer, purpose) else {
                writeln!(io::stderr().lock(), "skipped: there is no dbus-daemon").unwrap();
                return;
            };
            assert_eq!(result, expected.map(PathBuf::from), "{answer:?}");
        }
    }
}

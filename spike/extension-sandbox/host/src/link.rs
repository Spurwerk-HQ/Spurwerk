// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The connection between the app and an extension's process: one local socket for messages and
//! one for stop requests alone, or the three standard streams.

use std::hash::{BuildHasher, RandomState};
use std::io::{self, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use interprocess::ConnectWaitMode;
use interprocess::local_socket::prelude::*;
use interprocess::local_socket::{
    ConnectOptions, GenericNamespaced, Listener, ListenerNonblockingMode, ListenerOptions, Stream,
};

/// How long the app waits for a process to connect.
const CONNECT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_micros(200);
const KEY: usize = 16;
const NAME: usize = 32;
const MESSAGES: u8 = 0;
const STOPS: u8 = 1;

/// Connections that the app closed because they came from another process or had a wrong key.
pub static REFUSED: AtomicU64 = AtomicU64::new(0);

pub type Reader = Box<dyn Read + Send>;
pub type Writer = Box<dyn Write + Send>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Link {
    Socket,
    Pipes,
    /// Standard streams, and the guest's own thread writes its messages.
    PipesDirect,
}

impl Link {
    /// The socket, unless `SPWK_SPIKE_LINK=pipes` asks for the standard streams to compare.
    pub fn chosen() -> Self {
        if std::env::var("SPWK_SPIKE_LINK").is_ok_and(|value| value == "pipes") {
            Self::Pipes
        } else {
            Self::Socket
        }
    }

    fn role(self) -> &'static str {
        match self {
            Self::Socket => "extension-socket",
            Self::Pipes => "extension",
            Self::PipesDirect => "extension-direct",
        }
    }
}

/// The app's ends of a connection.
pub struct Ends {
    pub input: Writer,
    pub output: Reader,
    pub stop: Reader,
}

/// One socket read and written by different threads.
struct Shared(Arc<Stream>);

impl Read for Shared {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        (&*self.0).read(buffer)
    }
}

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        (&*self.0).write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Random bytes from the hash keys of the standard library; the product takes them from the system.
fn random<const N: usize>() -> [u8; N] {
    let mut bytes = [0; N];
    for chunk in bytes.chunks_mut(8) {
        let value = RandomState::new().hash_one(0_u8).to_le_bytes();
        chunk.copy_from_slice(&value[..chunk.len()]);
    }
    bytes
}

#[cfg(windows)]
fn owner_only(options: ListenerOptions<'_>) -> io::Result<ListenerOptions<'_>> {
    use interprocess::os::windows::local_socket::ListenerOptionsExt;
    use interprocess::os::windows::security_descriptor::SecurityDescriptor;
    let rule = widestring::u16cstr!("D:P(A;;GA;;;OW)");
    Ok(options.security_descriptor(SecurityDescriptor::deserialize(rule)?))
}

#[cfg(unix)]
fn owner_only(options: ListenerOptions<'_>) -> io::Result<ListenerOptions<'_>> {
    use interprocess::os::unix::local_socket::ListenerOptionsExt;
    Ok(if cfg!(target_os = "linux") { options } else { options.mode(0o600) })
}

/// Waits for the process's own two connections and closes every other.
fn accept(listener: &Listener, key: &[u8; KEY], child: &mut Child) -> io::Result<(Stream, Stream)> {
    listener.set_nonblocking(ListenerNonblockingMode::Accept)?;
    let begin = Instant::now();
    let (mut messages, mut stops) = (None, None);
    loop {
        match listener.accept() {
            Ok(mut stream) => {
                let peer = stream.peer_creds()?.pid();
                let mut hello = [0; KEY + 1];
                let ours = peer.is_none_or(|peer| i64::from(peer) == i64::from(child.id()))
                    && stream.read_exact(&mut hello).is_ok()
                    && hello[..KEY] == key[..];
                match hello[KEY] {
                    MESSAGES if ours && messages.is_none() => messages = Some(stream),
                    STOPS if ours && stops.is_none() => stops = Some(stream),
                    _ => drop(REFUSED.fetch_add(1, Ordering::Relaxed)),
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                if let Some(status) = child.try_wait()? {
                    return Err(io::Error::other(format!("ended before it connected: {status}")));
                }
                thread::sleep(POLL);
            }
            Err(error) => return Err(error),
        }
        match (messages, stops) {
            (Some(messages), Some(stops)) => return Ok((messages, stops)),
            open => (messages, stops) = open,
        }
        if begin.elapsed() > CONNECT {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "the process did not connect"));
        }
    }
}

/// Starts this program as an extension's process and connects to it. `announce` hears the name of
/// the socket before the process starts.
pub fn spawn(link: Link, announce: impl FnOnce(&str)) -> io::Result<(Child, Ends)> {
    let mut command = Command::new(std::env::current_exe()?);
    command.args(["--role", link.role()]).env_clear().stdin(Stdio::piped());
    if link != Link::Socket {
        let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let (Some(input), Some(output), Some(stop)) =
            (child.stdin.take(), child.stdout.take(), child.stderr.take())
        else {
            return Err(io::Error::other("no pipes"));
        };
        let ends = Ends { input: Box::new(input), output: Box::new(output), stop: Box::new(stop) };
        return Ok((child, ends));
    }
    let name: String = random::<{ NAME / 2 }>().iter().map(|byte| format!("{byte:02x}")).collect();
    let key = random::<KEY>();
    let options = ListenerOptions::new().name(name.as_str().to_ns_name::<GenericNamespaced>()?);
    let listener = owner_only(options)?.create_sync()?;
    announce(&name);
    let mut child = command.stdout(Stdio::null()).stderr(Stdio::null()).spawn()?;
    let connected = child.stdin.take().ok_or_else(|| io::Error::other("no input")).and_then(|mut input| {
        input.write_all(name.as_bytes())?;
        input.write_all(&key)?;
        drop(input);
        accept(&listener, &key, &mut child)
    });
    match connected {
        Ok((messages, stops)) => {
            let messages = Arc::new(messages);
            let ends = Ends {
                input: Box::new(Shared(Arc::clone(&messages))),
                output: Box::new(Shared(messages)),
                stop: Box::new(stops),
            };
            Ok((child, ends))
        }
        Err(error) => {
            child.kill()?;
            child.wait()?;
            Err(error)
        }
    }
}

pub fn connect(name: &str) -> io::Result<Stream> {
    ConnectOptions::new()
        .name(name.to_ns_name::<GenericNamespaced>()?)
        .wait_mode(ConnectWaitMode::Timeout(CONNECT))
        .connect_sync()
}

/// The process's ends: what the app sends, what the process sends, and its stop requests.
pub fn join() -> io::Result<(Reader, Writer, Writer)> {
    let mut name = [0; NAME];
    let mut key = [0; KEY];
    let mut input = io::stdin().lock();
    input.read_exact(&mut name)?;
    input.read_exact(&mut key)?;
    let name = str::from_utf8(&name).map_err(io::Error::other)?;
    let open = |channel: u8| -> io::Result<Arc<Stream>> {
        let mut stream = connect(name)?;
        let mut hello = [channel; KEY + 1];
        hello[..KEY].copy_from_slice(&key);
        stream.write_all(&hello)?;
        Ok(Arc::new(stream))
    };
    let messages = open(MESSAGES)?;
    let stops = open(STOPS)?;
    Ok((Box::new(Shared(Arc::clone(&messages))), Box::new(Shared(messages)), Box::new(Shared(stops))))
}
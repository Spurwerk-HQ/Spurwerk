// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Structural check for a single synthetic draft.3 object on a pipe.

#[path = "../src/wire.rs"]
mod wire;

use std::io::{self, IsTerminal, Read, Write};
use std::process::ExitCode;

#[derive(Clone, Copy)]
enum Outcome {
    Valid,
    Invalid,
    TooLarge,
    ReadError,
    Usage,
}

impl Outcome {
    fn report(self, mut output: impl Write) -> ExitCode {
        let message = match self {
            Self::Valid => "{\"structure\":\"valid\"}\n",
            Self::Invalid => "{\"structure\":\"invalid\"}\n",
            Self::TooLarge => "{\"structure\":\"too-large\"}\n",
            Self::ReadError => "{\"structure\":\"read-error\"}\n",
            Self::Usage => "{\"structure\":\"usage\"}\n",
        };
        let written = output
            .write_all(message.as_bytes())
            .and_then(|()| output.flush());
        if written.is_ok() && matches!(self, Self::Valid) {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    }
}

fn inspect(input: impl Read) -> Outcome {
    let mut body = Vec::new();
    let mut limited = input.take(wire::BODY_LIMIT as u64 + 1);
    if limited.read_to_end(&mut body).is_err() {
        return Outcome::ReadError;
    }
    if body.len() > wire::BODY_LIMIT {
        return Outcome::TooLarge;
    }
    if body.trim_ascii_start().starts_with(b"{") && wire::check(&body).is_ok() {
        Outcome::Valid
    } else {
        Outcome::Invalid
    }
}

fn run(input: impl Read, output: impl Write) -> ExitCode {
    inspect(input).report(output)
}

fn main() -> ExitCode {
    let input = io::stdin();
    let output = io::stdout().lock();
    if input.is_terminal() || std::env::args_os().nth(1).is_some() {
        return Outcome::Usage.report(output);
    }
    run(input.lock(), output)
}

#[cfg(test)]
mod tests {
    use std::io::{self, Read};
    use std::process::ExitCode;

    use super::{run, wire};

    fn assert_result(input: impl Read, expected: &[u8], code: ExitCode) {
        let mut output = Vec::new();
        assert_eq!(run(input, &mut output), code);
        assert_eq!(output, expected);
    }

    fn reject(input: &[u8]) {
        assert_result(input, b"{\"structure\":\"invalid\"}\n", ExitCode::FAILURE);
    }

    #[test]
    fn one_object_over_short_reads() {
        let parts = b" \n{\"name\":\""
            .as_slice()
            .chain("Zug 🚂\"}\r\n".as_bytes());
        assert_result(parts, b"{\"structure\":\"valid\"}\n", ExitCode::SUCCESS);
    }

    #[test]
    fn rejects_non_objects_trailing_bytes_and_bad_encoding() {
        for input in [
            b"".as_slice(),
            b"[]",
            b"null",
            b"{}{}",
            b"{}\0",
            b"\xef\xbb\xbf{}",
            b"{\"x\":\"\xff\"}",
            br#"{"x":"\ud800"}"#,
            br#"{"x":"\ufffe"}"#,
            br#"{"x":{"name":1,"\u006eame":2}}"#,
        ] {
            reject(input);
        }
    }

    #[test]
    fn rejects_excess_depth_and_width() {
        let nested = format!("{{\"x\":{}0{}}}", "[".repeat(16), "]".repeat(16));
        reject(nested.as_bytes());
        reject(format!("{{\"x\":[{}0]}}", "0,".repeat(128)).as_bytes());
        let keys: String = (0..26).map(|i| format!("\"{i}\":0,")).collect();
        reject(format!("{{{keys}\"more\":0}}").as_bytes());
    }

    #[test]
    fn reads_only_one_byte_past_limit() {
        let mut body = b"{}".to_vec();
        body.resize(wire::BODY_LIMIT, b' ');
        assert_result(
            body.as_slice(),
            b"{\"structure\":\"valid\"}\n",
            ExitCode::SUCCESS,
        );
        body.extend_from_slice(b"  ");
        let mut input = body.as_slice();
        assert_result(
            &mut input,
            b"{\"structure\":\"too-large\"}\n",
            ExitCode::FAILURE,
        );
        assert_eq!(input, b" ");
    }

    struct Broken;

    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("synthetic read error"))
        }
    }

    #[test]
    fn requires_eof_even_after_a_complete_object() {
        assert_result(
            b"{}".as_slice().chain(Broken),
            b"{\"structure\":\"read-error\"}\n",
            ExitCode::FAILURE,
        );
    }

    #[test]
    fn a_failed_write_cannot_succeed() {
        assert_eq!(run(b"{}".as_slice(), &mut [][..]), ExitCode::FAILURE);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for ADR-0011 and O-45, never merged: the time an emergency stop takes from its
//! input through a latch thread and a priority lane per connection to fake UDP, TCP and serial
//! peers, while the UI thread is blocked and every command queue is full.
//!
//! `--run <name> --out <dir>` runs the trials and writes `trials.csv` and `summary.txt` to
//! `<dir>/<name>`; the other options choose the lane design and the faults.

mod clock;
mod frame;
mod harness;
mod lane;
mod latch;
mod link;
mod load;
mod peer;
mod priority;
mod record;
mod timer;

use std::path::PathBuf;
use std::process::ExitCode;

use lane::Design;
use load::UiMode;
use priority::Priority;
use timer::LatchTimer;

/// Settings of one run.
pub struct Config {
    pub run: String,
    pub out: PathBuf,
    pub design: Design,
    /// Drive frames each queue writer may have below the app; `None` leaves it to the OS buffers.
    pub window: Option<u64>,
    /// UDP and TCP peers process drive frames slower than the app sends them.
    pub slow_peers: bool,
    pub hogs: usize,
    pub priority: Priority,
    pub trials: u64,
    pub watchdog_trials: u64,
    pub baud: u32,
    pub ui: UiMode,
    pub repeat_ms: u64,
    pub settle_ms: u64,
    pub queue: usize,
    /// `TCP_NODELAY` on the app's side of the TCP connection.
    pub tcp_nodelay: bool,
    pub latch_timer: LatchTimer,
}

const USAGE: &str = "usage: spwk-spike-emergency-stop --run <name> [--out <dir>] [--design mutex|handover|single] \
[--window <frames>|none] [--peers fast|slow] [--hogs <n>] [--priority normal|highest|time-critical] \
[--trials <n>] [--watchdog-trials <n>] [--baud <n>] [--ui blocked|free] [--repeat-ms <n>] [--settle-ms <n>] [--queue <n>] \
[--tcp-nodelay on|off] [--latch-timer tick|hires]";

fn parse(mut args: impl Iterator<Item = String>) -> Result<Config, String> {
    let mut cfg = Config {
        run: String::new(),
        out: PathBuf::from("results"),
        design: Design::Single,
        window: Some(2),
        slow_peers: false,
        hogs: 0,
        priority: Priority::Normal,
        trials: 200,
        watchdog_trials: 0,
        baud: 115_200,
        ui: UiMode::Blocked,
        repeat_ms: 100,
        settle_ms: 300,
        queue: 64,
        tcp_nodelay: true,
        latch_timer: LatchTimer::Tick,
    };
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("{flag} needs a value"))?;
        let number = || {
            value
                .parse::<u64>()
                .map_err(|_| format!("{flag}: not a number: {value}"))
        };
        match flag.as_str() {
            "--run" => cfg.run.clone_from(&value),
            "--out" => cfg.out = PathBuf::from(&value),
            "--design" => cfg.design = Design::parse(&value).ok_or(USAGE)?,
            "--window" => {
                cfg.window = if value == "none" {
                    None
                } else {
                    Some(number()?)
                }
            }
            "--peers" => cfg.slow_peers = value == "slow",
            "--hogs" => cfg.hogs = usize::try_from(number()?).map_err(|e| e.to_string())?,
            "--priority" => cfg.priority = Priority::parse(&value).ok_or(USAGE)?,
            "--trials" => cfg.trials = number()?,
            "--watchdog-trials" => cfg.watchdog_trials = number()?,
            "--baud" => cfg.baud = u32::try_from(number()?).map_err(|e| e.to_string())?,
            "--ui" => {
                cfg.ui = if value == "free" {
                    UiMode::Free
                } else {
                    UiMode::Blocked
                }
            }
            "--repeat-ms" => cfg.repeat_ms = number()?,
            "--settle-ms" => cfg.settle_ms = number()?,
            "--queue" => cfg.queue = usize::try_from(number()?).map_err(|e| e.to_string())?,
            "--tcp-nodelay" => cfg.tcp_nodelay = value != "off",
            "--latch-timer" => cfg.latch_timer = LatchTimer::parse(&value).ok_or(USAGE)?,
            _ => return Err(USAGE.into()),
        }
    }
    if cfg.run.is_empty() {
        return Err(USAGE.into());
    }
    Ok(cfg)
}

fn header(cfg: &Config) -> String {
    format!(
        "run: {}\ndesign {:?}; window {}; peers {}; hogs {}; latch and lane priority {:?}; latch timer {:?}; UI {:?}\n\
         trials {} by a stop input, {} per watchdog; serial {} baud; stop repeated every {} ms; queues of {} frames; \
         TCP_NODELAY {}\n\
         frames: udp 20 B every 1 ms (slow peer 2 ms), tcp 90 B every 1 ms (slow peer 5 ms), serial 12 B at line rate\n",
        cfg.run,
        cfg.design,
        cfg.window
            .map_or("none (OS buffers)".to_owned(), |w| format!("{w} frames")),
        if cfg.slow_peers { "slow" } else { "fast" },
        cfg.hogs,
        cfg.priority,
        cfg.latch_timer,
        cfg.ui,
        cfg.trials,
        cfg.watchdog_trials,
        cfg.baud,
        cfg.repeat_ms,
        cfg.queue,
        if cfg.tcp_nodelay { "on" } else { "off" },
    )
}

fn main() -> ExitCode {
    clock::start();
    let cfg = match parse(std::env::args().skip(1)) {
        Ok(cfg) => cfg,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    let outcome = match harness::run(&cfg) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("run failed: {e}");
            return ExitCode::FAILURE;
        }
    };
    match record::write(
        &cfg.out.join(&cfg.run),
        &header(&cfg),
        &outcome.trials,
        &outcome.tail,
        &outcome.heartbeats_csv,
    ) {
        Ok(text) => println!("{text}"),
        Err(e) => {
            eprintln!("results not written: {e}");
            return ExitCode::FAILURE;
        }
    }
    // The spike's threads loop for ever; the process ends here.
    std::process::exit(0)
}

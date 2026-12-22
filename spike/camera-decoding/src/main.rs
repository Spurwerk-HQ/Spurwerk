// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for ADR-0047: pure-Rust decoders for fake H.264, H.265 and MJPEG cameras in
//! an eframe camera view, and recording by stream copy into fragmented MP4.
//!
//! Never merged. Usage:
//! - `spwk-spike-camera view --run <name> --url <url> --codec h264|h265|jpeg --decoder <kind>
//!   [--cameras 1|4|9] [--warmup <s>] [--seconds <s>] [--budget-ms <ms>] [--inject panic@N|hang@N]
//!   [--out <dir>] [--adapter <name part>|any]`
//! - `spwk-spike-camera record --url <url> --writer muxide|mp4-atom --file <mp4>
//!   [--start-after <s>] [--seconds <s>]`
//! - `spwk-spike-camera serve-mjpeg --file <mjpeg> --port <port>`
//! - `spwk-spike-camera bench --file <annex b or mjpeg> --codec h264|h265|jpeg --decoder <kind>
//!   [--rounds <n>]`

mod adapter;
mod app;
mod bench;
mod camera;
mod decode;
mod frame;
mod limits;
mod mjpeg_server;
mod record;
mod results;
mod source;
mod timing;
mod view;
mod window;
mod writer;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use eframe::wgpu;

use crate::camera::{Config, Fault};
use crate::frame::Codec;

fn options(args: &[String]) -> HashMap<String, String> {
    args.chunks(2)
        .filter_map(|c| match c {
            [k, v] => Some((k.trim_start_matches("--").to_owned(), v.clone())),
            _ => None,
        })
        .collect()
}

fn get<T: std::str::FromStr>(o: &HashMap<String, String>, key: &str, default: T) -> T {
    o.get(key).and_then(|v| v.parse().ok()).unwrap_or(default)
}

fn secs(o: &HashMap<String, String>, key: &str, default: f64) -> Duration {
    Duration::from_secs_f64(get(o, key, default))
}

fn fault(spec: &str) -> Option<Fault> {
    let (kind, n) = spec.split_once('@')?;
    let n = n.parse().ok()?;
    match kind {
        "panic" => Some(Fault::PanicAt(n)),
        "hang" => Some(Fault::HangAt(n)),
        _ => None,
    }
}

fn codec_and_decoder(o: &HashMap<String, String>) -> Result<(Codec, decode::Kind), String> {
    let codec = match o.get("codec").map(String::as_str) {
        Some("h264") => Codec::H264,
        Some("h265") => Codec::H265,
        Some("jpeg") => Codec::Jpeg,
        _ => return Err(String::from("--codec h264|h265|jpeg")),
    };
    let decoder = o
        .get("decoder")
        .and_then(|d| decode::Kind::parse(d))
        .ok_or("--decoder rust_h264|rusty_h264|rust_h265|rusty_h265|zune-jpeg")?;
    Ok((codec, decoder))
}

fn view(o: &HashMap<String, String>) -> Result<(), String> {
    let url = o.get("url").ok_or("--url missing")?;
    let source = source::Source::parse(url).ok_or("bad --url")?;
    let (codec, decoder) = codec_and_decoder(o)?;
    let cameras: usize = get(o, "cameras", 1);
    let inject = o.get("inject").and_then(|s| fault(s));
    let configs = (0..cameras)
        .map(|i| Config {
            source: source.clone(),
            codec,
            decoder,
            // The fault goes into the first camera only, so the others show they go on.
            fault: if i == 0 { inject } else { None },
            wake: Arc::new(|| {}),
        })
        .collect();
    let args = app::ViewArgs {
        name: o.get("run").cloned().unwrap_or_else(|| String::from("run")),
        out: PathBuf::from(o.get("out").map_or("results", String::as_str)),
        configs,
        warmup: secs(o, "warmup", 5.0),
        measure: secs(o, "seconds", 20.0),
        budget: Duration::from_millis(get(o, "budget-ms", 1000)),
        retry: secs(o, "retry", 2.0),
    };
    let adapter_name = o.get("adapter").map_or("Radeon", String::as_str);
    let native = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_position([40.0, 40.0])
            .with_title("Spurwerk spike: camera view"),
        wgpu_options: adapter::wgpu_options(
            adapter_name,
            wgpu::Backends::DX12,
            wgpu::PresentMode::AutoNoVsync,
        ),
        ..Default::default()
    };
    eframe::run_native(
        "spwk-spike-camera",
        native,
        Box::new(|cc| Ok(Box::new(app::CameraApp::new(cc, args)))),
    )
    .map_err(|e| e.to_string())
}

fn main() -> Result<(), String> {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let (mode, rest) = all.split_first().ok_or("mode: view|record|serve-mjpeg")?;
    let o = options(rest);
    match mode.as_str() {
        "view" => view(&o),
        "record" => record::run(&record::RecordArgs {
            url: o.get("url").cloned().ok_or("--url missing")?,
            writer: o.get("writer").cloned().ok_or("--writer missing")?,
            out: PathBuf::from(o.get("file").ok_or("--file missing")?),
            start_after: secs(&o, "start-after", 5.0),
            length: secs(&o, "seconds", 10.0),
        }),
        "serve-mjpeg" => mjpeg_server::run(
            o.get("file").ok_or("--file missing")?,
            get(&o, "port", 8090),
        ),
        "bench" => {
            let (codec, decoder) = codec_and_decoder(&o)?;
            bench::run(
                o.get("file").ok_or("--file missing")?,
                codec,
                decoder,
                get(&o, "rounds", 3),
            )
        }
        other => Err(format!("unknown mode {other}")),
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Throwaway spike for O-37: what egui 0.38 and AccessKit expose to screen readers.
//!
//! Never merged. Usage:
//! `spwk-spike-accesskit [--tour] [--probe] [--step-ms <ms>] [--tour-from <n>] [--fallback-roles]
//! [--stable-live-ids] [--name-window] [--describe-selected]
//! [--combo-choice value|child|child-per-choice|description] [--combo-list egui|ui-kit]
//! [--combo-open-focus field|choice] [--combo-selected choice|focus] [--focus <tour key>]
//! [--log <file>]`.

mod app;
mod canvas;
mod combo;
mod list;
mod log;
mod model;
mod probe;
mod shortcut;
mod shots;
mod tour;
mod workbench;

use std::path::PathBuf;
use std::time::Duration;

/// Command-line options of the spike.
pub struct Args {
    /// Whether the scripted tour starts with the window.
    pub tour: bool,
    /// Whether the Shift+Escape probe starts with the window, one pace after it opens.
    pub probe: bool,
    /// How long each tour step stays before the next one.
    pub step: Duration,
    /// Whether the canvas starts with the fallback roles of design system 14 §6.
    pub fallback_roles: bool,
    /// Number of the first tour step, counted from 1.
    pub tour_from: usize,
    /// Whether the status bar's live region gets an id of its own.
    pub stable_live_ids: bool,
    /// Whether the window's root node gets the window title as its name.
    pub name_window: bool,
    /// How a selected canvas object tells assistive technology that it is selected.
    pub selection_cue: canvas::SelectionCue,
    /// Where the inspector's drop-down list puts its current choice besides its value.
    pub combo_choice: combo::ComboChoice,
    /// How the inspector's drop-down list builds its open list and takes the keyboard.
    pub combo_list: combo::ComboList,
    /// Where the focus goes when the `ui-kit` list opens.
    pub combo_open_focus: combo::OpenFocus,
    /// Which option of the open `ui-kit` list carries the selected state.
    pub combo_selected: combo::OptionSelected,
    /// Tour key of the widget focused one pace after the window opens.
    pub focus: Option<String>,
    /// File that receives every logged event.
    pub log: PathBuf,
}

fn parse_args() -> Args {
    let mut args = Args {
        tour: false,
        probe: false,
        step: Duration::from_millis(4000),
        fallback_roles: false,
        stable_live_ids: false,
        name_window: false,
        selection_cue: canvas::SelectionCue::State,
        combo_choice: combo::ComboChoice::Value,
        combo_list: combo::ComboList::Egui,
        combo_open_focus: combo::OpenFocus::Field,
        combo_selected: combo::OptionSelected::Choice,
        focus: None,
        tour_from: 1,
        log: PathBuf::from("spike-log.txt"),
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--tour" => args.tour = true,
            "--probe" => args.probe = true,
            "--fallback-roles" => args.fallback_roles = true,
            "--stable-live-ids" => args.stable_live_ids = true,
            "--name-window" => args.name_window = true,
            "--describe-selected" => {
                args.selection_cue = canvas::SelectionCue::StateAndDescription;
            }
            "--combo-choice" => match it.next().as_deref().and_then(combo::ComboChoice::parse) {
                Some(how) => args.combo_choice = how,
                None => {
                    eprintln!("--combo-choice takes value, child, child-per-choice or description")
                }
            },
            "--combo-list" => match it.next().as_deref().and_then(combo::ComboList::parse) {
                Some(list) => args.combo_list = list,
                None => eprintln!("--combo-list takes egui or ui-kit"),
            },
            "--combo-open-focus" => match it.next().as_deref().and_then(combo::OpenFocus::parse) {
                Some(focus) => args.combo_open_focus = focus,
                None => eprintln!("--combo-open-focus takes field or choice"),
            },
            "--combo-selected" => {
                match it.next().as_deref().and_then(combo::OptionSelected::parse) {
                    Some(selected) => args.combo_selected = selected,
                    None => eprintln!("--combo-selected takes choice or focus"),
                }
            }
            "--focus" => args.focus = it.next(),
            "--tour-from" => {
                if let Some(n) = it.next().and_then(|v| v.parse().ok()) {
                    args.tour_from = n;
                }
            }
            "--step-ms" => {
                if let Some(ms) = it.next().and_then(|v| v.parse().ok()) {
                    args.step = Duration::from_millis(ms);
                }
            }
            "--log" => args.log = it.next().map_or(args.log, PathBuf::from),
            other => eprintln!("unknown argument {other}"),
        }
    }
    args
}

fn main() -> eframe::Result {
    let args = parse_args();
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1240.0, 780.0])
            .with_title(app::TITLE),
        ..Default::default()
    };
    eframe::run_native(
        "spwk-spike-accesskit",
        options,
        Box::new(|cc| Ok(Box::new(app::SpikeApp::new(cc, args)))),
    )
}

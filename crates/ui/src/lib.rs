// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The workbench: the main window of Spurwerk and what it shows.

pub mod api;
mod arrange_command;
mod autosave;
mod autosave_page;
mod browser;
mod catalogue_desk;
mod catalogue_filter;
mod catalogue_panel;
mod catalogue_text;
mod choice;
mod clipboard;
mod command;
mod data_set_dialog;
mod dialog_table;
#[cfg(any(target_os = "linux", test))]
mod display;
pub(crate) mod docking;
mod drawing_command;
mod drawing_dialog;
mod drawing_form;
mod easement_dialog;
mod export_dialog;
mod exporters;
mod file_request;
mod finding_list;
mod floating_notice;
mod import_dialog;
mod inspector;
mod key_map;
mod layer_name;
mod layer_panel;
mod layout_views;
mod look;
mod look_fields;
mod measure_fields;
mod measure_text;
mod menus;
mod object_list;
mod page_preview;
mod parallel_dialog;
mod part_list;
mod path_dialog;
mod plan_command;
mod preferences;
mod project_desk;
mod project_flow;
mod project_settings_dialog;
mod project_text;
mod reserved_keys;
mod settings_dialog;
mod setup;
mod shape_dialog;
mod shortcut_page;
mod shortcut_text;
mod situation;
mod toast_queue;
mod tool_command;
mod track_command;
mod version_dialog;
mod version_text;
mod way_between;
mod workbench;
mod workspace;

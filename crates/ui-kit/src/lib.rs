// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The components of the design system, drawn with the values of a theme (R-UI-23).

mod accessory_control;
pub mod api;
mod button;
mod card;
mod check_box;
mod container;
mod dialog;
mod drop_down;
mod emergency_stop_control;
mod field;
mod floating_list;
mod focus;
mod font;
mod hover;
mod keys;
mod kit;
#[cfg(test)]
#[cfg(windows)]
mod looks;
mod mark;
mod menu_bar;
mod menu_button;
mod menu_list;
mod notice_band;
mod panel_group;
mod paragraph;
mod platform;
mod radio_group;
mod safety_row;
mod safety_symbol;
mod search_field;
mod separator;
mod shortcut_field;
mod shortcut_input;
mod size_picker;
mod slider;
mod state;
mod status_bar;
mod stop_band;
mod style;
mod svg_outline;
mod tab_strip;
mod table;
mod tabs;
#[cfg(test)]
mod test_kit;
mod text;
mod text_field;
mod text_line;
mod throttle;
mod toast;
mod toggle_button;
mod track_power_control;
mod type_ahead;
mod window;

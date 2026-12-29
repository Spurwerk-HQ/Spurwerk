// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The components of the design system, drawn with the values of a theme (R-UI-23).

pub mod api;
mod button;
mod check_box;
mod container;
mod context_menu;
mod control_panel;
mod dialog;
mod drop_down;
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
mod motion;
mod notice_band;
mod number_field;
mod option_row;
mod page_list;
mod panel_group;
mod paragraph;
mod platform;
mod popup;
mod pose;
mod progress_bar;
mod radio_group;
mod safety;
mod search_field;
#[cfg(test)]
mod second_cues;
mod section;
mod separator;
mod shortcut_field;
mod shortcut_input;
mod size_picker;
mod slider;
mod state;
mod status_symbol;
mod style;
mod svg_outline;
mod switch;
mod tab_strip;
mod table;
mod tabs;
#[cfg(test)]
mod test_kit;
mod text;
mod text_area;
mod text_field;
mod text_line;
mod toast;
mod toggle_button;
mod tool_line;
mod type_ahead;
mod window;

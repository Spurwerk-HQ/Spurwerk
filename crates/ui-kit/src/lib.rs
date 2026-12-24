// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The components of the design system, drawn with the values of a theme (R-UI-23).

pub mod api;
mod button;
mod check_box;
mod container;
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
mod panel_group;
mod paragraph;
mod platform;
mod popup;
mod search_field;
mod section;
mod separator;
mod shortcut_field;
mod shortcut_input;
mod state;
mod status_symbol;
mod style;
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
mod type_ahead;
mod window;

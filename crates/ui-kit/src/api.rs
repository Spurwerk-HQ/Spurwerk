// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.
//!
//! The crates of the UI share egui's types, since a component draws into an egui `Ui`.

pub use crate::button::Button;
pub use crate::button::ButtonVariant;
pub use crate::check_box::CheckBox;
pub use crate::dialog::ActionKind;
pub use crate::dialog::Dialog;
pub use crate::dialog::DialogKind;
pub use crate::dialog::DialogOutcome;
pub use crate::drop_down::DropDown;
pub use crate::emergency_stop_control::EmergencyStopControl;
pub use crate::emergency_stop_control::StopState;
pub use crate::kit::Kit;
pub use crate::menu_bar::MenuBar;
pub use crate::notice_band::NoticeBand;
pub use crate::panel_group::PanelGroup;
pub use crate::panel_group::PanelInput;
pub use crate::panel_group::PanelState;
pub use crate::panel_group::PanelTab;
pub use crate::panel_group::focus_panel;
pub use crate::paragraph::Paragraph;
pub use crate::paragraph::ParagraphKind;
pub use crate::platform::Platform;
pub use crate::safety_row::SafetyPlaces;
pub use crate::safety_row::safety_gap;
pub use crate::safety_row::show_safety_row;
pub use crate::separator::Separator;
pub use crate::separator::SeparatorLine;
pub use crate::shortcut_field::ShortcutField;
pub use crate::shortcut_field::ShortcutInput;
pub use crate::shortcut_input::take_shortcut;
pub use crate::status_bar::StatusBar;
pub use crate::status_bar::StatusSegment;
pub use crate::status_bar::StatusTone;
pub use crate::stop_band::StopBand;
pub use crate::stop_band::StopBandFocus;
pub use crate::stop_band::StopLine;
pub use crate::stop_band::StopProgress;
pub use crate::tabs::Tabs;
pub use crate::text_field::FieldAccess;
pub use crate::text_field::TextField;
pub use crate::toast::Toast;
pub use crate::toast::ToastOutcome;
pub use crate::track_power_control::PowerLabel;
pub use crate::track_power_control::PowerState;
pub use crate::track_power_control::TrackPowerControl;
pub use crate::track_power_control::Urgency;
pub use crate::window::has_assistive_technology;
pub use crate::window::name_window;

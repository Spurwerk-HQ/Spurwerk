// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.
//!
//! The crates of the UI share egui's types, since a component draws into an egui `Ui`.

pub use crate::button::Button;
pub use crate::button::ButtonVariant;
pub use crate::check_box::CheckBox;
pub use crate::check_box::CheckState;
pub use crate::control_panel::SignalAspect;
pub use crate::control_panel::TrackState;
pub use crate::control_panel::paint_signal;
pub use crate::control_panel::paint_track;
pub use crate::dialog::ActionKind;
pub use crate::dialog::Dialog;
pub use crate::dialog::DialogKind;
pub use crate::dialog::DialogOutcome;
pub use crate::drop_down::DropDown;
pub use crate::field::LabelPlace;
pub use crate::focus::hold as hold_keys;
pub use crate::focus::is_visible as is_focus_visible;
pub use crate::focus::paint_ring as paint_focus_ring;
pub use crate::font::FallbackFont;
pub use crate::font::print_font;
pub use crate::keys::take_with as take_key;
pub use crate::kit::Kit;
pub use crate::kit::screen_colour;
pub use crate::menu_bar::MenuBar;
pub use crate::notice_band::NoticeBand;
pub use crate::number_field::NumberField;
pub use crate::number_field::NumberMessages;
pub use crate::number_field::NumberText;
pub use crate::panel_group::PanelGroup;
pub use crate::panel_group::PanelInput;
pub use crate::panel_group::PanelState;
pub use crate::panel_group::PanelTab;
pub use crate::panel_group::focus_panel;
pub use crate::paragraph::Paragraph;
pub use crate::paragraph::ParagraphKind;
pub use crate::platform::Platform;
pub use crate::pose::Pose;
pub use crate::radio_group::RadioGroup;
pub use crate::radio_group::RadioLine;
pub use crate::safety::StopControl;
pub use crate::safety::StopPressed;
pub use crate::safety::StopState;
pub use crate::safety::TrackPower;
pub use crate::safety::TrackPowerControl;
pub use crate::safety::TrackPowerLabels;
pub use crate::search_field::SearchField;
pub use crate::search_field::SearchRequest;
pub use crate::section::Section;
pub use crate::separator::Separator;
pub use crate::separator::SeparatorLine;
pub use crate::shortcut_field::ShortcutField;
pub use crate::shortcut_field::ShortcutInput;
pub use crate::shortcut_input::take_shortcut;
pub use crate::slider::Slider;
pub use crate::slider::SliderLine;
pub use crate::status_symbol::Status;
pub use crate::status_symbol::paint_status;
pub use crate::table::Column;
pub use crate::table::ColumnKind;
pub use crate::table::SortDirection;
pub use crate::table::Sorting;
pub use crate::table::Table;
pub use crate::table::TableRequest;
pub use crate::table::TableRows;
pub use crate::tabs::Tabs;
pub use crate::text_field::FieldAccess;
pub use crate::text_field::TextExtent;
pub use crate::text_field::TextField;
pub use crate::toast::Toast;
pub use crate::toast::ToastState;
pub use crate::toggle_button::ToggleButton;
pub use crate::window::has_assistive_technology;
pub use crate::window::name_window;

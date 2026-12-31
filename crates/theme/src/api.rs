// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::alias::FormerName;
pub use crate::bundled::HIGH_CONTRAST_DARK;
pub use crate::bundled::HIGH_CONTRAST_LIGHT;
pub use crate::bundled::LIGHT;
pub use crate::bundled::bundled_themes;
pub use crate::check::FindingMode;
pub use crate::check::ThemeCheck;
pub use crate::check::ThemeFinding;
pub use crate::check::check;
pub use crate::colour::Colour;
pub use crate::contrast::ContrastProblem;
pub use crate::contrast::check_contrast;
pub use crate::dark::dark;
pub use crate::error::ThemeError;
pub use crate::error::ThemeProblem;
pub use crate::fallback::GuardedToken;
pub use crate::font::font_file;
pub use crate::installed::InstalledTheme;
pub use crate::installed::RefusedTheme;
pub use crate::installed::default_theme;
pub use crate::installed::install;
pub use crate::limit::MAX_FILE_BYTES;
pub use crate::line_pattern::LinePattern;
pub use crate::manifest::MANIFEST_NAME;
pub use crate::manifest::Manifest;
pub use crate::manifest::Mode;
pub use crate::manifest::SCHEMA;
pub use crate::pack::Pack;
pub use crate::print::PrintColour;
pub use crate::print::PrintLine;
pub use crate::print::PrintPalette;
pub use crate::print::PrintText;
pub use crate::system_contrast::SystemColours;
pub use crate::system_contrast::SystemContrast;
pub use crate::system_contrast::system_contrast;
pub use crate::template::TemplateFile;
pub use crate::template::template;
pub use crate::theme::Theme;
pub use crate::token::ColourToken;
pub use crate::token::DurationToken;
pub use crate::token::EasingToken;
pub use crate::token::LengthToken;
pub use crate::token::PatternToken;
pub use crate::token::TextToken;
pub use crate::token_file::ThemePlace;
pub use crate::value::ControlPoint;
pub use crate::value::DashPattern;
pub use crate::value::Dip;
pub use crate::value::Easing;
pub use crate::value::TextStyle;
pub use crate::value::Typeface;
pub use crate::value::Weight;
pub use flieder_design::Mode as PrintMode;
pub use flieder_design::Mode as ProfileMode;
pub use flieder_design::document::Heading as PrintHeading;
pub use flieder_design::document::SHEET_TITLE;
pub use flieder_design::document::TABLE as PRINT_TABLE;

/// Smallest inner width of the main window (design system 05 §7), which no theme changes.
pub const MIN_WINDOW_WIDTH: Dip = Dip::new(800.0);

/// Smallest inner height of the main window (design system 05 §7), which no theme changes.
pub const MIN_WINDOW_HEIGHT: Dip = Dip::new(600.0);

/// Smallest width of a dialog (design system 12 §3), which no theme changes.
pub const MIN_DIALOG_WIDTH: Dip = Dip::new(320.0);

/// Width of a dialog with a table (design system 12 §3) where the window has room for it, which no
/// theme changes.
pub const TABLE_DIALOG_WIDTH: Dip = Dip::new(480.0);
/// The width of a dialog with several pages of settings where the window has room for it, the same
/// in every theme (design system 12 §3).
pub const PAGES_DIALOG_WIDTH: Dip = Dip::new(640.0);
/// The least height of such a page where the window has room for it, so that the dialog keeps its
/// size from page to page (design system 12 §3).
pub const PAGES_DIALOG_HEIGHT: Dip = Dip::new(448.0);
/// The width below which the list of pages gives way to a drop-down list (design system 12 §2).
pub const MIN_PAGE_WIDTH: Dip = Dip::new(280.0);

/// Width of a dialog with a print preview (design system 12 §3) where the window has room for it,
/// which no theme changes.
pub const PREVIEW_DIALOG_WIDTH: Dip = Dip::new(960.0);

/// Largest width of a toast (design system 12 §10), which no theme changes.
pub const MAX_TOAST_WIDTH: Dip = Dip::new(360.0);

/// Smallest width and height that the user can give a docked panel (design system 12 §1), which no
/// theme changes.
pub const MIN_PANEL_LENGTH: Dip = Dip::new(96.0);

/// Minimum project summary width for a single-row Flieder workspace header.
pub const WORKSPACE_SUMMARY_MIN: Dip = Dip::new(240.0);

/// Smallest inner width and height of a floating panel window (design system 12 §1), which no
/// theme changes.
pub const MIN_PANEL_WINDOW: [Dip; 2] = [Dip::new(400.0), Dip::new(300.0)];

/// Inner width and height with which a panel begins to float (design system 12 §1), which no theme
/// changes.
pub const NEW_PANEL_WINDOW: [Dip; 2] = [Dip::new(480.0), Dip::new(360.0)];

/// Stroke in dip for protected railway and safety artwork.
pub const RAILWAY_STROKE: f32 = 1.5;

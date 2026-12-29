// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::data_root::DataRootPlace;
pub use crate::data_root::LocateError;
pub use crate::file::ByteLimit;
pub use crate::file::FileError;
pub use crate::file::FileLocation;
pub use crate::file::FileService;
pub use crate::file::Place;
pub use crate::file::WriteContent;
pub use crate::file_chooser::FileAnswer;
pub use crate::file_chooser::FileChooser;
pub use crate::file_chooser::FileKind;
pub use crate::file_chooser::FilePurpose;
pub use crate::file_chooser::FileQuestion;
pub use crate::look::ColourScheme;
pub use crate::look::ContrastColours;
pub use crate::look::LookAsker;
pub use crate::look::LookAsks;
pub use crate::look::LookSource;
pub use crate::look::PlatformContrast;
pub use crate::look::PlatformLook;
pub use crate::look::PlatformMotion;
pub use crate::look::PlatformScheme;
pub use crate::look::Rgb;
pub use crate::look::TextScale;
pub use crate::menu::Availability;
pub use crate::menu::CommandId;
pub use crate::menu::ItemMark;
pub use crate::menu::ItemShortcut;
pub use crate::menu::Marked;
pub use crate::menu::Menu;
pub use crate::menu::MenuEntry;
pub use crate::menu::MenuItem;
pub use crate::menu::PlatformAction;
pub use crate::menu::PlatformItem;
pub use crate::menu_bar::MenuBarError;
pub use crate::menu_bar::MenuReport;
pub use crate::menu_bar::NativeMenuBar;
pub use crate::open::FileOpener;
pub use crate::open::OpenError;
pub use crate::shortcut::Key;
pub use crate::shortcut::Modifiers;
pub use crate::shortcut::Shortcut;
pub use crate::shortcut::ShortcutError;

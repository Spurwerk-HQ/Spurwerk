// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The interface of this crate.

pub use crate::angle::Angle;
pub use crate::article_key::ArticleKey;
pub use crate::bounded_list::BoundedList;
pub use crate::content_hash::ContentHash;
pub use crate::crc32::crc32;
pub use crate::length::Length;
pub use crate::length_unit::LengthUnit;
pub use crate::line_starts::LineStarts;
pub use crate::longest_text::LONGEST_TEXT;
pub use crate::longest_text::is_storable_text;
pub use crate::longest_text::shortened;
pub use crate::message_id::MessageId;
pub use crate::object_id::ObjectId;
pub use crate::plain_line::escaped;
pub use crate::plain_line::is_blank;
pub use crate::plain_line::is_disguising;
pub use crate::plain_line::is_plain_line;
pub use crate::plain_line::is_plain_text;
pub use crate::plain_line::plain_line;
pub use crate::plain_line::plain_text;
pub use crate::plain_line::quoted;
pub use crate::scale::Scale;
pub use crate::toml_depth::MAX_TOML_DEPTH;
pub use crate::toml_depth::TomlTooDeep;
pub use crate::toml_depth::check_toml_depth;
pub use crate::web_address::WebAddress;
pub use crate::windows_1252::windows_1252;

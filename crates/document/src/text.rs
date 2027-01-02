// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Texts that get their words in the language of the document.

use spwk_prices::api::Price;
use spwk_shared_kernel::api::Length;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Scale;

/// Something to read.
#[derive(Clone, Debug, PartialEq)]
pub enum Text {
    /// The user's or a manufacturer's own words, which stay as they are.
    Plain(String),
    /// A message of the program with the values of its variables by name.
    Message(MessageId, Vec<(&'static str, Argument)>),
    /// A length on the layout in the unit of the document.
    Length(Length),
    /// An amount of money with its currency.
    Price(Price),
}

/// The value of a variable in a message.
#[derive(Clone, Debug, PartialEq)]
pub enum Argument {
    /// Words that stay as they are.
    Text(String),
    /// A number of things, which also selects a plural form.
    Count(usize),
    /// A length on the layout in the unit of the user.
    Length(Length),
    /// The number behind the colon of a scale.
    Scale(Scale),
    /// An amount of money with its currency.
    Price(Price),
}

/// A day of the Gregorian calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    /// The year.
    pub year: u16,
    /// The month, from 1.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
}

impl Text {
    /// A text with nothing to read.
    pub const EMPTY: Self = Self::Plain(String::new());

    /// The message `id`, which has no variables.
    #[must_use]
    pub const fn message(id: MessageId) -> Self {
        Self::Message(id, Vec::new())
    }

    /// Whether there is nothing to read.
    #[must_use]
    pub fn is_blank(&self) -> bool {
        matches!(self, Self::Plain(text) if text.trim().is_empty())
    }
}

impl From<MessageId> for Text {
    fn from(id: MessageId) -> Self {
        Self::message(id)
    }
}

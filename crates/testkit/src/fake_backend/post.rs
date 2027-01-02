// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! What the program has to learn from a command station in memory.

use std::mem;

use spwk_hal::api::Alarm;
use spwk_hal::api::Event;
use spwk_hal::api::MessageDirection;
use spwk_shared_kernel::api::Timestamp;

/// What waits for the couriers.
#[derive(Debug, Default)]
pub(super) struct Post {
    pub(super) alarms: Vec<Alarm>,
    pub(super) news: Vec<News>,
}

/// What the program learns beside the alarms, in its order.
#[derive(Debug)]
pub(super) enum News {
    Event(Event),
    Message(Timestamp, MessageDirection, String),
}

impl Post {
    pub(super) fn is_empty(&self) -> bool {
        self.alarms.is_empty() && self.news.is_empty()
    }

    pub(super) fn take_alarms(&mut self) -> Vec<Alarm> {
        mem::take(&mut self.alarms)
    }

    pub(super) fn take_news(&mut self) -> Vec<News> {
        mem::take(&mut self.news)
    }
}

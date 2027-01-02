// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The newest value for a consumer that may hang (04 §5.4).

use std::sync::mpsc;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::SyncSender;
use std::sync::mpsc::TrySendError;
use std::time::Duration;

/// How soon a value is offered again after the consumer has not taken the one before.
pub(crate) const OFFER_PAUSE: Duration = Duration::from_millis(20);

/// Offers the newest value without waiting for the consumer.
#[derive(Debug)]
pub(crate) struct Publisher<T> {
    consumer: SyncSender<T>,
    newest: Option<T>,
    is_offered: bool,
}

/// The consumer's end, with the last value it took.
#[derive(Debug)]
pub(crate) struct Latest<T> {
    offers: Receiver<T>,
    value: T,
}

/// A way for the newest value, which is `first` until something is offered.
pub(crate) fn latest_value<T>(first: T) -> (Publisher<T>, Latest<T>) {
    let (consumer, offers) = mpsc::sync_channel(1);
    let publisher = Publisher {
        consumer,
        newest: None,
        is_offered: false,
    };
    let latest = Latest {
        offers,
        value: first,
    };
    (publisher, latest)
}

impl<T: Clone + PartialEq> Publisher<T> {
    /// Returns how soon it has to be offered again, if the consumer has not taken the last one.
    pub(crate) fn offer(&mut self, value: &T) -> Option<Duration> {
        if self.newest.as_ref() != Some(value) {
            self.newest = Some(value.clone());
            self.is_offered = false;
        }
        if self.is_offered {
            return None;
        }
        match self.consumer.try_send(value.clone()) {
            Err(TrySendError::Full(_)) => Some(OFFER_PAUSE),
            Ok(()) | Err(TrySendError::Disconnected(_)) => {
                self.is_offered = true;
                None
            }
        }
    }
}

impl<T> Latest<T> {
    /// The newest value.
    pub(crate) fn get(&mut self) -> &T {
        if let Some(newest) = self.offers.try_iter().last() {
            self.value = newest;
        }
        &self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_consumer_that_hangs_gets_the_newest_value_in_the_end() {
        let (mut publisher, mut latest) = latest_value(0);
        assert_eq!(*latest.get(), 0);
        assert_eq!(publisher.offer(&1), None);
        assert_eq!(publisher.offer(&2), Some(OFFER_PAUSE));
        assert_eq!(publisher.offer(&3), Some(OFFER_PAUSE));
        assert_eq!(*latest.get(), 1);
        assert_eq!(publisher.offer(&3), None);
        assert_eq!(*latest.get(), 3);
        assert_eq!(publisher.offer(&3), None);
        assert_eq!(*latest.get(), 3);
    }
}

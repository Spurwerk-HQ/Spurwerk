// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The messages that the protocol monitor holds, and those that its filter lets through.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::collections::VecDeque;

use spwk_hal::api::ConnectionId;
use spwk_hal::api::MessageDirection;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Number;
use spwk_l10n::api::Translator;
use spwk_shared_kernel::api::MessageId;
use spwk_shared_kernel::api::Timestamp;
use spwk_ui_kit::api::TableRows;

use crate::message_desk::MonitorEntry;
use crate::record_store::MessageRecord;

/// How many entries are held; the oldest make room for new ones.
const LIMIT: usize = 5000;

/// Milliseconds are the finest that tells messages apart to a reader.
const TIME_DECIMALS: usize = 3;

/// What a column of the table shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MessageColumn {
    Time,
    Connection,
    Direction,
    Text,
}

/// The entries with the numbers of those that are shown.
#[derive(Debug, Default)]
pub(super) struct Recorded {
    connections: BTreeMap<ConnectionId, String>,
    entries: VecDeque<MonitorEntry>,
    /// The number of the oldest entry; numbers are never given twice.
    first: u64,
    /// The numbers of the entries that match, the oldest first.
    matching: VecDeque<u64>,
    /// The words that an entry needs, in lower case.
    words: Vec<String>,
    /// The language in which the entries were compared with the words.
    language: String,
}

/// The entries that match, the newest first.
#[derive(Debug)]
pub(super) struct Rows<'a> {
    pub(super) recorded: &'a Recorded,
    pub(super) translator: &'a Translator,
    pub(super) columns: &'a [MessageColumn],
    /// The number of the entry that the user chose.
    pub(super) selected: Option<u64>,
}

impl Recorded {
    /// Adds `entries`, the oldest first, and lets go of the oldest beyond the limit.
    pub(super) fn add(&mut self, entries: Vec<MonitorEntry>, translator: &Translator) {
        for entry in entries {
            if self.entries.len() == LIMIT {
                self.entries.pop_front();
                self.first += 1;
            }
            if self.matches(&entry, translator) {
                self.matching.push_back(self.next());
            }
            self.entries.push_back(entry);
        }
        while self.matching.front().is_some_and(|one| *one < self.first) {
            self.matching.pop_front();
        }
    }

    /// Learns the name of a connection, which stays known once the connection is gone.
    pub(super) fn name(&mut self, connection: ConnectionId, name: &str) {
        if self.connections.get(&connection).map(String::as_str) != Some(name) {
            self.connections.insert(connection, name.to_owned());
        }
    }

    /// Whether the messages can be from more than one connection.
    pub(super) fn has_several_connections(&self) -> bool {
        self.connections.len() > 1
    }

    /// Shows only the entries in whose texts every word of `filter` stands.
    pub(super) fn filter(&mut self, filter: &str, translator: &Translator) {
        let filter = filter.to_lowercase();
        let is_same = self
            .words
            .iter()
            .map(String::as_str)
            .eq(filter.split_whitespace());
        if is_same && self.language == translator.tag() {
            return;
        }
        self.words = filter.split_whitespace().map(str::to_owned).collect();
        translator.tag().clone_into(&mut self.language);
        let matching = (self.first..).zip(&self.entries);
        let matching = matching.filter(|(_, entry)| self.matches(entry, translator));
        self.matching = matching.map(|(number, _)| number).collect();
    }

    /// Forgets every entry.
    pub(super) fn clear(&mut self) {
        self.first = self.next();
        self.entries.clear();
        self.matching.clear();
    }

    pub(super) fn count(&self) -> usize {
        self.entries.len()
    }

    /// Everything that is held, to be written into a file.
    pub(super) fn copy(&self) -> MessageRecord {
        MessageRecord {
            connections: self.connections.clone(),
            entries: self.entries.iter().cloned().collect(),
        }
    }

    /// The number that the next entry gets.
    fn next(&self) -> u64 {
        self.first
            .saturating_add(u64::try_from(self.entries.len()).unwrap_or(u64::MAX))
    }

    fn entry(&self, number: u64) -> Option<&MonitorEntry> {
        let index = usize::try_from(number.checked_sub(self.first)?).ok()?;
        self.entries.get(index)
    }

    fn matches(&self, entry: &MonitorEntry, translator: &Translator) -> bool {
        if self.words.is_empty() {
            return true;
        }
        let columns = [
            MessageColumn::Connection,
            MessageColumn::Direction,
            MessageColumn::Text,
        ];
        let texts = columns.map(|column| self.text(entry, column, translator).to_lowercase());
        let is_in_texts = |word: &String| texts.iter().any(|text| text.contains(word));
        self.words.iter().all(is_in_texts)
    }

    fn text<'a>(
        &'a self,
        entry: &'a MonitorEntry,
        column: MessageColumn,
        translator: &'a Translator,
    ) -> Cow<'a, str> {
        match (entry, column) {
            (MonitorEntry::Message(message), MessageColumn::Time) => {
                Cow::Owned(time(message.at, translator))
            }
            (MonitorEntry::Message(message), MessageColumn::Connection) => {
                let name = self.connections.get(&message.connection);
                Cow::Borrowed(name.map_or("", String::as_str))
            }
            (MonitorEntry::Message(message), MessageColumn::Direction) => {
                translator.text(match message.direction {
                    MessageDirection::Sent => MessageId::new("monitor-sent"),
                    MessageDirection::Received => MessageId::new("monitor-received"),
                })
            }
            (MonitorEntry::Message(message), MessageColumn::Text) => Cow::Borrowed(&message.text),
            (MonitorEntry::Missed(count), MessageColumn::Text) => {
                let count = Arguments::new().number("count", whole(*count));
                Cow::Owned(translator.text_with(MessageId::new("monitor-missed"), &count))
            }
            (MonitorEntry::Missed(_), _) => Cow::Borrowed(""),
        }
    }
}

impl Rows<'_> {
    /// The number of the newest entry that matches.
    pub(super) fn newest(&self) -> Option<u64> {
        self.recorded.matching.back().copied()
    }

    /// The number of the entry in the row at `row`.
    pub(super) fn number(&self, row: usize) -> Option<u64> {
        let index = self.count().checked_sub(row.checked_add(1)?)?;
        self.recorded.matching.get(index).copied()
    }

    /// The row with the entry that has this number.
    pub(super) fn row_of(&self, number: u64) -> Option<usize> {
        let index = self.recorded.matching.binary_search(&number).ok()?;
        self.count().checked_sub(index.checked_add(1)?)
    }

    /// Everything about the entry that the user chose, which its cells may cut.
    pub(super) fn selected_text(&self) -> Option<String> {
        let row = self.row_of(self.selected?)?;
        let texts = (0..self.columns.len()).map(|column| self.text(row, column));
        let texts: Vec<_> = texts.filter(|text| !text.is_empty()).collect();
        Some(texts.join(", "))
    }
}

impl TableRows for Rows<'_> {
    fn count(&self) -> usize {
        self.recorded.matching.len()
    }

    fn id(&self, row: usize) -> u64 {
        self.number(row).unwrap_or(u64::MAX)
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let entry = self
            .number(row)
            .and_then(|number| self.recorded.entry(number));
        match (entry, self.columns.get(column)) {
            (Some(entry), Some(column)) => self.recorded.text(entry, *column, self.translator),
            _ => Cow::Borrowed(""),
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        self.selected.is_some() && self.number(row) == self.selected
    }
}

/// A count for a message.
pub(super) fn whole(value: u64) -> Number {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a count is far below 2^53 and only shown"
    )]
    let value = value as f64;
    Number { value, decimals: 0 }
}

/// The seconds from the start of the program.
fn time(at: Timestamp, translator: &Translator) -> String {
    let seconds = Number {
        value: at.since(Timestamp::default()).as_secs_f64(),
        decimals: TIME_DECIMALS,
    };
    let seconds = Arguments::new().number("seconds", seconds);
    translator.text_with(MessageId::new("monitor-seconds"), &seconds)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use spwk_l10n::api::Languages;

    use super::*;
    use crate::message_desk::NotedMessage;

    fn translator(language: &str) -> Translator {
        Translator::new(&Languages::bundled().unwrap(), language).unwrap()
    }

    fn message(index: u64) -> MonitorEntry {
        MonitorEntry::Message(NotedMessage {
            connection: ConnectionId::new(1),
            at: Timestamp::from_start(Duration::from_millis(index)),
            direction: MessageDirection::Sent,
            text: format!("message {index}"),
        })
    }

    fn texts(recorded: &Recorded, translator: &Translator) -> Vec<String> {
        let rows = Rows {
            recorded,
            translator,
            columns: &[MessageColumn::Text],
            selected: None,
        };
        (0..rows.count())
            .map(|row| rows.text(row, 0).into_owned())
            .collect()
    }

    #[test]
    fn the_oldest_entries_make_room_and_numbers_stay() {
        let translator = translator("en-GB");
        let mut recorded = Recorded::default();
        let limit = u64::try_from(LIMIT).unwrap();
        recorded.add((0..limit + 2).map(message).collect(), &translator);
        assert_eq!(recorded.count(), LIMIT);
        let rows = Rows {
            recorded: &recorded,
            translator: &translator,
            columns: &[MessageColumn::Text],
            selected: Some(2),
        };
        assert_eq!(rows.newest(), Some(limit + 1));
        assert_eq!(rows.row_of(2), Some(LIMIT - 1));
        assert_eq!(rows.row_of(1), None);
        assert_eq!(rows.number(LIMIT), None);
        assert_eq!(rows.selected_text().as_deref(), Some("message 2"));
    }

    #[test]
    fn the_filter_covers_what_is_there_and_what_comes() {
        let english = translator("en-GB");
        let mut recorded = Recorded::default();
        recorded.add((0..3).map(message).collect(), &english);
        recorded.filter("SENT 1", &english);
        assert_eq!(texts(&recorded, &english), ["message 1"]);
        recorded.add((10..12).map(message).collect(), &english);
        let expected = ["message 11", "message 10", "message 1"];
        assert_eq!(texts(&recorded, &english), expected);

        let german = translator("de-DE");
        recorded.filter("SENT 1", &german);
        assert_eq!(texts(&recorded, &german), [""; 0]);
        recorded.filter("", &german);
        assert_eq!(texts(&recorded, &german).len(), 5);
    }

    #[test]
    fn several_connections_are_told_apart_by_their_names() {
        let translator = translator("en-GB");
        let mut recorded = Recorded::default();
        recorded.name(ConnectionId::new(1), "Station");
        assert!(!recorded.has_several_connections());
        recorded.name(ConnectionId::new(2), "Cellar");
        assert!(recorded.has_several_connections());
        recorded.add(vec![message(1), MonitorEntry::Missed(2)], &translator);
        let rows = Rows {
            recorded: &recorded,
            translator: &translator,
            columns: &[MessageColumn::Connection],
            selected: None,
        };
        assert_eq!([rows.text(0, 0), rows.text(1, 0)], ["", "Station"]);
        recorded.filter("station", &translator);
        assert_eq!(texts(&recorded, &translator), ["message 1"]);
    }

    #[test]
    fn a_cleared_record_gives_no_number_twice() {
        let translator = translator("en-GB");
        let mut recorded = Recorded::default();
        recorded.add((0..3).map(message).collect(), &translator);
        recorded.clear();
        assert_eq!(recorded.count(), 0);
        recorded.add(vec![message(7)], &translator);
        assert_eq!(recorded.matching, [3]);
        assert_eq!(texts(&recorded, &translator), ["message 7"]);
    }
}

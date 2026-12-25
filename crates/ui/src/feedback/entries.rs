// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! The rows of the feedback: the inputs and the locomotives that answer.

use std::borrow::Cow;

use spwk_hal::api::Detection;
use spwk_hal::api::FeedbackInput;
use spwk_hal::api::Occupancy;
use spwk_l10n::api::Arguments;
use spwk_l10n::api::Translator;
use spwk_runtime::api::ConnectionState;
use spwk_runtime::api::InputState;
use spwk_shared_kernel::api::MessageId;
use spwk_ui_kit::api::SortDirection;
use spwk_ui_kit::api::TableRows;

/// The column with the state; the other one names what reports it.
pub(super) const STATE_COLUMN: usize = 1;

/// Above the bits that hold the number of an input in an ID.
const ADDRESS_SHIFT: u32 = 16;

/// Set in the IDs of the locomotives.
const LOCOMOTIVE_BIT: u64 = 1 << 32;

/// Something that a detector reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Entry {
    Locomotive(Detection),
    Input(InputState),
}

/// The rows that are shown.
#[derive(Debug)]
pub(super) struct Entries<'a> {
    pub(super) translator: &'a Translator,
    pub(super) shown: Vec<Entry>,
    /// The ID of the row that the user works with.
    pub(super) selected: Option<u64>,
}

/// Everything that the detectors of `station` report, the locomotives first.
pub(super) fn of(station: &ConnectionState) -> Vec<Entry> {
    let locomotives = station.detected.iter().copied().map(Entry::Locomotive);
    let inputs = station.inputs.iter().copied().map(Entry::Input);
    locomotives.chain(inputs).collect()
}

/// Sorts `entries` by a column; what has the same state stays in its order.
pub(super) fn sorted(
    mut entries: Vec<Entry>,
    column: usize,
    direction: SortDirection,
) -> Vec<Entry> {
    if column == STATE_COLUMN {
        entries.sort_by_key(|entry| entry.rank());
    }
    if direction == SortDirection::Descending {
        entries.reverse();
    }
    entries
}

/// The entries in whose texts every word of `filter` stands.
pub(super) fn matching(
    mut entries: Vec<Entry>,
    filter: &str,
    translator: &Translator,
) -> Vec<Entry> {
    let filter = filter.to_lowercase();
    let words: Vec<_> = filter.split_whitespace().collect();
    if !words.is_empty() {
        entries.retain(|entry| {
            let texts = [entry.source(translator), entry.state(translator)];
            let texts = texts.map(|text| text.to_lowercase());
            let is_in_texts = |word: &&str| texts.iter().any(|text| text.contains(word));
            words.iter().all(is_in_texts)
        });
    }
    entries
}

impl Entry {
    /// A number that stays the same as long as the entry is about the same thing.
    pub(super) fn id(self) -> u64 {
        let number =
            |input: FeedbackInput| u64::from(u16::from_be_bytes([input.module, input.contact]));
        match self {
            Self::Input(state) => number(state.input),
            Self::Locomotive(detection) => {
                let address = u64::from(detection.address.get()) << ADDRESS_SHIFT;
                LOCOMOTIVE_BIT | address | detection.input.map_or(0, number)
            }
        }
    }

    /// The place of its state when the entries are sorted by it.
    const fn rank(self) -> u8 {
        match self {
            Self::Locomotive(_) => 0,
            Self::Input(state) => match state.occupancy {
                Some(Occupancy::Occupied) => 1,
                Some(Occupancy::Free) => 2,
                None => 3,
            },
        }
    }

    /// What reports.
    fn source(self, translator: &Translator) -> Cow<'_, str> {
        match self {
            Self::Input(state) => {
                let id = MessageId::new("feedback-input");
                with_input(translator, id, state.input).into()
            }
            Self::Locomotive(detection) => {
                let address = detection.address.get().to_string();
                let address = Arguments::new().text("address", &address);
                let id = MessageId::new("feedback-locomotive");
                translator.text_with(id, &address).into()
            }
        }
    }

    /// What it reports.
    fn state(self, translator: &Translator) -> Cow<'_, str> {
        translator.text(match self {
            Self::Locomotive(Detection {
                input: Some(input), ..
            }) => {
                let id = MessageId::new("feedback-railcom-at");
                return with_input(translator, id, input).into();
            }
            Self::Locomotive(Detection { input: None, .. }) => MessageId::new("feedback-railcom"),
            Self::Input(state) => match state.occupancy {
                Some(Occupancy::Occupied) => MessageId::new("feedback-occupied"),
                Some(Occupancy::Free) => MessageId::new("feedback-free"),
                None => MessageId::new("feedback-unknown"),
            },
        })
    }
}

/// A message about an input, whose numbers are written without separators.
fn with_input(translator: &Translator, id: MessageId, input: FeedbackInput) -> String {
    let [module, contact] = [input.module, input.contact].map(|number| number.to_string());
    let input = Arguments::new()
        .text("module", &module)
        .text("contact", &contact);
    translator.text_with(id, &input)
}

impl TableRows for Entries<'_> {
    fn count(&self) -> usize {
        self.shown.len()
    }

    fn id(&self, row: usize) -> u64 {
        self.shown.get(row).map_or(u64::MAX, |entry| entry.id())
    }

    fn text(&self, row: usize, column: usize) -> Cow<'_, str> {
        let Some(entry) = self.shown.get(row) else {
            return Cow::Borrowed("");
        };
        if column == STATE_COLUMN {
            entry.state(self.translator)
        } else {
            entry.source(self.translator)
        }
    }

    fn is_selected(&self, row: usize) -> bool {
        self.shown.get(row).map(|entry| entry.id()) == self.selected && self.selected.is_some()
    }
}

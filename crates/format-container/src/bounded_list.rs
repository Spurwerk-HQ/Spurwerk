// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lists of a part that stop at their limit.

use std::fmt;
use std::fmt::Formatter;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::Deserializer;
use serde::de::Error;
use serde::de::SeqAccess;
use serde::de::Visitor;

/// Reads a list with up to `most` values, and none behind them.
///
/// # Errors
///
/// Returns an error if the list is longer or a value cannot be read.
pub fn bounded_list<'de, D, T>(deserializer: D, most: usize) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    deserializer.deserialize_seq(BoundedList {
        most,
        values: PhantomData,
    })
}

struct BoundedList<T> {
    most: usize,
    values: PhantomData<T>,
}

impl<'de, T: Deserialize<'de>> Visitor<'de> for BoundedList<T> {
    type Value = Vec<T>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "a list with up to {} values", self.most)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Vec<T>, A::Error> {
        let mut values = Vec::new();
        while let Some(value) = list.next_element()? {
            if values.len() == self.most {
                return Err(A::Error::invalid_length(self.most + 1, &self));
            }
            values.push(value);
        }
        Ok(values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_stops_at_its_limit() {
        let read = |json: &str| {
            let mut json = serde_json::Deserializer::from_str(json);
            let list: Result<Vec<u8>, _> = bounded_list(&mut json, 3);
            list.map_err(|error| error.to_string())
        };
        assert_eq!(read("[]"), Ok(vec![]));
        assert_eq!(read("[1,2,3]"), Ok(vec![1, 2, 3]));
        // What follows the fourth value would be an error of its own.
        let longer = read("[1,2,3,4,?").unwrap_err();
        assert!(longer.contains("a list with up to 3 values"), "{longer}");
    }
}

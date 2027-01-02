// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Lists that take no more memory than their limit allows.

use std::fmt;
use std::fmt::Formatter;
use std::marker::PhantomData;

use serde::Deserialize;
use serde::Deserializer;
use serde::de::IgnoredAny;
use serde::de::SeqAccess;
use serde::de::Visitor;

/// Reads a list and keeps its first `MOST` values and one more, which tells that it is too long.
///
/// # Errors
///
/// The error says which value cannot be read.
pub(crate) fn kept<'de, D, T, const MOST: usize>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    deserializer.deserialize_seq(Kept::<T, MOST>(PhantomData))
}

struct Kept<T, const MOST: usize>(PhantomData<T>);

impl<'de, T: Deserialize<'de>, const MOST: usize> Visitor<'de> for Kept<T, MOST> {
    type Value = Vec<T>;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("a list")
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut list: A) -> Result<Vec<T>, A::Error> {
        let mut values = Vec::new();
        while values.len() <= MOST {
            let Some(value) = list.next_element()? else {
                return Ok(values);
            };
            values.push(value);
        }
        while list.next_element::<IgnoredAny>()?.is_some() {}
        Ok(values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_keeps_one_value_more_than_its_limit() {
        let read = |json: &str| {
            let mut json = serde_json::Deserializer::from_str(json);
            let list: Result<Vec<u8>, _> = kept::<_, _, 3>(&mut json);
            list.ok().filter(|_| json.end().is_ok())
        };
        assert_eq!(read("[]"), Some(vec![]));
        assert_eq!(read("[1,2,3]"), Some(vec![1, 2, 3]));
        assert_eq!(read("[1,2,3,4,5,\"6\"]"), Some(vec![1, 2, 3, 4]));
        assert_eq!(read("[1,2,3,4,?]"), None);
    }
}

// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: The Spurwerk contributors

//! How much a message holds together with everything that it refers to.
//!
//! The formatter goes through a term again at every reference to it. It counts placeables, but not
//! the references in the arguments of a call, so a short message could make it copy a long term
//! thousands of times whenever its text is shown.

use std::collections::HashMap;

use crate::limit::MAX_EXPANDED_BYTES;
use crate::outline::Pattern;

/// A pattern whose references are being followed.
struct Node {
    /// The bytes of the pattern and of the references followed so far.
    size: usize,
    /// How many references are left to follow.
    waiting: usize,
    /// The patterns that refer to this one, once for every reference.
    users: Vec<usize>,
}

/// The IDs of the messages and terms in `patterns` that are too large to be formatted.
pub(crate) fn overgrown<'a>(patterns: &[Pattern<'a>]) -> impl Iterator<Item = &'a str> {
    let sizes = sizes(patterns);
    patterns.iter().zip(sizes).filter_map(|(pattern, size)| {
        let fits = size.is_some_and(|size| size <= MAX_EXPANDED_BYTES);
        (pattern.name.is_value() && !fits).then_some(pattern.name.entry)
    })
}

/// The bytes of each pattern with everything that it refers to, counted at every reference, or
/// `None` where a pattern leads back to itself.
pub(crate) fn sizes(patterns: &[Pattern<'_>]) -> Vec<Option<usize>> {
    let mut nodes = nodes(patterns);
    let places = nodes.iter().enumerate();
    let mut ready: Vec<_> = places
        .filter_map(|(place, node)| (node.waiting == 0).then_some(place))
        .collect();
    while let Some(node) = ready.pop().and_then(|place| nodes.get_mut(place)) {
        let size = node.size;
        for user in std::mem::take(&mut node.users) {
            let Some(node) = nodes.get_mut(user) else {
                continue;
            };
            node.size = node.size.saturating_add(size);
            node.waiting -= 1;
            if node.waiting == 0 {
                ready.push(user);
            }
        }
    }
    let size = |node: Node| (node.waiting == 0).then_some(node.size);
    nodes.into_iter().map(size).collect()
}

/// The patterns with their references to one another; one to a missing pattern does not count.
fn nodes(patterns: &[Pattern<'_>]) -> Vec<Node> {
    let mut places = HashMap::with_capacity(patterns.len());
    for (place, pattern) in patterns.iter().enumerate() {
        // The formatter takes the first of several attributes with the same name.
        places.entry(pattern.name).or_insert(place);
    }
    let node = |pattern: &Pattern<'_>| Node {
        size: pattern.length,
        waiting: 0,
        users: Vec::new(),
    };
    let mut nodes: Vec<_> = patterns.iter().map(node).collect();
    for (user, pattern) in patterns.iter().enumerate() {
        for used in pattern
            .references
            .iter()
            .filter_map(|name| places.get(name))
        {
            if let Some(node) = nodes.get_mut(*used) {
                node.users.push(user);
            }
            if let Some(node) = nodes.get_mut(user) {
                node.waiting += 1;
            }
        }
    }
    nodes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::outline;

    fn sizes_of(text: &str) -> Vec<Option<usize>> {
        sizes(&outline::read(text).unwrap())
    }

    #[test]
    fn a_reference_counts_every_time() {
        let text = "-t = xy\na = { -t }{ b(-t, c: -t) }\nb = { b.t }\n .t = z\n";
        assert_eq!(sizes_of(text), [8, 71, 20, 8].map(Some));
        assert_eq!(
            sizes_of("a = { NUMBER($b, b: 1) }\nb = { a }\n")[0],
            Some(25)
        );
    }

    #[test]
    fn a_circle_has_no_size() {
        let text = "a = { b }\nb = { -c(d) }\n-c = x\nd = { a }\ne = { d }\nf = x\n";
        let expected = [None, None, Some(7), None, None, Some(6)];
        assert_eq!(sizes_of(text), expected);
    }

    #[test]
    fn a_long_chain_and_a_doubled_one_have_an_end() {
        let link = |index| format!("m{index} = {{ m{} }}\n", index + 1);
        let chain: String = (0..20_000).map(link).collect();
        assert_eq!(sizes_of(&chain)[0], Some(chain.len()));
        let link = |index| format!("m{index} = {{ m{0} }}{{ m{0} }}\n", index + 1);
        let doubled: String = (0..100).map(link).collect();
        assert_eq!(sizes_of(&doubled)[0], Some(usize::MAX));
    }

    #[test]
    fn a_message_grows_by_what_it_refers_to() {
        let term = format!("-t = {}\n", "x".repeat(MAX_EXPANDED_BYTES / 4));
        let calls = |count: usize| format!("{term}a = {{ -t({}) }}\n", vec!["-t"; count].join(","));
        let ids = |text: &str| overgrown(&outline::read(text).unwrap()).count();
        assert_eq!(ids(&calls(2)), 0);
        assert_eq!(ids(&calls(3)), 1);
    }
}

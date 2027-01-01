# Download fields in draft.3

> **Doc type:** Living spec — synthetic receipt recovery in the joint trial. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the joint trial](comparison-setup.md#run) · [Test cases](download-cases.md) · [Contract](openapi.json)

## Scope

Check the single range in a request against a previously checked prefix.
Select the receipt, inventory, restore generation and pairing beforehand.
Recheck access on every response. The trial supplies the access decision
and the individual field values after HTTP framing. An absent field has
zero values. Reject duplicates, weak tags and a different case in a tag.

Use the [file transfer rules](../0.1.0-draft.2/README.md#file-transfer)
and the exact field spellings in the download operation. Each decimal
component has one to eight ASCII digits. Leading zeroes are valid here.
The first byte is the retained length. A supplied end is inclusive and
cannot precede the start. Limit it to the last available byte. An open end
means all remaining bytes.

For 206 require the saved version, matching boundaries, complete length
and exactly the requested bytes. Keep an intermediate prefix private.
For 200 require `Accept-Ranges: bytes` and discard the prefix, including
when the new file is shorter. Compare the whole file even when the last
response contained just a suffix. A 416 cannot supply data. Its problem
body is covered by the [refusal checks](raw-inventory.md).

The [shared recovery code](../0.1.0-draft.2/receipt-trial.md) compares
all reconstructed bytes against the fixed six-byte file. The joint
procedure independently derives its `Repr-Digest` with SHA-256 and
Base64. The test only recognises the two synthetic strong tags and
the expected current representation. It does not parse a general HTTP
message, authenticate a peer, import a document or persist partial data.

Checked [RFC 9110 §13.1.5](https://www.rfc-editor.org/rfc/rfc9110.html#section-13.1.5),
[§14](https://www.rfc-editor.org/rfc/rfc9110.html#section-14) and
[RFC 9530 §3](https://www.rfc-editor.org/rfc/rfc9530.html#section-3)
on 24 December 2026. The contract narrows the available field forms.

## Single byte range

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Parse one contract range against the retained synthetic prefix.

use super::{Prefix, Tag};

pub(super) const CURRENT_TAG: &str = "\"r2\"";
pub(super) const OLD_TAG: &str = "\"r1\"";

#[derive(Clone, Copy)]
pub(super) struct Request<'a> {
    pub(super) range: &'a [&'a str],
    pub(super) if_range: &'a [&'a str],
}

const MAX_DIGITS: usize = 8;

fn count(text: &str) -> Option<usize> {
    if !(1..=MAX_DIGITS).contains(&text.len()) || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

pub(super) fn requested_end(saved: Prefix<'_>, request: Request<'_>) -> Option<usize> {
    let [range] = request.range else { return None };
    let expected = match saved.meta.tag {
        Tag(1) => OLD_TAG,
        Tag(2) => CURRENT_TAG,
        _ => return None,
    };
    if request.if_range != [expected] || range.len() > "bytes=-".len() + 2 * MAX_DIGITS {
        return None;
    }
    let (first, last) = range.strip_prefix("bytes=")?.split_once('-')?;
    let first = count(first)?;
    if first != saved.bytes.len() || first >= saved.meta.length.0 {
        return None;
    }
    let limit = saved.meta.length.0.checked_sub(1)?;
    let end = if last.is_empty() {
        limit
    } else {
        count(last)?.min(limit)
    };
    (end >= first).then_some(end)
}

pub(super) fn matches_interval(values: &[&str], first: usize, end: usize) -> bool {
    let [range] = values else { return false };
    if range.len() > "bytes -/".len() + 3 * MAX_DIGITS {
        return false;
    }
    let Some((pair, size)) = range.strip_prefix("bytes ").and_then(|v| v.split_once('/')) else {
        return false;
    };
    let Some((start, last)) = pair.split_once('-') else {
        return false;
    };
    count(start) == Some(first)
        && count(last) == Some(end)
        && count(size) == Some(super::HEAD.length.0)
}
```

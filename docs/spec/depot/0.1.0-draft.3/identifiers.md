# Shared identifiers in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Read envelopes](raw-reads.md) · [Receipt fields](receipt-fields.md) · [Exchange schema](exchange.json)

Apply the schema's `id` rule to the entire decoded value. The permitted
alphabet contains only ASCII, so byte and character counts agree.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check identifiers shared by read and write replies.

const MAX_ID_BYTES: usize = 64;

pub(crate) fn valid_id(id: &str) -> bool {
    (1..=MAX_ID_BYTES).contains(&id.len())
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
}
```

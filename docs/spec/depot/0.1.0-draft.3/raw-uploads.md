# Final upload receipts in draft.3

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Run the fixtures](comparison-setup.md#run) · [Receipt schema](exchange.json) · [Operation responses](openapi.json)

## Scope

Check the [photo](../0.1.0-draft.2/examples/upload.json) projected to
draft.3 and a [document](examples/document.json) at the exchange limit.
The joint comparison rebuilds the synthetic document from 50 one MiB
blocks and checks both clients' suffixes and the complete SHA-256.
The marker bytes exercise transfer accounting only. They are not a PDF.

Start with an authorised creation or append, its original pairing,
valid context and operation IDs, and a checked stored-file Location at
the confirmed origin. Pass the single parsed completion flag. Require
201 and `?1`. A partial response cannot provide a stored file. Check
the inventory, category and ID from the location against the request
and body. The approved media type determines the category. Compare
the whole byte count and digest with the original declaration.

The [shared reader](receipt-fields.md#token-limits-before-decoding) bounds
text and digit runs before decoding the closed body. The trial
accepts only positive unsigned digit tokens for byte counts. Integral
spellings such as `3145728.0` and `3145728e0` are unsupported even though
JSON Schema treats them as integers. Never round a fractional size.
The 20 MiB photo and 50 MiB document limits apply to exchange only.

Before completing a transfer the [caller](../0.1.0-draft.2/interim-comparison.md)
must verify the active ticket, current access and that all bytes were sent.
This comparison leaves content inspection, origin checks, transport and
header parsing to other checks. It makes no decision about retrying a
partial creation or linking a stored file to a record.

Checked the [resumable upload draft 16](https://www.ietf.org/archive/id/draft-ietf-httpbis-resumable-upload-16.html),
[RFC 9530 §3](https://www.rfc-editor.org/rfc/rfc9530.html#section-3) and
[JSON Schema validation §6.1.1](https://json-schema.org/draft/2020-12/json-schema-validation#section-6.1.1)
on 24 December 2026.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Match a final upload reply to the authorised file and its stored location.

use super::identifier::valid_id;
use super::receipt_fields::{self, Context, Rule, exact};

const MIB: u64 = 1 << 20;
const PHOTO_LIMIT: u64 = 20 * MIB;
const DOCUMENT_LIMIT: u64 = 50 * MIB;
const SHA256_DIGITS: usize = 64;

#[derive(Clone, Copy)]
struct Transfer<'a> {
    context: Context<'a>,
    operation: &'a str,
    media_type: &'a str,
    bytes: u64,
    sha256: &'a str,
}

#[derive(Clone, Copy)]
struct StoredFile<'a> {
    inventory: &'a str,
    category: &'a str,
    id: &'a str,
}

impl Transfer<'_> {
    fn matches(self, status: u16, complete: &str, location: StoredFile<'_>, body: &[u8]) -> bool {
        if status != 201
            || complete != "?1"
            || self.context.inventory != location.inventory
            || !valid_id(location.id)
            || !self.permits(location.category)
            || self.sha256.len() != SHA256_DIGITS
            || !self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        {
            return false;
        }
        receipt_fields::matches(
            body,
            [
                ("context", Rule::Context(self.context)),
                ("operation", exact(self.operation)),
                ("fileId", exact(location.id)),
                ("category", exact(location.category)),
                ("mediaType", exact(self.media_type)),
                ("size", Rule::Bytes(self.bytes)),
                ("sha256", exact(self.sha256)),
            ],
        )
    }

    fn permits(self, category: &str) -> bool {
        let maximum = match (category, self.media_type) {
            ("photo", "image/jpeg" | "image/png" | "image/heic" | "image/webp") => PHOTO_LIMIT,
            (
                "document",
                "application/pdf"
                | "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
                | "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
                | "application/vnd.oasis.opendocument.text"
                | "application/vnd.oasis.opendocument.spreadsheet",
            ) => DOCUMENT_LIMIT,
            _ => return false,
        };
        (1..=maximum).contains(&self.bytes)
    }
}

const PHOTO: &str = include_str!("../../examples/upload.json");
const DOCUMENT: &str = include_str!("../../current/document.json");
const IMAGE: Transfer<'static> = Transfer {
    context: Context {
        instance: "test-site",
        inventory: "sample-ho",
        generation: "g1",
    },
    operation: "op21",
    media_type: "image/heic",
    bytes: 3_145_728,
    sha256: "5d41402abc4b2a76b9719d911017c5925d41402abc4b2a76b9719d911017c592",
};
const MANUAL: Transfer<'static> = Transfer {
    context: IMAGE.context,
    operation: "op-doc",
    media_type: "application/pdf",
    bytes: 52_428_800,
    sha256: "2eb4ce444bc900d72f0fd674de5a8880709a9b4089fad5dc41911276964bad40",
};
const PICTURE: StoredFile<'static> = StoredFile {
    inventory: "sample-ho",
    category: "photo",
    id: "photo-0042",
};
const BOOK: StoredFile<'static> = StoredFile {
    inventory: "sample-ho",
    category: "document",
    id: "document-0050",
};

#[test]
fn only_completion_can_supply_a_stored_file() {
    for (transfer, location, body) in [(IMAGE, PICTURE, PHOTO), (MANUAL, BOOK, DOCUMENT)] {
        for status in [104, 200, 201, 204, 301, 400, 409] {
            for complete in ["", "?0", "?1", "?1\n", "?1, ?1"] {
                assert_eq!(
                    transfer.matches(status, complete, location, body.as_bytes()),
                    status == 201 && complete == "?1"
                );
            }
        }
        assert!(!transfer.matches(201, "?1", location, b""));
    }
}

#[test]
fn the_confirmed_location_and_body_identify_one_file() {
    for wrong in [
        StoredFile {
            inventory: "Sample-ho",
            ..BOOK
        },
        StoredFile {
            category: "photo",
            ..BOOK
        },
        StoredFile {
            id: "document-0051",
            ..BOOK
        },
    ] {
        assert!(!MANUAL.matches(201, "?1", wrong, DOCUMENT.as_bytes()));
    }
    for (id, valid) in [
        ("_", true),
        ("Z9-_".repeat(16).as_str(), true),
        ("", false),
        ("A".repeat(65).as_str(), false),
        ("a/b", false),
        ("t?", false),
    ] {
        let body = DOCUMENT.replace(BOOK.id, id);
        let location = StoredFile { id, ..BOOK };
        assert_eq!(MANUAL.matches(201, "?1", location, body.as_bytes()), valid);
    }
}

#[test]
fn a_different_transfer_cannot_complete_the_pending_one() {
    for (original, replacement) in [
        ("draft.3", "draft.2"),
        ("test-site", "test-Site"),
        ("sample-ho", "sample-Ho"),
        ("g1", "g2"),
        ("op-doc", "OP-doc"),
        (BOOK.id, "document-0051"),
        ("document\"", "photo\""),
        (MANUAL.media_type, "application/vnd.oasis.opendocument.text"),
        ("52428800", "52428799"),
        (MANUAL.sha256, IMAGE.sha256),
    ] {
        let other = DOCUMENT.replace(original, replacement);
        assert_ne!(other, DOCUMENT);
        assert!(
            !MANUAL.matches(201, "?1", BOOK, other.as_bytes()),
            "{original}"
        );
    }
}

#[test]
fn size_checks_never_round_a_fraction_to_the_expected_value() {
    for token in [
        "0",
        "-1",
        "null",
        "\"3145728\"",
        "3145728.0",
        "3145728e0",
        "3145728.00000000001",
        "18446744073709551616",
    ] {
        let body = PHOTO.replace("3145728", token);
        assert_ne!(body, PHOTO);
        assert!(
            !IMAGE.matches(201, "?1", PICTURE, body.as_bytes()),
            "{token}"
        );
    }
}

#[test]
fn the_complete_digest_requires_lower_case_hexadecimal() {
    let uppercase = DOCUMENT.replace(MANUAL.sha256, &MANUAL.sha256.to_ascii_uppercase());
    assert!(!MANUAL.matches(201, "?1", BOOK, uppercase.as_bytes()));
    for hash in [
        IMAGE.sha256.get(1..).unwrap(),
        &IMAGE.sha256.to_ascii_uppercase(),
        &"z".repeat(64),
        &format!("{}\n", IMAGE.sha256),
    ] {
        let transfer = Transfer {
            sha256: hash,
            ..IMAGE
        };
        let body = PHOTO.replace(IMAGE.sha256, &hash.replace('\n', r"\n"));
        assert!(!transfer.matches(201, "?1", PICTURE, body.as_bytes()));
    }
}

#[test]
fn exact_category_limits_apply_to_every_media_type() {
    for (category, media_types, maximum) in [
        (
            "photo",
            &["image/jpeg", "image/png", "image/webp", "image/heic"][..],
            20_971_520,
        ),
        (
            "document",
            &[
                "application/pdf",
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
                "application/vnd.oasis.opendocument.text",
                "application/vnd.oasis.opendocument.spreadsheet",
            ][..],
            52_428_800,
        ),
    ] {
        for &media_type in media_types {
            for bytes in [0, 1, maximum, maximum + 1] {
                let transfer = Transfer {
                    media_type,
                    bytes,
                    ..IMAGE
                };
                for selected in ["photo", "document"] {
                    let location = StoredFile {
                        category: selected,
                        ..PICTURE
                    };
                    let mut body: serde_json::Value = serde_json::from_str(PHOTO).unwrap();
                    body["mediaType"] = media_type.into();
                    body["category"] = selected.into();
                    body["size"] = bytes.into();
                    let actual =
                        transfer.matches(201, "?1", location, &serde_json::to_vec(&body).unwrap());
                    assert_eq!(
                        actual,
                        category == selected && (1..=maximum).contains(&bytes)
                    );
                }
            }
        }
    }
    let unknown = Transfer {
        media_type: "image/gif",
        ..IMAGE
    };
    let body = PHOTO.replace(IMAGE.media_type, unknown.media_type);
    assert!(!unknown.matches(201, "?1", PICTURE, body.as_bytes()));
}

#[test]
fn names_and_message_boundaries_are_checked_before_acceptance() {
    let escaped = PHOTO.replace("size", r"\u0073ize");
    assert!(IMAGE.matches(201, "?1", PICTURE, escaped.as_bytes()));
    for body in [
        escaped.replace("3145728", r#"3145728,"size":3145728"#),
        PHOTO.replace(
            "\"generation\"",
            r#""\u0069nventory":"sample-ho","generation""#,
        ),
        PHOTO.replace("\"size\"", r#""unsupported":null,"size""#),
        PHOTO.replace("\"size\"", r#""extra""#),
        format!("{PHOTO}{{}}"),
    ] {
        assert_ne!(body, PHOTO);
        assert!(!IMAGE.matches(201, "?1", PICTURE, body.as_bytes()));
    }
    let mut body = PHOTO.as_bytes().to_vec();
    body.resize(1 << 20, b' ');
    assert!(IMAGE.matches(201, "?1", PICTURE, &body));
    body.push(b' ');
    assert!(!IMAGE.matches(201, "?1", PICTURE, &body));
}
```

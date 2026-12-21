// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! All schema fixtures must first pass the raw JSON envelope checks.

use crate::wire;

pub(super) const ISSUED: &str = concat!(
    r#"{"access_token":"synthetic","refresh_token":"renewal","#,
    r#""token_type":"Bearer","expires_in":300}"#,
);

#[test]
fn positive_and_negative_records_are_well_formed_messages() {
    let bodies: [&[u8]; 38] = [
        include_bytes!("../../examples/cleared.json"),
        include_bytes!("../../examples/create.json"),
        include_bytes!("../../examples/deny-absolute-stock.json"),
        include_bytes!("../../examples/deny-archive-fields.json"),
        include_bytes!("../../examples/deny-cv.json"),
        include_bytes!("../../examples/deny-definition-edit.json"),
        include_bytes!("../../examples/deny-empty.json"),
        include_bytes!("../../examples/deny-finance.json"),
        include_bytes!("../../examples/deny-guarantee.json"),
        include_bytes!("../../examples/deny-half.json"),
        include_bytes!("../../examples/deny-local-id.json"),
        include_bytes!("../../examples/deny-location-edit.json"),
        include_bytes!("../../examples/deny-lot-equipment.json"),
        include_bytes!("../../examples/deny-missing-receipt-operation.json"),
        include_bytes!("../../examples/deny-missing-revision.json"),
        include_bytes!("../../examples/deny-no-quantity.json"),
        include_bytes!("../../examples/deny-null-movement-operation.json"),
        include_bytes!("../../examples/deny-number.json"),
        include_bytes!("../../examples/deny-problem.json"),
        include_bytes!("../../examples/deny-receipts.json"),
        include_bytes!("../../examples/deny-unknown.json"),
        include_bytes!("../../examples/deny-upload-size.json"),
        include_bytes!("../../examples/deny-upload-type.json"),
        include_bytes!("../../examples/deny-version.json"),
        include_bytes!("../../examples/deny-zero-curve.json"),
        include_bytes!("../../examples/deny-zero-move.json"),
        include_bytes!("../../examples/deny-zero.json"),
        include_bytes!("../../examples/edit.json"),
        include_bytes!("../../examples/mixed-history.json"),
        include_bytes!("../../examples/page.json"),
        include_bytes!("../../examples/placements.json"),
        include_bytes!("../../examples/problem.json"),
        include_bytes!("../../examples/read-private.json"),
        include_bytes!("../../examples/receipt.json"),
        include_bytes!("../../examples/record.json"),
        include_bytes!("../../examples/stock.json"),
        include_bytes!("../../examples/upload.json"),
        include_bytes!("../../examples/wagon.json"),
    ];
    for (index, body) in bodies.into_iter().enumerate() {
        assert!(wire::check(body).is_ok(), "fixture {index}");
    }
}

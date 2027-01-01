# Vehicle measurements on inventory reads

> **Doc type:** Living spec — isolated synthetic checks for draft.3. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Read envelopes](raw-reads.md) · [Run the checks](comparison-setup.md#run)

Use the same [field checks](read-fields.md) on articles and individual
vehicles. Check both coupling ends, length over buffers and couplings,
width, lowered height and every raised configuration. Preserve unknown
and inapplicable values. Check the complete opening profile, including
curve allowances and orientation, before comparing the section widths
and heights in the [exact arithmetic trial](../0.1.0-draft.2/wire-check/tests/record_values/measurements.rs).
No test derives a clearance from layout data.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check complete vehicle dimensions and opening profiles before the section arithmetic.

use serde_json::Value;

use super::scalar;

fn source(value: &Value) -> bool {
    matches!(
        value.as_str(),
        Some("measured" | "manufacturer" | "estimate")
    )
}

fn provenance(value: &Value) -> bool {
    scalar::name(&value["configuration"])
        && source(&value["source"])
        && matches!(value["origin"].as_str(), Some("article" | "individual"))
}

fn status(value: &Value) -> bool {
    matches!(value.as_str(), Some("unknown" | "inapplicable"))
}

fn measurement(value: &Value) -> bool {
    status(value)
        || (super::closed(value, ["mm", "source", "configuration", "origin"])
            && provenance(value)
            && scalar::positive(&value["mm"]))
}

fn end(value: &Value) -> bool {
    super::closed(value, ["coupling", "point"])
        && scalar::name(&value["coupling"])
        && scalar::name(&value["point"])
}

fn raised(value: &Value) -> bool {
    super::closed(value, ["wire", "working", "extended", "configuration"])
        && scalar::name(&value["configuration"])
        && ["wire", "working", "extended"]
            .iter()
            .all(|key| measurement(&value[key]))
}

fn track(value: &Value) -> bool {
    value == "straight"
        || (super::closed(
            value,
            ["direction", "radiusMm", "inwardMm", "outwardMm", "included"],
        ) && matches!(value["direction"].as_str(), Some("left" | "right"))
            && scalar::positive(&value["radiusMm"])
            && scalar::decimal(&value["inwardMm"])
            && scalar::decimal(&value["outwardMm"])
            && value["included"].is_boolean())
}

fn section(value: &Value) -> bool {
    const KEYS: [&str; 4] = ["aboveRailMm", "leftMm", "rightMm", "widthMm"];
    super::closed(value, KEYS) && KEYS.iter().all(|key| scalar::decimal(&value[key]))
}

fn opening(value: &Value) -> bool {
    super::closed(
        value,
        [
            "configuration",
            "position",
            "source",
            "direction",
            "track",
            "heightMm",
            "marginAboveMm",
            "marginLeftMm",
            "marginRightMm",
            "sections",
            "origin",
        ],
    ) && provenance(value)
        && matches!(
            value["position"].as_str(),
            Some("lowered" | "working" | "extended" | "none")
        )
        && matches!(value["direction"].as_str(), Some("A-B" | "B-A"))
        && track(&value["track"])
        && (status(&value["heightMm"]) || scalar::positive(&value["heightMm"]))
        && ["marginAboveMm", "marginLeftMm", "marginRightMm"]
            .iter()
            .all(|key| scalar::decimal(&value[key]))
        && scalar::list(&value["sections"], 1, 64, section)
}

pub(super) fn dimensions(value: &Value) -> bool {
    super::closed(
        value,
        [
            "endA",
            "endB",
            "overBuffers",
            "overCouplings",
            "maximumWidth",
            "lowered",
            "raised",
            "openings",
        ],
    ) && end(&value["endA"])
        && end(&value["endB"])
        && ["overBuffers", "overCouplings", "maximumWidth", "lowered"]
            .iter()
            .all(|key| measurement(&value[key]))
        && scalar::list(&value["raised"], 0, 16, raised)
        && scalar::list(&value["openings"], 0, 64, opening)
}
```

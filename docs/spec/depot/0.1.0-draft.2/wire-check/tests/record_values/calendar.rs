// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Calendar semantics of synthetic draft.2 messages after shape validation.

use std::io;

use serde_json::{Value, json};

const MAX_LIST: usize = 32;
const MAX_PAGE: usize = 100;
const FIRST: &str = "0001-01-01";
const LEAP: &str = "2000-02-29";
const LAST: &str = "9999-12-31";

pub(super) fn civil_day(value: &str) -> bool {
    let mut parts = value.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let digits =
        |part: &str, width| part.len() == width && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits(year, 4) || !digits(month, 2) || !digits(day, 2) {
        return false;
    }
    let (Ok(year), Ok(month), Ok(day)) =
        (year.parse::<u16>(), month.parse::<u8>(), day.parse::<u8>())
    else {
        return false;
    };
    let leap = year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400));
    let last = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    year != 0 && (1..=last).contains(&day)
}

fn optional_day(group: &Value, key: &str) -> bool {
    group
        .get(key)
        .is_none_or(|value| value.as_str().is_some_and(civil_day))
}

pub(super) fn dates_in_fields(fields: &Value) -> bool {
    let warranty = &fields["warranty"];
    if !optional_day(&fields["purchase"], "purchased")
        || !optional_day(warranty, "start")
        || !optional_day(warranty, "end")
    {
        return false;
    }
    // The full, fixed-width dates sort in calendar order.
    if let (Some(start), Some(end)) = (warranty["start"].as_str(), warranty["end"].as_str())
        && start > end
    {
        return false;
    }
    if let Some(extensions) = warranty["extensions"].as_array()
        && !extensions
            .iter()
            .all(|entry| entry["until"].as_str().is_some_and(civil_day))
    {
        return false;
    }
    fields["maintenance"].as_array().is_none_or(|entries| {
        entries
            .iter()
            .all(|entry| entry["day"].as_str().is_some_and(civil_day) && optional_day(entry, "due"))
    })
}

fn accepts(body: &Value) -> bool {
    super::review::accepts(body, &[])
}

#[test]
fn one_bad_field_refuses_the_whole_page() {
    let mut page = full_page();
    let mut lot: Value =
        serde_json::from_str(include_str!("../../../examples/placements.json")).expect("lot");
    let mut vehicle: Value =
        serde_json::from_str(include_str!("../../../examples/record.json")).expect("vehicle");
    vehicle["item"]["record"] = json!("vehicle-29");
    page["items"][0] = vehicle["item"].take();
    page["items"][MAX_PAGE / 2] = lot["item"].take();
    assert!(accepts(&page));
    for (path, replacement) in [
        ("/items/99/fields/purchase/price/amount", "0.001"),
        (
            "/items/0/fields/dimensions/openings/0/sections/0/widthMm",
            "1.001",
        ),
        ("/items/50/fields/placements/1/quantity/amount", "9"),
    ] {
        let field = page.pointer_mut(path).expect("fixture path");
        let saved = field.take();
        *field = json!(replacement);
        assert!(!accepts(&page), "{path}");
        *page.pointer_mut(path).expect("fixture path") = saved;
    }
    assert!(accepts(&page));
}

fn private_record() -> Value {
    serde_json::from_str(include_str!("../../../examples/read-private.json")).expect("private read")
}

fn populated_record() -> Value {
    let mut record = private_record();
    let fields = &mut record["item"]["fields"];
    fields["purchase"]["purchased"] = json!(LEAP);
    fields["warranty"]["extensions"] = Value::Array(
        (1..=MAX_LIST)
            .map(|number| json!({"until": LAST, "terms": format!("Extension {number}")}))
            .collect(),
    );
    fields["maintenance"] = Value::Array((1..=MAX_LIST)
        .map(|number| json!({"entryId": format!("m{number}"), "work": "Service", "day": LEAP, "due": LAST}))
        .collect());
    record
}

fn full_page() -> Value {
    super::review::full_page(populated_record()["item"].take())
}

#[test]
fn rejects_a_bad_date_anywhere_in_a_single_read_or_the_last_record() {
    for mut body in [populated_record(), full_page()] {
        let path = if body.get("items").is_some() {
            "/items/99/fields"
        } else {
            "/item/fields"
        };
        assert!(accepts(&body));
        let mut days = vec![
            "/purchase/purchased".to_owned(),
            "/warranty/start".to_owned(),
            "/warranty/end".to_owned(),
        ];
        for index in 0..MAX_LIST {
            days.push(format!("/warranty/extensions/{index}/until"));
            days.push(format!("/maintenance/{index}/day"));
            days.push(format!("/maintenance/{index}/due"));
        }
        for field in days {
            let pointer = format!("{path}{field}");
            let day = body.pointer_mut(&pointer).expect("date fixture");
            let saved = day.take();
            *day = json!("2100-02-29");
            assert!(!accepts(&body), "{pointer}");
            *body.pointer_mut(&pointer).expect("same field") = saved;
        }
        assert!(accepts(&body));
    }
}

#[test]
fn supplied_dates_must_be_exact_civil_days() {
    for valid in [FIRST, LEAP, "2024-02-29", "2026-04-30", LAST] {
        assert!(civil_day(valid), "{valid}");
    }
    for invalid in [
        "",
        "0000-01-01",
        "10000-01-01",
        "2026-03",
        "2026-1-01",
        "2026-01-1",
        "2026-01-00",
        "2026-00-01",
        "2026-13-01",
        "2026-04-31",
        "2026-01-32",
        "1900-02-29",
        "2000-02-30",
        "2026-02-29",
        "2026-01-01Z",
        "+026-01-01",
        "2026-01-01\n",
        "2026/01/01",
    ] {
        assert!(!civil_day(invalid), "{invalid:?}");
    }
}

#[test]
fn missing_groups_and_authorised_clears_supply_no_dates() {
    let mut record = private_record();
    record["item"]["fields"] = json!({"name":"Unit 17"});
    assert!(accepts(&record));
    record["item"]["fields"] = json!({"purchase":null,"warranty":null,"maintenance":null});
    assert!(accepts(&record));
    let mut page = full_page();
    page["items"] = json!([]);
    assert!(accepts(&page));
}

#[test]
fn maintenance_days_are_checked_on_both_write_paths() {
    let mut reading = populated_record();
    let mut service = reading["item"]["fields"]["maintenance"].take();
    service[0]
        .as_object_mut()
        .expect("first entry")
        .remove("due");
    let mut create = json!({"context":reading["context"], "operation":"new", "kind":"object",
        "fields":{"name":"Unit 17","maintenance":service}});
    let mut edit = json!({"context":reading["context"], "operation":"change", "kind":"object",
        "record":"vehicle-17","revision":"r3","patch":{"maintenance":service}});
    for (message, key) in [(&mut create, "fields"), (&mut edit, "patch")] {
        assert!(accepts(message));
        for part in ["day", "due"] {
            message[key]["maintenance"][MAX_LIST - 1][part] = json!("2026-04-31");
            assert!(!accepts(message), "{key} {part}");
            message[key]["maintenance"][MAX_LIST - 1][part] = json!(LEAP);
        }
    }
    edit["patch"]["maintenance"] = Value::Null;
    assert!(accepts(&edit));
}

#[test]
fn a_single_supplied_warranty_bound_still_needs_a_calendar_day() {
    for key in ["start", "end"] {
        let mut record = private_record();
        record["item"]["fields"]["warranty"] = json!({"provider":"Sample", (key):"1900-02-29"});
        assert!(!accepts(&record), "{key}");
    }
}

#[test]
fn a_bad_day_stops_a_page_even_when_followed_by_archived_items() {
    let mut page = full_page();
    let last = MAX_PAGE - 1;
    page["items"][last]["fields"]["purchase"]["purchased"] = json!("2026-02-29");
    for index in [0, MAX_PAGE / 2] {
        page["items"]
            .as_array_mut()
            .expect("page")
            .swap(index, last);
        assert!(!accepts(&page), "{index}");
        page["items"]
            .as_array_mut()
            .expect("page")
            .swap(index, last);
    }
}

#[test]
fn warranty_order_includes_month_and_day_on_both_read_paths() {
    for mut body in [private_record(), full_page()] {
        let path = if body.get("items").is_some() {
            "/items/99/fields/warranty"
        } else {
            "/item/fields/warranty"
        };
        for (start, end) in [
            ("2028-02-28", "2028-02-29"),
            ("2028-02-29", "2028-03-01"),
            ("2028-09-30", "2028-10-01"),
        ] {
            for (first, last, expected) in [(start, end, true), (end, start, false)] {
                let offer = body.pointer_mut(path).expect("warranty");
                offer["start"] = json!(first);
                offer["end"] = json!(last);
                assert_eq!(accepts(&body), expected, "{path} {first} to {last}");
            }
        }
    }
}

#[test]
fn private_record_dates() -> io::Result<()> {
    use std::io::Write as _;

    let mut trace = String::new();
    for day in [None, None, None, Some(FIRST), Some(LEAP), Some(LAST)] {
        let mut record = private_record();
        if let Some(value) = day {
            record["item"]["fields"]["purchase"]["purchased"] = json!(value);
        }
        assert!(accepts(&record));
        let purchase = &record["item"]["fields"]["purchase"];
        trace.push_str(
            purchase
                .get("purchased")
                .map_or("-", |value| value.as_str().expect("purchase day")),
        );
        trace.push('|');
    }
    let bounds = [None, Some(FIRST), Some(LEAP), Some(LAST)];
    for start in bounds {
        for end in bounds {
            let mut record = private_record();
            let offer = &mut record["item"]["fields"]["warranty"];
            *offer = json!({"provider":"Sample"});
            for (field, day) in [("start", start), ("end", end)] {
                if let Some(value) = day {
                    offer[field] = json!(value);
                }
            }
            trace.push(if accepts(&record) { 'A' } else { 'R' });
        }
    }
    assert_eq!(
        trace,
        "-|-|-|0001-01-01|2000-02-29|9999-12-31|AAAAAAAAARAAARRA"
    );
    writeln!(io::stdout().lock(), "calendar-v1 {trace}")
}

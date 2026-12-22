// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check the minor units of already validated synthetic purchase fields.

use core::fmt::Write as _;
use std::io::{self, Write as _};

use serde_json::{Value, json};

#[derive(Debug, Eq, PartialEq)]
enum Refusal {
    UnknownPrecision,
    FractionalUnit,
}

fn units(money: &Value) -> Result<u64, Refusal> {
    let places = match money["currency"].as_str() {
        Some("JPY") => 0,
        Some("EUR" | "CHF") => 2,
        Some("KWD") => 3,
        _ => return Err(Refusal::UnknownPrecision),
    };
    let amount = money["amount"].as_str().expect("validated decimal");
    let (whole, fraction) = amount.split_once('.').unwrap_or((amount, ""));
    let mut digits = fraction.bytes();
    let mut count = whole.parse::<u64>().expect("at most nine integral digits");
    for _ in 0..places {
        let digit = digits.next().unwrap_or(b'0');
        count = count * 10 + u64::from(digit - b'0');
    }
    if digits.any(|digit| digit != b'0') {
        return Err(Refusal::FractionalUnit);
    }
    Ok(count)
}

fn check_purchase(purchase: &Value) -> Result<(), Refusal> {
    for name in ["price", "shipping", "discount"] {
        if let Some(money) = purchase.get(name) {
            units(money)?;
        }
    }
    if let Some(costs) = purchase.get("serviceCosts") {
        for entry in costs.as_array().expect("validated costs") {
            units(&entry["cost"])?;
        }
    }
    Ok(())
}

#[test]
fn price_precision() -> io::Result<()> {
    let mut trace = String::new();
    for code in ["EUR", "CHF", "JPY", "KWD", "XXX"] {
        for amount in [
            "0",
            "1",
            "1.0",
            "1.20",
            "1.200",
            "1.201",
            "125.50",
            "999999999.999",
            "999999999.990",
            "999999999.000",
        ] {
            let money = json!({"amount": amount, "currency": code});
            match units(&money) {
                Ok(value) => write!(trace, "{value},").unwrap(),
                Err(Refusal::FractionalUnit) => trace.push_str("X,"),
                Err(Refusal::UnknownPrecision) => trace.push_str("U,"),
            }
        }
    }
    let cents = "0,100,100,120,120,X,12550,X,99999999999,99999999900,";
    let yen = "0,1,1,X,X,X,X,X,X,999999999,";
    let fils = "0,1000,1000,1200,1200,1201,125500,999999999999,999999999990,999999999000,";
    assert_eq!(
        trace,
        format!("{cents}{cents}{yen}{fils}{}", "U,".repeat(10))
    );
    writeln!(io::stdout().lock(), "price-precision-v1 {trace}")
}

#[test]
fn one_unrepresentable_amount_stops_review_even_at_the_last_service_entry() {
    let fixture: Value =
        serde_json::from_str(include_str!("../../examples/read-private.json")).unwrap();
    let mut purchase = fixture["item"]["fields"]["purchase"].clone();
    assert_eq!(units(&purchase["price"]), Ok(12_550));
    assert_eq!(check_purchase(&purchase), Ok(()));
    purchase["discount"] = json!({"amount":"0.00", "currency":"EUR"});
    purchase["shipping"] = json!({"amount":"3", "currency":"EUR"});
    let costs: Vec<_> = (1..=32)
        .map(|id| {
            json!({
                "entryId":format!("entry{id}"), "cost":{"amount":"0.125", "currency":"KWD"}
            })
        })
        .collect();
    purchase["serviceCosts"] = Value::Array(costs);
    assert_eq!(check_purchase(&purchase), Ok(()));
    for path in [
        "/price",
        "/shipping",
        "/discount",
        "/serviceCosts/0/cost",
        "/serviceCosts/31/cost",
    ] {
        let mut changed = purchase.clone();
        let money = changed.pointer_mut(path).expect("fixture amount");
        *money = json!({"amount":"0.001", "currency":"EUR"});
        assert_eq!(
            check_purchase(&changed),
            Err(Refusal::FractionalUnit),
            "{path}"
        );
        changed.pointer_mut(path).unwrap()["currency"] = Value::from("XXX");
        assert_eq!(
            check_purchase(&changed),
            Err(Refusal::UnknownPrecision),
            "{path}"
        );
    }
}

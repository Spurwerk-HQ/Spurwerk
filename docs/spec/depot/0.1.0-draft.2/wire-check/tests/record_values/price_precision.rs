// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check the minor units of already validated synthetic purchase fields.

use core::fmt::Write as _;
use std::io::{self, Write as _};

use serde_json::{Value, json};

#[derive(Debug, Eq, PartialEq)]
pub(super) enum Refusal {
    UnknownPrecision,
    FractionalUnit,
}

fn units(money: &Value) -> Result<u64, Refusal> {
    let thousandths_per_unit = match money["currency"].as_str() {
        Some("JPY") => 1_000,
        Some("EUR" | "CHF") => 10,
        Some("KWD") => 1,
        _ => return Err(Refusal::UnknownPrecision),
    };
    let amount = money["amount"].as_str().expect("validated decimal");
    let scaled = super::exact::thousandths(amount).expect("validated decimal");
    if !scaled.is_multiple_of(thousandths_per_unit) {
        return Err(Refusal::FractionalUnit);
    }
    Ok(scaled / thousandths_per_unit)
}

pub(super) fn check_purchase(purchase: &Value) -> Result<(), Refusal> {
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
    let mut fixture: Value =
        serde_json::from_str(include_str!("../../../examples/read-private.json"))
            .expect("purchase");
    let purchase = &mut fixture["item"]["fields"]["purchase"];
    assert_eq!(units(&purchase["price"]), Ok(12_550));
    assert_eq!(check_purchase(purchase), Ok(()));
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
    assert_eq!(check_purchase(purchase), Ok(()));
    let mut paths = vec![
        "/price".to_owned(),
        "/shipping".to_owned(),
        "/discount".to_owned(),
    ];
    paths.extend((0..32).map(|id| format!("/serviceCosts/{id}/cost")));
    for mut body in [super::review::full_page(fixture["item"].clone()), fixture] {
        let prefix = if body.get("items").is_some() {
            "/items/99/fields/purchase"
        } else {
            "/item/fields/purchase"
        };
        assert!(super::review::accepts(&body, &[]));
        for path in &paths {
            let target = format!("{prefix}{path}");
            let saved = body.pointer_mut(&target).expect("fixture amount").take();
            for (currency, reason) in [
                ("EUR", Refusal::FractionalUnit),
                ("XXX", Refusal::UnknownPrecision),
            ] {
                *body.pointer_mut(&target).expect("fixture amount") =
                    json!({"amount":"0.001","currency":currency});
                assert_eq!(
                    check_purchase(body.pointer(prefix).expect("purchase")),
                    Err(reason),
                    "{target}"
                );
                assert!(!super::review::accepts(&body, &[]), "{target}");
            }
            *body.pointer_mut(&target).expect("fixture amount") = saved;
        }
        assert!(super::review::accepts(&body, &[]));
    }
}

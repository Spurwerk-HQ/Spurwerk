# Decoded proof structure for draft.3

> **Doc type:** Living spec — isolated comparison for #124. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Request binding](request-checks.md#independent-request-comparison) · [Decoded view](proof.json) ·
[Reproduction](comparison-setup.md)

## Scope

The [request comparison](request-checks.md) takes claims from a known
fixture. Check the surrounding view too. In both comparison modes the
[assembler](state-checks.md#inventory-comparisons) places the Rust block
in `src/proof.rs` under the binding module. It runs only for tests.

For each of the fifteen known requests, require exactly the expected
members at every level. Count members together with checking each
required name and value. The protected header admits only the specified
type, algorithm and public coordinates. Reject private parameters and
key references. The selected request supplies the exact method,
normalised target, current nonce and optional access hash. Require a
non-empty identifier and an issue time represented by a decoded signed
64-bit integer in this trial. Keep the [expiry checks](device-states.md)
separate.

The coordinates are inert length markers. The trial checks spelling,
including unused bits, without constructing keys. It accepts only the
fixed decoded examples here. The [separate input tests](proof-input.md)
check duplicate names before conversion to this view. Neither trial
decides numeric spellings on the wire, validates a point, verifies
signatures or establishes freshness.
A positive result never grants access.

Checked [RFC 9449 §§4.2–4.3](https://www.rfc-editor.org/rfc/rfc9449.html#section-4.2),
[RFC 7518 §6.2.1](https://www.rfc-editor.org/rfc/rfc7518.html#section-6.2.1)
and [RFC 4648 §§3.5 and 5](https://www.rfc-editor.org/rfc/rfc4648.html#section-3.5)
on 24 December 2026. The closed field sets and ES256 restriction belong
to [this profile](README.md#signing-and-verification).

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Check the decoded proof view against a known synthetic request.

#[path = "proof_input.rs"]
mod input;

use std::{io, str};

use serde_json::{Value, json};

use super::Request;

const ENCODED_LENGTH: usize = 43;
const UNUSED_BITS: u32 = 2;
const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

#[must_use]
fn coordinate(value: &Value) -> bool {
    let Some(text) = value.as_str() else {
        return false;
    };
    let Some((last, prefix)) = text.as_bytes().split_last() else {
        return false;
    };
    // A 32-byte coordinate leaves two unused bits in the last base64url symbol.
    text.len() == ENCODED_LENGTH
        && prefix.iter().all(|symbol| ALPHABET.contains(symbol))
        && ALPHABET
            .iter()
            .step_by(1 << UNUSED_BITS)
            .any(|symbol| symbol == last)
}

#[must_use]
fn has_field_count(value: &Value, count: usize) -> bool {
    value
        .as_object()
        .is_some_and(|object| object.len() == count)
}

#[must_use]
fn public_header(header: &Value) -> bool {
    let key = &header["jwk"];
    has_field_count(header, 3)
        && header["typ"] == "dpop+jwt"
        && header["alg"] == "ES256"
        && has_field_count(key, 4)
        && key["kty"] == "EC"
        && key["crv"] == "P-256"
        && coordinate(&key["x"])
        && coordinate(&key["y"])
}

#[must_use]
fn conforms(request: &Request, view: &Value) -> bool {
    has_field_count(view, 2) && matches_fields(request, &view["header"], &view["claims"])
}

#[must_use]
fn matches_fields(request: &Request, header: &Value, claims: &Value) -> bool {
    public_header(header)
        && has_field_count(claims, 5 + usize::from(request.access_hash.is_some()))
        && claims["jti"].as_str().is_some_and(|id| !id.is_empty())
        && claims["iat"].as_i64().is_some()
        && request.matches(claims)
}

#[must_use]
fn sample(request: &Request) -> Value {
    let coordinate = "A".repeat(ENCODED_LENGTH);
    json!({
        "header":{"typ":"dpop+jwt", "alg":"ES256",
            "jwk":{"kty":"EC", "crv":"P-256", "x":coordinate, "y":coordinate}},
        "claims":request.claims()
    })
}

#[test]
fn each_request_requires_the_complete_view() {
    for request in super::requests().values() {
        let view = sample(request);
        assert!(conforms(request, &view));
        for path in ["", "/header", "/header/jwk", "/claims"] {
            let mut changed = sample(request);
            let object = changed.pointer_mut(path).expect("fixture object");
            object["extra"] = Value::Null;
            assert!(!conforms(request, &changed), "unknown field at {path}");
            for name in view
                .pointer(path)
                .and_then(Value::as_object)
                .expect("fixture object")
                .keys()
            {
                let mut missing = sample(request);
                let object = missing
                    .pointer_mut(path)
                    .and_then(Value::as_object_mut)
                    .expect("fixture object");
                object.remove(name).expect("required fixture member");
                assert!(!conforms(request, &missing), "missing {path}/{name}");
                missing.pointer_mut(path).expect("fixture object")["extra"] = Value::Null;
                assert!(!conforms(request, &missing), "renamed {path}/{name}");
            }
        }
        for (name, value) in [("htm", "invalid"), ("htu", "invalid"), ("nonce", "stale")] {
            let mut wrong = sample(request);
            wrong["claims"][name] = json!(value);
            assert!(!conforms(request, &wrong), "ignored {name}");
        }
        if request.access_hash.is_some() {
            let mut wrong = sample(request);
            wrong["claims"]["ath"] = json!(super::ROTATED);
            assert!(!conforms(request, &wrong), "stale access credential");
        }
    }
}

#[test]
fn only_the_public_key_profile_is_accepted() {
    let request = &super::requests()["edit"];
    for (path, name, wrong) in [
        ("/header", "alg", "none"),
        ("/header", "typ", "JWT"),
        ("/header", "jku", "sample"),
        ("/header", "x5u", "sample"),
        ("/header/jwk", "d", "sample"),
        ("/header/jwk", "crv", "P-384"),
        ("/header/jwk", "kty", "RSA"),
    ] {
        let mut view = sample(request);
        view.pointer_mut(path).expect("fixture object")[name] = json!(wrong);
        assert!(!conforms(request, &view), "unexpected {path}/{name}");
    }
}

#[test]
fn no_coercion_or_encoded_length_changes() {
    let request = &super::requests()["edit"];
    for issued in [i64::MIN, -1, 0, i64::MAX] {
        let mut view = sample(request);
        view["claims"]["iat"] = json!(issued);
        assert!(conforms(request, &view), "valid issue time {issued}");
    }
    for (field, wrong) in [
        ("jti", json!("")),
        ("jti", json!(1)),
        ("iat", json!(false)),
        ("iat", json!("1")),
        ("iat", json!(1.0)),
        ("iat", json!(1.25)),
        ("iat", json!(u64::MAX)),
    ] {
        let mut view = sample(request);
        view["claims"][field] = wrong;
        assert!(!conforms(request, &view), "invalid {field}");
    }
    for field in ["x", "y"] {
        for position in 1..ENCODED_LENGTH - 1 {
            let mut view = sample(request);
            let mut input = "A".repeat(ENCODED_LENGTH);
            input.replace_range(position..=position, "+");
            view["header"]["jwk"][field] = Value::String(input);
            assert!(!conforms(request, &view), "invalid {field} at {position}");
        }
        for wrong in [
            Value::Null,
            json!("A".repeat(ENCODED_LENGTH - 1)),
            json!("A".repeat(ENCODED_LENGTH + 1)),
            json!(format!("{}=", "A".repeat(ENCODED_LENGTH))),
            json!(format!("é{}", "A".repeat(ENCODED_LENGTH - 2))),
        ] {
            let mut view = sample(request);
            view["header"]["jwk"][field] = wrong;
            assert!(!conforms(request, &view), "invalid {field}");
        }
    }
}

#[test]
fn coordinate_decisions() -> io::Result<()> {
    use std::io::Write as _;

    let request = &super::requests()["edit"];
    let mut trace = String::new();
    for field in ["x", "y"] {
        for position in [0, ENCODED_LENGTH - 1] {
            for byte in 0..=127 {
                let mut input = [b'A'; ENCODED_LENGTH];
                input[position] = byte;
                let mut view = sample(request);
                view["header"]["jwk"][field] = json!(str::from_utf8(&input).expect("ASCII"));
                let symbol = char::from(byte);
                let expected = if position == 0 {
                    symbol.is_ascii_alphanumeric() || matches!(symbol, '-' | '_')
                } else {
                    "AEIMQUYcgkosw048".contains(symbol)
                };
                super::record(&mut trace, conforms(request, &view), expected);
            }
        }
    }
    assert_eq!(trace.len(), 512);
    assert_eq!(trace.matches('1').count(), 160);
    writeln!(io::stdout().lock(), "coordinates-v3 {trace}")
}
```

## Coordinate comparison

Run the following block after both [request blocks](request-checks.md)
in the [joint comparison](comparison-suite.md#require-all-cases). Use
the edit request with its valid synthetic claims and change one symbol
at a time. Compare all ASCII values in order at the first and last
positions of `x` and then `y`. Rust checks the alphabet by position.
PowerShell evaluates the JSON Schema against each whole view.
Each coordinate admits 64 first symbols and 16 last symbols. Compare
all 512 outcomes in order, including the 352 refusals. The report
contains decisions only.

```powershell
$coordinateTrace = [Text.StringBuilder]::new()
$probeHeader = $header.Clone()
$probeHeader.jwk = $header.jwk.Clone()
$view = @{header=$probeHeader; claims=$byId['edit'].claims}
Assert-DepotShape $view $proofShape $true
foreach ($field in 'x','y') {
    foreach ($index in 0,42) {
        $symbols = ('A' * 43).ToCharArray()
        foreach ($code in 0..127) {
            $symbols[$index] = [char]$code
            $probeHeader.jwk[$field] = [string]::new($symbols)
            $payload = ConvertTo-Json -InputObject $view -Depth 8 -Compress
            $valid = Test-Json -Json $payload -Schema $proofShape -ErrorAction SilentlyContinue
            if ($valid -isnot [bool]) { throw 'Missing coordinate result' }
            $null = $coordinateTrace.Append([int]$valid)
        }
    }
    $probeHeader.jwk[$field] = $header.jwk[$field]
}
Assert-DepotShape $view $proofShape $true
$pattern = $coordinateTrace.ToString()
if ($pattern.Length -ne 512 -or ($pattern -replace '0','').Length -ne 160) {
    throw 'Unexpected coordinate coverage'
}
Assert-WireReport 'binding::proof::coordinate_decisions' 'coordinates-v3 ' $pattern
'Matched 512 coordinate decisions with 160 valid encodings.'
```

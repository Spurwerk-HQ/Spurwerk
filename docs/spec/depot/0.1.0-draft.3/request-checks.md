# Decoded proof and request binding for draft.3

> **Doc type:** Living spec — isolated comparison for #124. Last reviewed: 2026-12-24.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md#signing-and-verification) · [Shape checks](checks.md#bodies-and-migration)

A proof for reading an individual record can have the same target, nonce
and access hash as an edit. Both shapes pass [the schema](proof.json).
Check the HTTP method as well as the target against the actual request.
The request supplies the expected nonce and the access marker independently
of the claims. Compare the access hash only on inventory requests.

Use the [RFC 9449 §4.3 checks](https://www.rfc-editor.org/rfc/rfc9449.html#section-4.3)
for method, target, nonce and access hash. The fixed ASCII marker `abc`
exercises both URL alphabet substitutions and removal of padding.
All targets in this example are already normalised, without a query
or fragment. Vary path case on an identifier, preserving host case.
The extra host is a string in a negative test only.

Run both blocks of the [offline checks](checks.md) first, then this block
in the same session. Use only these fixed inputs. Each operation supplies
one request and one structurally valid proof example. Compare every pair
before altering individual fields. These independent cases reuse inert
identifiers. The checks do not read HTTP input, parse a URI, verify a
signature, attest a key or reserve an identifier. Time and replay checks
remain separate. No decision here grants access.

```powershell
function Test-DepotRequestBinding($Request, $Claims) {
    $exact = [StringComparison]::Ordinal
    if (![string]::Equals($Claims.htm, $Request.method, $exact) -or
        ![string]::Equals($Claims.htu, $Request.target, $exact) -or
        ![string]::Equals($Claims.nonce, $Request.nonce, $exact)) {
        return $false
    }
    if (!$Request.resource) { return !$Claims.Contains('ath') }
    $bytes = [Text.Encoding]::ASCII.GetBytes($Request.marker)
    $hash = [Security.Cryptography.SHA256]::HashData($bytes)
    $expectedHash = [Convert]::ToBase64String($hash).TrimEnd('=').Replace('+','-').Replace('/','_')
    return [string]::Equals($Claims.ath, $expectedHash, $exact)
}
$sampleHash = 'ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0'
$observations = @(
    foreach ($route in $api.paths.GetEnumerator()) {
        $resource = $route.Key.StartsWith('/v0/inventories/', [StringComparison]::Ordinal)
        $target = $origin + ($route.Key -replace '\{[a-z]+\}', 'sample')
        foreach ($method in $route.Value.GetEnumerator()) {
            $nonce = if ($resource) { 'sample-inventory' } else { 'sample-authorisation' }
            $request = @{
                method = $method.Key.ToUpperInvariant()
                target = $target
                nonce = $nonce
                resource = $resource
            }
            $fields = @{
                jti = 'sample'
                iat = 1
                htm = $request.method
                htu = $target
                nonce = $nonce
            }
            if ($resource) {
                $request.marker = 'abc'
                $fields.ath = $sampleHash
            }
            Assert-DepotShape @{header=$header; claims=$fields} $proofShape $true
            @{id=$method.Value.operationId; request=$request; claims=$fields}
        }
    }
)
if ($observations.Count -ne 15 -or @($observations.id | Sort-Object -Unique).Count -ne 15) {
    throw 'Missing request fixtures'
}
$byId = [Collections.Generic.SortedDictionary[string,object]]::new([StringComparer]::Ordinal)
foreach ($entry in $observations) { $byId.Add($entry.id, $entry) }
$decisions = [Text.StringBuilder]::new()
function Add-BindingDecision($Request, $Claims, [bool]$Expected) {
    $result = Test-DepotRequestBinding $Request $Claims
    if ($result -isnot [bool] -or $result -ne $Expected) { throw 'Unexpected request binding' }
    $null = $decisions.Append([int]$result)
}
$matched = 0
$altered = 0
$renewed = 0
foreach ($current in $byId.Values) {
    $null = $decisions.Append($current.id).Append('=')
    $request = $current.request
    foreach ($candidate in $byId.Values) {
        $expected = $candidate.id -ceq $current.id
        Add-BindingDecision $request $candidate.claims $expected
        if ($expected) { $matched++ }
    }
    $fields = $current.claims
    $changes = @(
        @{name='nonce'; value=$fields.nonce.ToUpperInvariant()}
        @{name='htu'; value=$fields.htu.Replace('depot.invalid','other.invalid')}
        @{name='htu'; value=$fields.htu.Replace('/v0/','/v0/extra/')}
        @{name='htm'; value=$fields.htm.ToLowerInvariant()}
        @{name='ath'; value=$sampleHash.ToUpperInvariant()}
    )
    if ($request.resource) {
        $changes += @{name='htu'; value=$fields.htu.Replace('sample','Sample')}
        $changes += @{name='ath'; value=$null}
    }
    foreach ($change in $changes) {
        $copy = $fields.Clone()
        if ($null -eq $change.value) { $copy.Remove($change.name) }
        else { $copy[$change.name] = $change.value }
        Add-BindingDecision $request $copy $false
        $altered++
    }
    $next = $request.Clone()
    $updated = $fields.Clone()
    if ($request.resource) {
        $next.marker = 'abcd'
        Add-BindingDecision $next $updated $false
        $altered++
        $updated.ath = 'iNQmb9TmM40TuEX88olXnSCciXgjuSF9o-Fhk28DFYk'
        Add-BindingDecision $next $updated $true
        $renewed++
    }
    $next.nonce = 'next-nonce'
    Add-BindingDecision $next $updated $false
    $updated.nonce = $next.nonce
    Add-BindingDecision $next $updated $true
}
if ($matched -ne 15 -or $altered -ne 111 -or $renewed -ne 12) { throw 'Incomplete binding checks' }
'Checked 225 request pairs, 111 changes, 12 rotated hashes and 30 nonce decisions.'
```

On 23 December 2026 the Windows x86-64 run matched only the 15 intended
pairs out of 225. Five changes per operation and three further changes
per inventory operation failed, including all twelve changed access
markers. The method check distinguished a read from an edit on the
same record. Repeat with each comparison omitted separately and require
a failure. Check both products and real credential rotation independently.

## Independent request comparison

Use the [isolated project](state-checks.md#inventory-comparisons) in both
modes. The four tests below compare decoded fields in the fixed examples.
They take the endpoint family from the embedded operation's security
override. PowerShell takes it from the path. The [operation checks](surface.md)
verify the overrides separately. Rust uses the precomputed marker digests
for `abc` and `abcd`. PowerShell calculates both. Only inventory requests
carry an access hash. A null value is distinct from an absent field.
The method, target and nonce must match exactly.

Order the operations by ordinal ID. Within each row compare all fifteen
candidates, then change nonce, host, path, method and access hash. For
inventory change only letter case in the hash. Also change identifier
case, omit the hash and try the old
and new hashes after rotation. Finally present the old and new nonce
against a fresh challenge. The expected 378 decisions contain 42 matches.
The comparison emits only operation names and decisions. It does not
test the quality of randomness, actual key binding or URI normalisation.
The [proof structure tests](proof-shape.md) check the wrapper, header
and remaining fields against these synthetic requests. Verify signatures
and the full schema separately before using any decoded fields.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Compare decoded proof fields with a separately selected request.

#[path = "proof.rs"]
mod proof;

use std::collections::BTreeMap;
use std::io;

use serde_json::{Value, json};

use crate::surface;

const ORIGINAL: &str = "ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0";

const ROTATED: &str = "iNQmb9TmM40TuEX88olXnSCciXgjuSF9o-Fhk28DFYk";
const OPERATION_COUNT: usize = 15;

struct Request {
    method: String,
    target: String,
    nonce: &'static str,
    access_hash: Option<&'static str>,
}

impl Request {
    fn matches(&self, claims: &Value) -> bool {
        claims.get("htm").and_then(Value::as_str) == Some(self.method.as_str())
            && claims.get("htu").and_then(Value::as_str) == Some(self.target.as_str())
            && claims.get("nonce").and_then(Value::as_str) == Some(self.nonce)
            && match (self.access_hash, claims.get("ath")) {
                (Some(expected), Some(actual)) => actual.as_str() == Some(expected),
                (None, None) => true,
                _ => false,
            }
    }

    fn claims(&self) -> Value {
        let mut fields = json!({
            "jti":"sample", "iat":1, "htm":self.method, "htu":self.target, "nonce":self.nonce
        });
        if let Some(hash) = self.access_hash {
            fields["ath"] = json!(hash);
        }
        fields
    }
}

fn requests() -> BTreeMap<String, Request> {
    let api = surface::document();
    let mut fixtures = BTreeMap::new();
    for (path, operations) in api["paths"].as_object().expect("paths") {
        let mut target = String::from("https://depot.invalid");
        for segment in path.strip_prefix('/').expect("absolute path").split('/') {
            target.push('/');
            target.push_str(if segment.starts_with('{') && segment.ends_with('}') {
                "sample"
            } else {
                segment
            });
        }
        assert!(!target.contains(['{', '}']));
        for (verb, operation) in operations.as_object().expect("methods") {
            let id = operation["operationId"].as_str().expect("operation ID");
            let (nonce, access_hash) = if operation.get("security").is_some() {
                ("sample-authorisation", None)
            } else {
                ("sample-inventory", Some(ORIGINAL))
            };
            let request = Request {
                method: verb.to_ascii_uppercase(),
                target: target.clone(),
                nonce,
                access_hash,
            };
            assert!(fixtures.insert(id.to_owned(), request).is_none());
        }
    }
    assert_eq!(fixtures.len(), OPERATION_COUNT);
    fixtures
}

#[test]
fn same_target_does_not_authorise_a_different_method() {
    let operations = requests();
    let request = &operations["edit"];
    let mut claims = request.claims();
    assert!(request.matches(&claims));
    claims["htm"] = json!("GET");
    assert!(!request.matches(&claims), "read evidence reached an edit");
}

#[test]
fn no_field_coercion_or_implicit_access_hash() {
    for request in requests().values() {
        for name in ["htm", "htu", "nonce", "ath"] {
            let mut fields = request.claims();
            let original = fields.as_object_mut().unwrap().remove(name);
            assert_eq!(request.matches(&fields), original.is_none());
            for wrong in [
                Value::Null,
                json!(1),
                json!(false),
                json!({}),
                json!([original]),
            ] {
                fields[name] = wrong;
                assert!(!request.matches(&fields), "coerced {name}");
            }
        }
    }
}

#[test]
fn target_is_compared_after_request_normalisation() {
    for request in requests().values() {
        let mut fields = request.claims();
        for wrong in [
            request.target.replacen("https:", "http:", 1),
            format!("{}?part=1", request.target),
            format!("{}#part", request.target),
            format!("{}/", request.target),
        ] {
            fields["htu"] = Value::String(wrong);
            assert!(!request.matches(&fields));
        }
    }
}

fn record(trace: &mut String, observed: bool, expected: bool) {
    assert_eq!(observed, expected);
    trace.push(if observed { '1' } else { '0' });
}

fn alterations(request: &Request, trace: &mut String) {
    let mut reject = |name: &str, value: String| {
        let mut fields = request.claims();
        fields[name] = Value::String(value);
        record(trace, request.matches(&fields), false);
    };
    reject("nonce", request.nonce.to_ascii_uppercase());
    reject(
        "htu",
        request.target.replace("depot.invalid", "other.invalid"),
    );
    reject("htu", request.target.replace("/v0/", "/v0/extra/"));
    reject("htm", request.method.to_ascii_lowercase());
    reject("ath", ORIGINAL.to_ascii_uppercase());
    if request.access_hash.is_some() {
        reject("htu", request.target.replace("sample", "Sample"));
        let mut missing = request.claims();
        missing.as_object_mut().unwrap().remove("ath").unwrap();
        record(trace, request.matches(&missing), false);
    }
}

#[test]
fn request_decisions() -> io::Result<()> {
    use std::io::Write as _;
    let requests = requests();
    let candidates: Vec<_> = requests.values().map(Request::claims).collect();
    let mut trace = String::new();
    let mut decisions = 0;
    for (position, (id, mut request)) in requests.into_iter().enumerate() {
        trace.push_str(&id);
        trace.push('=');
        let start = trace.len();
        for (index, fields) in candidates.iter().enumerate() {
            record(&mut trace, request.matches(fields), index == position);
        }
        alterations(&request, &mut trace);
        if request.access_hash.is_some() {
            request.access_hash = Some(ROTATED);
            record(&mut trace, request.matches(&candidates[position]), false);
            record(&mut trace, request.matches(&request.claims()), true);
        }
        let stale = request.claims();
        request.nonce = "next-nonce";
        record(&mut trace, request.matches(&stale), false);
        record(&mut trace, request.matches(&request.claims()), true);
        decisions += trace.len() - start;
    }
    assert_eq!(decisions, 378);
    writeln!(io::stdout().lock(), "binding-v3 {trace}")
}
```

The [joint procedure](comparison-suite.md#require-all-cases) runs this
second PowerShell block after the first in the same scope. Fixture mode
checks the four Rust tests independently of the schema comparison.

```powershell
function Assert-ProofReport([string]$Case, [string]$Prefix, [string]$Expected) {
    $target = Join-Path $outputRoot 'wire'
    Push-Location -LiteralPath $inventoryTrial
    try {
        $out = cargo +1.100.1 test --locked --offline --target-dir $target --lib -- $Case --exact --quiet
        if ($LASTEXITCODE) { throw "Failed proof check $Case" }
    } finally {
        Pop-Location
    }
    $report = @($out | Where-Object { $_.StartsWith($Prefix, [StringComparison]::Ordinal) })
    if (@($out -cmatch '^test result: ok\. 1 passed; 0 failed; 0 ignored;').Count -ne 1 -or
        $report.Count -ne 1 -or
        ![string]::Equals($report[0], $Prefix + $Expected, [StringComparison]::Ordinal)) {
        throw "Unexpected proof report for $Case"
    }
}
Assert-ProofReport 'binding::request_decisions' 'binding-v3 ' $decisions.ToString()
'Matched 378 request binding decisions.'
```

# Decoded proof and request binding for draft.3

> **Doc type:** Living spec — isolated comparison for #124. Last reviewed: 2026-12-23.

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
                $fields.ath = 'ungWv48Bz-pBQUDeXa4iI7ADYaOWF3qctBD_YfIAFa0'
            }
            Assert-DepotShape @{header=$header; claims=$fields} $proofShape $true
            @{id=$method.Value.operationId; request=$request; claims=$fields}
        }
    }
)
if ($observations.Count -ne 15 -or @($observations.id | Sort-Object -Unique).Count -ne 15) {
    throw 'Missing request fixtures'
}
$matched = 0
$altered = 0
foreach ($current in $observations) {
    $request = $current.request
    foreach ($candidate in $observations) {
        $expected = $candidate.id -ceq $current.id
        $actual = Test-DepotRequestBinding $request $candidate.claims
        if ($actual -isnot [bool] -or $actual -ne $expected) { throw "Request mismatch at $($current.id)" }
        if ($actual) { $matched++ }
    }
    $fields = $current.claims
    $changes = @(
        @{name='nonce'; value=$fields.nonce.ToUpperInvariant()}
        @{name='htu'; value=$fields.htu.Replace('depot.invalid','other.invalid')}
        @{name='htu'; value=$fields.htu.Replace('/v0/','/v0/extra/')}
        @{name='htm'; value=$fields.htm.ToLowerInvariant()}
        @{name='ath'; value=$placeholder}
    )
    if ($request.resource) {
        $changes += @{name='ath'; value=$null}
        $changes += @{name='htu'; value=$fields.htu.Replace('sample','Sample')}
        $rotated = $request.Clone()
        $rotated.marker = 'abcd'
        if (Test-DepotRequestBinding $rotated $fields) { throw 'Reused access hash' }
        $altered++
    }
    foreach ($change in $changes) {
        $copy = $fields.Clone()
        if ($null -eq $change.value) { $copy.Remove($change.name) }
        else { $copy[$change.name] = $change.value }
        if (Test-DepotRequestBinding $request $copy) { throw "Accepted changed $($change.name)" }
        $altered++
    }
}
if ($matched -ne 15 -or $altered -ne 111) { throw 'Incomplete binding checks' }
'Checked 225 request pairs with 15 matches and rejected 111 changes.'
```

On 23 December 2026 the Windows x86-64 run matched only the 15 intended
pairs out of 225. Five changes per operation and three further changes
per inventory operation failed, including all twelve changed access
markers. The method check distinguished a read from an edit on the
same record. Repeat with each comparison omitted separately and require
a failure. Check both products and real credential rotation independently.

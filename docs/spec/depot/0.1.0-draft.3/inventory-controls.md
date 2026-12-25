# Inventory refusal checks for draft.3

> **Doc type:** Living spec — isolated checks for draft.3. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md#responses-and-retries) · [Decoded cases](inventory-replies.md) · [Joint comparison](comparison-suite.md)

## Response descriptions and bodies

Run this block after both [offline checks](checks.md). For each of 401
and 503, remove each mandatory header from the ordinary refusal and
the HEAD refusal. Change the ordinary media types, reference and
problem type. Add a body to HEAD. Require all eleven changes per status
to fail for the intended reason and restore the original after each.
For upload append (409), edit and stock (412) and download (416), drop
or replace the type constraint and try the unrestricted default.
The default itself must still refer directly to the shared problem.

Combine the local problem definition with the response-specific
constraint. Try each problem with every status from 400 to 599.
Only the matching status may pass. Also try a complete, otherwise
valid 403 problem in both roles to check the narrower constraint.

```powershell
$rejected = 0
foreach ($profile in @(
    @{ body='authentication'; head='offsetAuthentication'; status=401;
       field='WWW-Authenticate'; reason='Challenge' },
    @{ body='busy'; head='offsetBusy'; status=503;
       field='Retry-After'; reason='Capacity' }
)) {
    $ordinary = $parts.responses[$profile.body]
    $head = $parts.responses[$profile.head]
    foreach ($reply in $ordinary,$head) {
        foreach ($change in @(
            @($reply.headers,'Cache-Control',$null,'Inventory cache'),
            @($reply.headers,$profile.field,$null,$profile.reason),
            @($reply.headers,'DPoP-Nonce',$null,'Nonce')
        )) {
            Assert-DepotResponseControl $api $old $change
            $rejected++
        }
    }
    $problem = $ordinary.content['application/problem+json'].schema
    foreach ($change in @(
        @($ordinary,'content',$null,'Inventory problem'),
        @($ordinary.content,'application/json',@{},'Inventory problem'),
        @($problem,'$ref','./exchange.json#/$defs/create','Inventory problem'),
        @($problem.properties.type,'const','urn:spurwerk:depot:denied','Inventory problem'),
        @($head,'content',$ordinary.content,'Unexpected body')
    )) {
        Assert-DepotResponseControl $api $old $change
        $rejected++
    }
    Assert-DepotProtection $api $old

    $shape = @{
        '$defs' = $schemas['exchange.json'].'$defs'
        '$ref' = '#/$defs/problem'
        properties = $problem.properties
    } | ConvertTo-Json -Depth 100 -Compress
    foreach ($status in 400..599) {
        $sample = @{ type="urn:spurwerk:depot:$($profile.body)"; status=$status; title='Example' }
        Assert-DepotShape $sample $shape ($status -eq $profile.status)
    }
    Assert-DepotShape @{type='urn:spurwerk:depot:denied'; status=403; title='Denied'} $shape $false
}
if ($rejected -ne 22) { throw 'Inventory refusal coverage' }
'Rejected 22 weakened inventory responses and checked 402 problem bodies.'

$constraints = 0
foreach ($op in $api.paths.Values.Values) {
    foreach ($code in '409','412','416') {
        if (!$op.responses.Contains($code)) { continue }
        $reply = $op.responses[$code]
        if ($reply.'$ref') { $reply = $parts.responses[$reply.'$ref'.Split('/')[-1]] }
        $shape = $reply.content['application/problem+json'].schema
        foreach ($change in @(
            @($shape.properties.type,'const',$null,'Inventory problem'),
            @($shape.properties.type,'const','urn:spurwerk:depot:conflict','Inventory problem'),
            @($op.responses,$code,@{'$ref'='#/components/responses/problem'},'Inventory problem')
        )) {
            Assert-DepotResponseControl $api $old $change
            $constraints++
        }
    }
}
$defaultProblem = $parts.responses.problem.content['application/problem+json'].schema
Assert-DepotResponseControl $api $old @($defaultProblem,'properties',@{},'Inventory problem')
if ($constraints -ne 12) { throw 'Named problem coverage' }
Assert-DepotProtection $api $old
'Rejected 12 weakened operation constraints and one changed default problem.'
```

## Compare decoded decisions

Use the [joint procedure](comparison-setup.md) for this block. It
provides the locked scratch package and the inherited
[trace reader](../0.1.0-draft.2/comparison-checks.md).
Read the four checked challenge values in the order of the
[operation checks](checks.md#operations). Compare an empty response and
the authentication problem for each value, first on an ordinary
inventory request, then on HEAD. **X** means the response shape is
wrong, **S** stops the request and **C** passes an explicit challenge
to the retry checks. The two shapes cover all twelve operations.

```powershell
$decisions = foreach ($name in 'authentication','offsetAuthentication') {
    $reply = $parts.responses[$name]
    foreach ($value in $nonceErrors) {
        foreach ($body in $false,$true) {
            if ($body -ne $reply.Contains('content')) { 'X' }
            elseif ($value -ceq 'DPoP error="use_dpop_nonce"') { 'C' }
            else { 'S' }
        }
    }
}
if ($decisions.Count -ne 16) { throw 'Inventory challenge coverage' }
$case = 'challenge::inventory::response_decisions'
$observed = Get-DepotTrace $trial save $case 'inventory-v3 ' @()
if (![string]::Equals($observed, ($decisions -join ''), [StringComparison]::Ordinal)) {
    throw 'Inventory challenge mismatch'
}
'Matched 16 decoded inventory decisions.'
```

## Trial evidence

On 23 December 2026 the baseline accepted six defective 401 descriptions.
Both missing cache directives, a missing problem, an extra media type,
a different schema reference and a different problem type passed.
The revised checks rejected all 22 changes across both statuses.
All 402 problem bodies and 16 decoded decisions gave the expected results.

Each of ten isolated changes to the Rust example made a test fail.
They permitted duplicate nonces or challenges, dropped the cache, status
or body check, retried a denial, ignored completion, origin or generation,
or saved the nonce for the wrong endpoint. All six tests passed before
the changes and after restoring the example.

## Scope

These checks use the draft's [OpenAPI description](openapi.json) and
[problem schema](exchange.json) on synthetic data. They cannot establish
the authenticity of a response. Keep byte validation and the transport
review separate. Checked [RFC 9110 §9.3.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-9.3.2),
[RFC 9449 §9](https://www.rfc-editor.org/rfc/rfc9449.html#section-9) and
[RFC 9457 §3.1.2](https://www.rfc-editor.org/rfc/rfc9457.html#section-3.1.2)
on 23 December 2026.

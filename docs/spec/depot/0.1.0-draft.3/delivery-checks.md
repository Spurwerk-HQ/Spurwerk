# Version pairs for draft.3

> **Doc type:** Living spec — synthetic review cases. Last reviewed: 2026-12-23.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Contract](README.md) · [Joint comparison](comparison-suite.md) · [Preparation](comparison-setup.md)

Apply the [review procedure](../0.1.0-draft.2/delivery-checks.md#publishing-evidence-for-a-tested-pair)
to a fresh report for this version. Keep the [base groups](../0.1.0-draft.2/delivery-checks.md#offline-completeness-check)
and repeat the [device checks](../../../adr/0050-depot-credentials-bound-to-a-pairing-key.md#checks-in-m2)
at M2 and M9. Expand each group into the individual trials for the
actual packages and platforms before a release review. A pending
platform keeps the report incomplete.

| Gate | Base groups across five platforms | Additional device groups | Total sample rows |
|---|---:|---:|---:|
| M2 | 110 | Seven per build and one extra per headless installation | 185 |
| M6 | 200 | None | 200 |
| M9 | 310 | Repeat all 75 against the release candidates | 385 |

## Device coverage

The preparation script extracts the two earlier functions without
running their draft.2 samples. It scopes the earlier requirements to
`Get-BaseRequirements`. The shared completeness check calls the expanded
requirements below. Derive the device rows from the pairing group once
per platform and build. The headless service must sign without a prompt.

```powershell
function Get-DepotRequirements($milestone) {
    foreach ($slot in Get-BaseRequirements $milestone) {
        $slot
        if ($slot.case -cne 'pairing') { continue }
        $groups = @(
            'key-lifecycle','credential-binding','proof-fields','proof-reservation'
            'fresh-proof-receipt','renewal-reuse','signing-load'
            if ($slot.build -ceq 'headless') { 'unattended-signing' }
        )
        foreach ($group in $groups) {
            @{ platform=$slot.platform; build=$slot.build; case=$group }
        }
    }
}
```

## Mixed evidence

Use the two reviewed commits, the Spurwerk fixture revision and the
ordered input record from the joint comparison. The product version
labels, run references, reviewers and outcomes are synthetic. Even a
complete matrix of old results must fail. Exercise each gate in both
orders and replace individual results without changing the row count.

```powershell
$expected = @{
    spurwerk = 'sample-client'
    depot = 'sample-service'
    spurwerkCommit = $spurwerkCommit
    depotCommit = $depotCommit
    contract = '0.1.0-draft.3'
    fixtures = $spurwerkCommit
    inputs = $before -join [char]10
}
$counts = [ordered]@{ M2=185; M6=200; M9=385 }
foreach ($gate in $counts.Keys) {
    $expected.milestone = $gate
    $rows = @(foreach ($slot in Get-DepotRequirements $gate) {
        $expected + $slot + @{ result='pass'; run="sample-$($slot.build)"; reviewer='test' }
    })
    $size = $counts[$gate]
    if ($rows.Count -ne $size -or !(Test-DepotPair $expected $rows) -or
        !(Test-DepotPair $expected $rows[($size-1)..0])) { throw "Incomplete $gate example" }

    $old = @(foreach ($row in $rows) {
        $copy = $row.Clone()
        $copy.contract = '0.1.0-draft.2'
        $copy
    })
    if (Test-DepotPair $expected $old) { throw "Accepted draft.2 for $gate" }

    $changes = @{
        contract='0.1.0-draft.2'
        inputs=($before[0..($before.Count-2)] -join [char]10)
        fixtures='other-fixtures'
        spurwerkCommit='other-client'
        depotCommit='other-service'
        milestone=if ($gate -ceq 'M9') { 'M2' } else { 'M9' }
        result='skipped'
    }
    foreach ($key in $changes.Keys) {
        $mixed = $rows.Clone()
        $mixed[-1] = $rows[-1].Clone()
        $mixed[-1][$key] = $changes[$key]
        if (Test-DepotPair $expected $mixed) { throw "Accepted mixed $key for $gate" }
    }
    $duplicate = $rows.Clone()
    $duplicate[-1] = $rows[0]
    if (Test-DepotPair $expected $duplicate) { throw "Accepted duplicate for $gate" }

    $service = @($rows | Where-Object { $_.case -ceq 'unattended-signing' })
    if ($gate -ceq 'M6') {
        if ($service.Count) { throw 'Unexpected M6 signing group' }
        continue
    }
    if ($service.Count -ne 5) { throw "Missing $gate signing platforms" }
    foreach ($row in $service) {
        if ($row.build -cne 'headless') { throw 'Unexpected signing client' }
        $mixed = $rows.Clone()
        $index = [array]::IndexOf($rows, $row)
        $mixed[$index] = $row.Clone()
        $mixed[$index].build = 'desktop'
        if (Test-DepotPair $expected $mixed) { throw "Desktop replaced the $gate service" }
    }
}
'Checked 185 M2, 200 M6 and 385 M9 synthetic rows in both orders.'
```

These checks exercise report completeness only. They never sign a
request or establish compatibility between running products.

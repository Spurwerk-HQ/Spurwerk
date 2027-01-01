# Inventory state comparisons for draft.3

> **Doc type:** Living spec — isolated checks for draft.3. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

[Joint run](comparison-suite.md) · [Assembly](comparison-setup.md) · [Inherited rules](README.md#inherited-rules)

## Observations

Use the [assembled procedure](comparison-setup.md). The first two blocks
require a joint run. Assemble the
[dependency-free models](../0.1.0-draft.2/comparison-suite.md#assemble-the-models)
and require all 39 [Depot observations](../0.1.0-draft.2/comparison-suite.md#check-the-service-observations)
to reproduce their reviewed digests. Check the eleven fixture files
against the corresponding observations before running the models and
again after the final test. Keep the recovered queue journal separate.

The synthetic transport decisions use fixed results. They open no
connections. The authorisation module supplies the existing decoded
fixtures. Check newly issued credentials under draft.3 only. The thirteen
inventory comparisons use a separate locked Cargo project
with the current inventory schema and the [projected examples](exchange-checks.md).
A service digest alone cannot establish client agreement.

Corrected 2026-12-25. Repeat the joint run in a clean checkout. The
[custom grant cases](../0.1.0-draft.2/wire-check/tests/record_values/custom_grants/)
belong to the `record_values` tree. Copy that tree once. The test must
work without an empty `tests/custom_grants` directory at the top level.

```powershell
function Assert-Samples {
    if ($inputs.Count -ne 11) { throw 'Incomplete model inputs' }
    foreach ($entry in $inputs.GetEnumerator()) {
        $path = Join-Path $trial "$($entry.Key).bin"
        $expectedHash = Get-ReceiptHash $observed[$entry.Value]
        if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -cne $expectedHash) {
            throw "Changed model input $($entry.Key)"
        }
    }
}
Assert-Samples
'Checked 39 Depot results and 11 model inputs.'

$base = $contract
[IO.File]::AppendAllText((Join-Path $trial 'src/lib.rs'), [char]10 + 'mod responses;' + [char]10)
Add-ExampleModule save/challenge signing signing-checks
Add-ExampleModule save/challenge inventory inventory-replies
Add-ExampleModule save/inventory dispatch dispatch-cases
Add-ExampleModule save/queue recovery recovery-checks
New-ExampleModule recovery-cases save/recovery_cases
New-ExampleModule collection-cases save/collection_cases
[IO.File]::WriteAllText((Join-Path $trial 'src/responses.rs'), (Get-ExampleBlock reply-checks rust))
[IO.File]::WriteAllText((Join-Path $trial 'src/response_cases.rs'), (Get-ExampleBlock reply-cases rust))

if ($observed.outcome -cne ('CRDDD' + ('D' * 15) + ('R' * 5) + ('D' * 75) + ('R' * 25))) {
    throw 'Original outcome decisions'
}
if ($observed['proof-receipts'] -cne ('CDCDGDGDCDCDGDGDRDRDGDGD' * 2)) {
    throw 'Proof receipt decisions'
}
$proofs = Get-DepotTrace $trial save 'challenge::joint::proof_receipts' 'challenges-v1 ' @()
$live = '12SS12SS1RSSRSSS' * 2
$closed = 'RSSS' * 8
if ($proofs -cne (($live + $closed + $live + ($closed * 3)) * 2)) { throw 'Challenge decisions' }
'Both clients passed 96 sequences of four challenges.'
```

## Ordered client results

The assembler selects the ten [model comparisons](../0.1.0-draft.2/comparison-suite.md#compare-the-clients)
for committed edits, paging, stopped reads, query choices, selected
records, article names, the queue, quantities, description edits and
curve allowances. Each must match the corresponding checked service
result, including decision order. Compare the second queue observation
with the first. Verify both subscriptions' note handling and recovered
receipt bodies against the complete representation digests.

```powershell
Compare-ClientCase pages wire record_values 'selection::records::page_batch::matrix::page_matrix'
'Matched 160 ordered page decisions from the bounded reader.'
$case = 'selection::records::write_cases::write_receipts::receipt_access'
$access = Get-DepotTrace $wire record_values $case 'receipt-access-v1 ' @() wire
$targets = $observed['receipt-targets']
$perKind = 6
$writable = $targets.Substring(0, 3 * $perKind)
$split = $targets.Substring(5 * $perKind, $perKind)
Assert-DepotTraces 'receipt access' $access (($writable + $split) * 2) ((('CCDDCC' * 3) + 'CCDDDD') * 2)
'Matched 48 client receipt access decisions against 24 Depot outcomes.'
if ($service -cne $observed.queue) { throw 'Queue drift' }
$reviews = Get-DepotTrace $trial pages 'notes::snapshot_notes' 'note-review-v1 ' @()
$current = 'CXKXKKKKSXXK' + ('K' * 36)
$reference = ($current + ('D' * 48) + ('G' * 48) + ('R' * 96)) * 2
if ($reviews -cne $reference) { throw 'Snapshot note decisions' }
'Checked ten model comparisons and 480 snapshot note decisions.'

$recovered = Get-DepotTrace $trial receipt recover_depot_receipts 'recovered-v1 ' @()
Assert-ReceiptRecovery $observed.recovery $recovered
'Checked three recovered receipts against whole-file SHA-256.'
```

## Interrupted upload

In contract and joint runs check the stored receipt against both schemas.
Each must reject a zero size, an extra byte, a shorter digest and a photo
category on a PDF. Only the joint run reconstructs the original transfer.
Use the [maximum document case](../0.1.0-draft.2/upload-comparison.md).
Both clients must send only the forty remaining blocks after a 10 MiB
interruption. Compute the digest over all fifty blocks. Reject the old
declaration under both the complete schema and the upload role. Change
only the synthetic version marker in memory and require both checks to
pass. Reject an oversized or empty document, a truncated digest and a
photo category on a PDF. Never relabel a received message.

```powershell
function Test-UploadDeclaration {
    $exchange = Get-Content "$base/exchange.json" -Raw
    $role = @{ '$ref' = '#/$defs/upload'; '$defs' = $schemas['exchange.json'].'$defs' }
    $upload = ConvertTo-Json $role -Depth 100 -Compress
    $stored = Get-Content "$base/examples/document.json" -Raw | ConvertFrom-Json -AsHashtable
    foreach ($shape in $exchange, $upload) {
        Assert-DepotShape $stored $shape $true
        foreach ($change in @(
            @('size', (50MB + 1)),
            @('size', 0),
            @('sha256', $stored.sha256.Substring(1)),
            @('category', 'photo')
        )) {
            if ($change.Count -ne 2) { throw 'Expected field and replacement' }
            $invalid = @{} + $stored
            $invalid[$change[0]] = $change[1]
            Assert-DepotShape $invalid $shape $false
        }
    }
    'Checked the stored document and eight rejection controls.'
    if (!$paired) { return }

    $suffix = Get-DepotTrace $trial save 'upload::document_suffix' 'suffix-v1 ' @()
    $fixture = Get-DocumentDeclaration $observed.document $suffix | ConvertFrom-Json -AsHashtable
    if ($fixture.context.version -cne '0.1.0-draft.2') { throw 'Unexpected source version' }
    foreach ($shape in $exchange, $upload) {
        Assert-DepotShape $fixture $shape $false
    }
    $fixture.context.version = $version
    foreach ($key in 'version', 'instance', 'inventory', 'generation') {
        if ($stored.context[$key] -cne $fixture.context[$key]) { throw "Document context $key" }
    }
    foreach ($key in 'operation', 'fileId', 'category', 'mediaType', 'sha256') {
        if ($stored[$key] -cne $fixture[$key]) { throw "Document receipt $key" }
    }
    if (($stored.size -isnot [long] -and $stored.size -isnot [int]) -or $stored.size -ne $fixture.size) {
        throw 'Document receipt length'
    }
    foreach ($shape in $exchange, $upload) {
        Assert-DepotShape $fixture $shape $true
    }
    'Matched the final document receipt to the reconstructed 50 MiB transfer.'
    'Checked both 40-piece suffixes and rejected both old declarations.'
}
Test-UploadDeclaration
```

## Inventory comparisons

The assembler runs this fourth block in all three modes.
Combine the seven [reviewed test targets](../0.1.0-draft.2/wire-check/README.md)
into six. Put the retry tests and value modules in one temporary target
so both reads can run the exact value checks before updating a selection.
Expose only the two trusted fixture definitions to this target. Keep the
original tests and both retry comparisons.
Use the [registered compiler and dependency scope](../../../plan/04-architecture.md#11-native-code-exception-register).
On 1 January 2027 the owner renewed the isolated comparison and approved
synthetic standard input. The [test package](../0.1.0-draft.2/wire-check/README.md)
uses serde_json 1.0.158. Its build script still writes private Rust modules
and selects a word size. For it, serde_core 1.0.230 and zmij 1.0.23 the
stable index checksums, archive sources, licences and upstream manifests
matched. The two compiler version probes and empty assembly barriers
retain their limited scope. The draft.2 messages are unchanged.

On 25 December 2026 all eleven locked versions matched the latest stable
entries in the [sparse index](https://index.crates.io/config.json). Each archive
matched both checksums and its extracted files matched the local Cargo sources.
The MIT licence files and the additional Unicode licence were present.
The inline assembly in [zmij 1.0.23](https://github.com/dtolnay/zmij/tree/7b7cc48b58028e8af7be87e94c0c1c8936f1a57c)
contains only compiler barriers. The [renewal](../../../plan/04-architecture.md#11-native-code-exception-register)
covers this comparison on Rust 1.101.0.

On 24 December 2026 all eleven registry packages again matched the stable
sparse index and archive hashes. On 23 December 2026 the manifests, licences and Rust sources
of serde_core 1.0.230, serde_json 1.0.157 and zmij 1.0.23 matched their
[registered revisions](../0.1.0-draft.2/wire-check/README.md).
Keep the manifest, lock and test logic in the temporary directory.
Use all 38 exchange fixtures, including the twelve positive cases
with a versioned context. The
[projection](exchange-checks.md#scope-of-the-version-change) preserves the
lot creation and every note. In the temporary selection check require
draft.3 and reject draft.2. Leave the prior checkout unchanged.

```powershell
function New-InventoryTrial {
    $inventoryRoot = Join-Path $outputRoot 'inventory'
    $wire = Join-Path $inventoryRoot 'wire-check'
    $tests = Join-Path $wire 'tests'
    $source = Join-Path $legacy 'wire-check'
    $null = New-Item -ItemType Directory -Path $tests
    foreach ($file in 'Cargo.toml','Cargo.lock','clippy.toml','deny.toml') {
        Copy-Item -LiteralPath (Join-Path $source $file) -Destination $wire
    }
    foreach ($name in 'basic_fields','receipt_targets','record_values','stock_grants','technical','warranty') {
        Copy-Item -LiteralPath (Join-Path $source "tests/$name.rs") -Destination $tests
    }
    foreach ($name in 'record_retry','record_values') {
        Copy-Item -LiteralPath (Join-Path $source "tests/$name") -Destination $tests -Recurse
    }
    $values = Join-Path $tests 'record_values.rs'
    $retry = [IO.File]::ReadAllText((Join-Path $source 'tests/record_retry.rs'))
    $declarations = [IO.File]::ReadAllText($values)
    $start = $declarations.IndexOf('#[path = ', [StringComparison]::Ordinal)
    if ($start -lt 0) { throw 'Missing record modules' }
    $combined = $retry.TrimEnd() + [char]10 + [char]10 + $declarations.Substring($start)
    [IO.File]::WriteAllText($values, $combined)
    $grants = Join-Path $tests 'record_values/custom_grants.rs'
    $fixtures = [IO.File]::ReadAllText($grants).TrimEnd() + [char]10 + [char]10 +
        'pub(super) const SELECTED: &[Definition] = &[FAN, INSCRIPTION];' + [char]10
    [IO.File]::WriteAllText($grants, $fixtures)
    if ((Get-FileHash $values).Hash -cne '6280D589AB09277D9BF3B0F59CBA1259A1195770A509BE6E5A0B43A52F0F26EF' -or
        (Get-FileHash $grants).Hash -cne 'D021DD662D93E47A1189C12E1C46EAE2BAA0B425324B8521A5C6998EE509B955') {
        throw 'Review combined inventory tests'
    }
    $documents = @{
        '9FD872190D880F482D22DF5F712F2380D1192ED59A0A0218031CB535A9DA586C' = 'previous.json'
        '69A6DB5F529DE95A01CBD2845557C44CD4D6E86B8B2A4B30FEEE06943DD665E8' = 'openapi.json'
        '6D5E6B5C4F4E5E7F650A4EB5D582FD1169226E3F443A98718A3940B307FDFC00' = 'exchange.json'
        '6550C4CE1859ECB6DC6633B03D71EEF1E0149BA47FC557EDD7332A1DC4CDBB8E' = 'proof.json'
        'CEC06D3ADAE7CC3C588F9082C252D95722CA1F7D72A05128A86E68600882C6AB' = 'authorisation.json'
    }
    foreach ($entry in $documents.GetEnumerator()) {
        $name = $entry.Value
        $inputPath = if ($name -ceq 'previous.json') {
            Join-Path $legacy 'openapi.json'
        } else {
            Join-Path $contract $name
        }
        $copy = Join-Path $inventoryRoot $name
        Copy-Item -LiteralPath $inputPath -Destination $copy
        if ((Get-FileHash -LiteralPath $copy -Algorithm SHA256).Hash -cne $entry.Key) {
            throw "Review document $name"
        }
    }
    $examples = New-Item -ItemType Directory -Path (Join-Path $inventoryRoot 'examples')
    $prior = Split-Path $legacy -Leaf
    $version = Split-Path $contract -Leaf
    $files = @(Get-ChildItem -LiteralPath (Join-Path $legacy 'examples') -File -Filter '*.json')
    if ($files.Count -ne 38) { throw 'Review the inherited example set' }
    foreach ($file in $files) {
        $name = $file.BaseName
        $payload = [IO.File]::ReadAllText($file.FullName)
        $current = Get-ExchangeExample $name $payload
        $path = Join-Path $examples.FullName "$name.json"
        [IO.File]::WriteAllText($path, $current)
        if ([IO.File]::ReadAllText($path) -cne $current) { throw "Changed fixture $name" }
    }
    $commands = New-Item -ItemType Directory -Path (Join-Path $wire 'examples')
    Copy-Item -LiteralPath (Join-Path $contract 'stdin-check.rs') -Destination $commands.FullName
    $src = New-Item -ItemType Directory -Path (Join-Path $wire 'src')
    foreach ($module in 'checks','fixtures','flat','grammar','wire') {
        Copy-Item -LiteralPath (Join-Path $source "src/$module.rs") -Destination $src.FullName
    }
    Copy-Item -LiteralPath (Join-Path $contract 'examples') -Destination (Join-Path $inventoryRoot 'current') -Recurse
    $authorisation = [IO.File]::ReadAllText((Join-Path $source 'src/authorisation.rs'))
    $modules = [ordered]@{
        lib = Get-ExampleBlock state-checks rust
        binding = Get-ExampleBlock request-checks rust
        proof = Get-ExampleBlock proof-shape rust
        proof_input = Get-ExampleBlock proof-input rust
        raw_replies = Get-ExampleBlock raw-replies rust
        receipt = Get-ExampleBlock raw-receipts rust
        records = Get-ExampleBlock raw-reads rust
        page_batch = Get-ExampleBlock page-batch rust
        page_cases = Get-ExampleBlock page-cases rust
        page_matrix = Get-ExampleBlock page-matrix rust
        writes = Get-ExampleBlock raw-writes rust
        write_cases = Get-ExampleBlock write-cases rust
        write_receipts = Get-ExampleBlock write-receipts rust
        read_fields = Get-ExampleBlock read-fields rust
        scalar = Get-ExampleBlock read-fields rust 1
        clearance = Get-ExampleBlock read-clearance rust
        read_cases = Get-ExampleBlock read-cases rust
        identifier = Get-ExampleBlock identifiers rust
        receipt_fields = Get-ExampleBlock receipt-fields rust
        upload = Get-ExampleBlock raw-uploads rust
        refusal = Get-ExampleBlock raw-inventory rust
        progress = Get-ExampleBlock upload-progress rust
        surface = Get-ExampleBlock surface rust
        response_cases = Get-ExampleBlock reply-cases rust
        responses = (Get-ExampleBlock reply-checks rust) + [char]10 + '#[path = "raw_replies.rs"]' + [char]10 + 'mod raw_replies;' + [char]10
        authorisation = $authorisation + [char]10 + '#[path = "responses.rs"]' + [char]10 + 'mod responses;' + [char]10
    }
    $expected = @{
        lib = '2DA8A9677DE3D48449794D819DF08DD1BFCD3E057DC33E6B01CD8C652B7807D7'
        binding = 'D66206EC5F3A05299285F025B7818510F986068B0C128F4FE39A138ECA7B5697'
        proof = 'B7A7549E0EA5D7D0AF103027985CE74351758A814B093C7FF662247D6AE5291D'
        proof_input = '97AB4AA101AF2921CFDF92F71B4D6D011524AB8A56E54E26DA4118792C2B069E'
        surface = 'EC87EC91E4ABAB33A417BB1A002B9422AF22E0D5A359BA5D6AD89D815956658B'
        raw_replies = '9E6FE7DB1D0A732C82CFE06C08EF1922FE1A39C7D974BBE5549E5D6B531635DE'
        receipt = '050BDA9EFE551499DDC004E5EBA7C5E47F79BE45BD298B1720CAE223A302C28A'
        records = '73541C6BDF00EDAC708F6C3F77864292DFBB5849A9E5258B2C9B3DBD325EB8E4'
        page_batch = '644D9D24913D1395F5D0BDDC20925C1F2BC08288B67DF721F84DCF5EA8D0C36A'
        page_cases = '48B6DD670CE9FE20E44C9FA1F8BD2B51410DB891DD6006539E7EA5DB19CB8B4E'
        page_matrix = 'EC9B30F24FE1FD777DC0B8A48A2595AFD6D8A02D3B6722DCB6F3948AD24C593D'
        writes = '64B3400F22AA043774D02AE2E447D59B675D802BDDE66DA130BD7A8FFB56AFCC'
        write_cases = 'B567C70CA4F302BD456E9CFEBDBEE61F45CD760F44EFB385475B3DF7F7176DA7'
        write_receipts = 'A330F62C367120210F8506E15D6EAED0D93F03C6D0B9D94903C5796F1E16C61E'
        read_fields = '926F2C1E8DBB2EC6516E22EF7F7C9C8019DFB4573AE03211A3FD75C968B43B4E'
        scalar = '403B85EF59F5F04553C222C9B669DBE1EBB3E9673ED3DD1A1CC709186BC67F70'
        clearance = 'E79F7E731F45D56303FD39BB6593AF72B0E75EA8BA793631FE3D051C37DCB6D5'
        read_cases = 'AB3364A403A79B97C774C49EC33BED1B849861E9A6E7D776829C468BBB8A89FF'
        identifier = 'B9978E40C05DDF64BDF1590A4D412DB28B39CC6FE293E3185BBFE4CC6C01769C'
        receipt_fields = 'F95ABB47D4AA325B1AF83B466359AD68854FC139EB7502669923156B62E80720'
        upload = 'ACA97660FE9468D9092E2DA5FC38579EB6516BA763D3C2A0AE63111353D96AB1'
        refusal = 'CA5CB8115C13E03368E74633823B3989D5642A441DCEBD333EB1DD54CC7DDCAD'
        progress = 'D038344F875F61AA11749F3F72C24E2E7C65AA3E28DF2A6AD0782FC27568E9AE'
        response_cases = '71E4FB92EB9FB5A7CFD7B423F4AE3FF848D7A0A812C5F3F32F05E5B15F6E43AB'
        responses = '5E5D4049D0B1C94F4091DC68B8A88A5621701870158723EC45FBB2EF7E199264'
        authorisation = 'F8639B48BC558208AE057BD14438407AF05C9A60B5BE4B9D1749CE2F963ED176'
    }
    if ($modules.Count -ne $expected.Count) { throw 'Incomplete module list' }
    foreach ($module in $modules.Keys) {
        $path = Join-Path $src.FullName "$module.rs"
        [IO.File]::WriteAllText($path, $modules[$module])
        if ((Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -cne $expected[$module]) {
            throw "Review module $module"
        }
    }
    $selection = Join-Path $tests 'record_retry/selection.rs'
    $original = [IO.File]::ReadAllText($selection)
    $match = 'context["version"] == "0.1.0-draft.2"'
    $refusal = '("version", "0.1.0-draft.1")'
    foreach ($expression in $match, $refusal) {
        if ($original.Split($expression, [StringSplitOptions]::None).Count -ne 2) {
            throw 'Review the inventory version checks'
        }
    }
    $current = $original.Replace($match, 'context["version"] == "0.1.0-draft.3"').Replace(
        $refusal, '("version", "0.1.0-draft.2")')
    $current = $current.TrimEnd() + [char]10 + [char]10 + '#[path = "../../src/records.rs"]' + [char]10 + 'mod records;' + [char]10
    [IO.File]::WriteAllText($selection, $current)
    if ([IO.File]::ReadAllText($selection) -cne $current) { throw 'Inventory version mismatch' }
    $wire
}
New-InventoryTrial
```

Compare [all thirteen inherited traces](../0.1.0-draft.2/comparison-suite.md#compare-the-clients)
with the checked Depot outputs in order. Cover receipt targets, two retry
matrices, price precision, calendar days, stock, custom fields, three
restricted access decisions, basic fields, equipment and warranties.
Check authorisation and proof verification separately.

The 23 December 2026 Windows x86-64 trial failed the selection check
with the old version and passed all 49 tests with the projected cases.

In the temporary selection module also run eight [read envelope tests](raw-reads.md)
and eight [nested field tests](read-cases.md) against the same record
namespace. Check twelve [page sequences](page-cases.md) and
[expiry during a hold](page-matrix.md). Compare the [160 ordered decisions](page-matrix.md)
with the existing Depot page result in the joint run. Compare the 48
[receipt access decisions](write-receipts.md#record-access) against both
the checked service result and the expected order for both routes.
Check eight [write cases](write-cases.md) through the same
bounded reader. Both sets use the [equipment count matrix](read-cases.md#equipment-count-matrix)
to check 3,300 raw inputs. The shared [identifier rule](identifiers.md) covers
these reads and writes, record receipts and upload receipts.
The record target also runs four
[receipt budget checks](receipt-fields.md#token-limits-before-decoding),
seven [receipt checks](raw-receipts.md), seven [upload checks](raw-uploads.md)
and nine [request and response checks](write-receipts.md). It requires 101 tests.
For each trace omit the call, assign it to the model project and supply
a changed service result in separate runs. All 39 controls failed as expected.

## JSON envelope checks

Use the [shared bounded reader](../0.1.0-draft.2/wire-check/src/wire.rs)
and its grammar, limit and fixture tests. Require 68 library tests before
comparing inventory decisions. These cover 14 envelope checks, eight
[OAuth body checks](raw-replies.md), nine [inventory refusal checks](raw-inventory.md),
eight [progress checks](upload-progress.md),
four [OpenAPI checks](surface.md), four [request checks](request-checks.md#independent-request-comparison),
four [proof structure tests](proof-shape.md), five [proof input tests](proof-input.md)
and the twelve decoded cases shared
with the model. The 25 negative examples still contain
well-formed JSON. Their rejection belongs to the [schema checks](exchange-checks.md).
Keep the four draft.3 messages separate so the article example cannot
replace the inherited lot. The earlier bearer example supplies only a
syntactically valid second JSON value. Never treat it as a valid grant.

```rust
// SPDX-License-Identifier: MIT OR Apache-2.0
// SPDX-FileCopyrightText: The Spurwerk contributors

//! Raw JSON envelope checks for the synthetic inventory comparison.

#![cfg(test)]

mod authorisation;
mod binding;
mod checks;
mod fixtures;
mod flat;
mod grammar;
mod refusal;
mod surface;
mod wire;

#[test]
fn current_examples_are_single_complete_messages() {
    let bodies: [&[u8]; 4] = [
        include_bytes!("../../current/document.json"),
        include_bytes!("../../current/create.json"),
        include_bytes!("../../current/device.json"),
        include_bytes!("../../current/nonce.json"),
    ];
    let extra = fixtures::ISSUED.as_bytes();
    assert!(wire::check(extra).is_ok());
    for body in bodies {
        assert!(wire::check(body).is_ok());
        let truncated = body.trim_ascii_end().strip_suffix(b"}").expect("object");
        assert!(wire::check(truncated).is_err());
        assert!(wire::check(&[body, extra].concat()).is_err());
    }
}

#[test]
fn equivalent_names_cannot_override_a_current_field() {
    for (body, name, duplicate) in [
        (
            include_str!("../../current/create.json"),
            "context",
            r"\u0063ontext",
        ),
        (
            include_str!("../../current/device.json"),
            "inventory",
            r"\u0069nventory",
        ),
        (
            include_str!("../../current/nonce.json"),
            "error",
            r"\u0065rror",
        ),
    ] {
        let field = format!(r#""{name}":"#);
        assert_eq!(body.matches(&field).count(), 1);
        let changed = body.replace(&field, &format!(r#"{field} null, "{duplicate}":"#));
        assert!(serde_json::from_str::<serde_json::Value>(&changed).is_ok());
        assert!(wire::check(changed.as_bytes()).is_err());
    }
}
```

## Negative controls

On 23 December 2026 on Windows x86-64, the focused offline run with
[Depot at 3797f46](https://github.com/Spurwerk-HQ/Spurwerk-Depot/tree/3797f46f2db5492bde9f02fd68cdf2c34cd759e78039041ee49ca7a2c4fb227f)
passed all 103 Rust tests. Repeat the controls in a disposable copy.

- Empty and extend each service result. All 78 changes failed.
- Change one byte or empty each input file. All 22 changes failed.
- Alter the service result for each direct model comparison. All ten
  mismatches failed. Omitting each call or switching it to the wire
  project failed at assembly in all twenty cases.
- Damage each recovered receipt, change either suffix, shift the resume
  position by one byte or alter the document digest. All seven failed.
- Restore the originals and rerun. Keep the 50 MiB success and the
  one-byte excess distinct. Check both the upload and complete schemas.

# Joint offline comparison for draft.2

> **Doc type:** Living spec — isolated checks for #124. Last reviewed: 2027-01-01.

<!--
SPDX-License-Identifier: MIT OR Apache-2.0
SPDX-FileCopyrightText: The Spurwerk contributors
-->

Corrected 2027-01-01. Use the [draft.3 comparison](../0.1.0-draft.3/comparison-setup.md)
after changes to either side. It selects shared functions from this document.
The standalone draft.2 procedure for the 39 Depot cases, the decoded desktop
and headless models and the [body checks](wire-check/README.md) is archived.
This exercise covers synthetic decisions. It cannot certify two running
products, a trust path or a [release pair](delivery-checks.md#publishing-evidence-for-a-tested-pair).

## Preparation

Use the [draft.3 setup](../0.1.0-draft.3/comparison-setup.md#inputs) with
Rust 1.101.0. The draft.2 standalone procedure took `$depot` and `$outputRoot`.
Draft.3 derives its output directory. Follow the [current run instructions](../0.1.0-draft.3/comparison-setup.md#run)
for the reviewed commits. No listener, real records, credentials or hardware
are needed.

Review both local checkouts, including the Rust examples in Markdown, before
running any command. The script compiles those examples as tests.
Clean status identifies the inputs but cannot establish their provenance.
Use only trusted revisions and an empty disposable environment. Prefer
fresh, detached [worktrees](https://git-scm.com/docs/git-worktree) of the
two reviewed commits. Use each repository root. If line endings differ,
repeat in a fresh worktree instead of editing the original files. Keep
the two repositories independent. No Cargo package reads the other checkout.

The [archived preparation](comparison-setup.md) used all six blocks in
their original form. The current draft.3 procedure checks its own digest.
Review the assembled bytes before running them. Repeat the
[preparation controls](../0.1.0-draft.3/comparison-setup.md#review-changes) when
selected blocks or their order change.

```powershell
$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion -ne [version]'7.7.1') { throw 'Expected PowerShell 7.7.1' }
function Get-ReviewedHead($Root) {
    $prefix = git -C $Root rev-parse --show-prefix
    if ($LASTEXITCODE -or $prefix) { throw 'Expected a checkout root' }
    $id = git -C $Root rev-parse --verify HEAD
    if ($LASTEXITCODE -or $id -cnotmatch '^[a-f0-9]{64}\z') { throw 'Expected a SHA-256 revision' }
    $status = git -C $Root status --porcelain --untracked-files=all
    if ($LASTEXITCODE -or $status) { throw 'Use a clean checkout' }
    return $id
}

if (![IO.Path]::IsPathFullyQualified($depot) -or ![IO.Path]::IsPathFullyQualified($outputRoot)) {
    throw 'Set absolute paths'
}
$base = (Resolve-Path 'docs/spec/depot/0.1.0-draft.2').Path
$wire = Join-Path $base 'wire-check'
$spurwerk = $PWD.Path
$clientRevision = Get-ReviewedHead $spurwerk
$serviceRevision = Get-ReviewedHead $depot
$null = New-Item -ItemType Directory -Path $outputRoot
$trial = (New-Item -ItemType Directory -Path (Join-Path $outputRoot scratch)).FullName
$env:CARGO_TARGET_DIR = Join-Path $outputRoot wire
$env:RUSTFLAGS = '-D warnings'
$env:RUSTDOCFLAGS = '-D warnings'
```

## Contract inputs

Check the tracked draft and the entire tracked Depot tree before assembling
the tests and again before reporting success. This covers the OpenAPI
document, schemas, examples, validator sources, Markdown models, service
sources, build configuration and lockfiles. The check expects regular files
and the portable path characters used by both reviewed trees.
Use the Spurwerk commit as the fixture revision. Keep both checkouts
exclusive to the run. The two observations cannot detect a file changed
and restored between them.

Git for Windows 2.56.1 and PowerShell 7.7.1 were checked on 22 December
2026. Match [tree entries](https://git-scm.com/docs/git-ls-tree) to
[unfiltered blob IDs](https://git-scm.com/docs/git-hash-object) to catch
[line-ending conversion](https://git-scm.com/docs/gitattributes).
Pass absolute names via `--stdin-paths` so the nested draft directory
resolves correctly and the number of files does not exhaust the command
line. Check [untracked files](https://git-scm.com/docs/git-status) even
when hidden by local status preferences. Ignored files and the surrounding
build environment are outside this comparison.

For the [pair review](delivery-checks.md#publishing-evidence-for-a-tested-pair)
print the [SHA-256 of each file](https://learn.microsoft.com/en-us/powershell/module/microsoft.powershell.utility/get-filehash)
with its draft-relative name in tree order. A Git blob ID includes an
object header. The file digest covers only the bytes read from disk.

```powershell
function Get-VerifiedPaths($Directory, $Revision, $Tree = $Directory) {
    $entries = @(git -C $Tree ls-tree -r $Revision)
    if ($LASTEXITCODE -or !$entries.Count) { throw 'Missing input tree' }
    $blobs = [ordered]@{}
    foreach ($entry in $entries) {
        if ($entry -cnotmatch '^100644 blob ([0-9a-f]{64})\t([a-z0-9A-Z._/-]+)\z') {
            throw 'Unexpected input entry'
        }
        $blobs.Add($Matches[2], $Matches[1])
    }
    $paths = foreach ($name in $blobs.Keys) { Join-Path $Directory $name }
    $actual = @($paths | git -C $Tree hash-object --no-filters --stdin-paths)
    if ($LASTEXITCODE -or $actual.Count -ne $blobs.Count) { throw 'Incomplete input files' }
    $i = 0
    foreach ($name in $blobs.Keys) {
        if ($actual[$i] -cne $blobs[$name]) { throw "Input bytes differ for $name" }
        $i++
    }
    $blobs.Keys
}

function Get-ContractDigests($Directory, $Revision, $Tree = $Directory) {
    foreach ($name in (Get-VerifiedPaths $Directory $Revision $Tree)) {
        $path = Join-Path $Directory $name
        $hash = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash
        "$hash  $name"
    }
}

$serviceCount = @(Get-VerifiedPaths $depot $serviceRevision).Count
$inputsBefore = @(Get-ContractDigests $base $clientRevision)
```

## Assemble the models

The [temporary manifest and lock](authorisation-trial.md#manifest) use the
same authorisation source as the wire tests. Select complete Rust modules
by document and zero-based block number. An earlier block in some documents
shows only the module declaration. The package has no external dependencies.

```powershell
function Get-ExampleBlock($Document, $Language, $Number = 0) {
    $source = Get-Content -LiteralPath (Join-Path $base "$Document.md") -Raw -Encoding utf8
    $pattern = '(?ms)^\x60{3}' + $Language + '\r?\n(.*?)^\x60{3}\r?$'
    $blocks = [regex]::Matches($source, $pattern)
    if ($Number -ge $blocks.Count) { throw "Missing $Language block in $Document" }
    return $blocks[$Number].Groups[1].Value.Replace([string][char]13, '')
}

function New-ExampleModule($Document, $Module, $Number = 0) {
    $body = Get-ExampleBlock $Document rust $Number
    if (!$body.StartsWith('// SPDX-License-Identifier: MIT OR Apache-2.0', [StringComparison]::Ordinal)) {
        throw "Unexpected source in $Document"
    }
    $path = Join-Path $trial "tests/$Module.rs"
    if (Test-Path -LiteralPath $path) { throw "Duplicate module $Module" }
    [IO.File]::WriteAllText($path, $body)
}

function Add-ExampleModule($Parent, $Child, $Document, $Number = 0) {
    $folder = $Parent.Split('/')[0]
    New-ExampleModule $Document "$folder/$Child" $Number
    $relative = if ($Parent -ceq $folder) { "$folder/$Child" } else { $Child }
    $path = Join-Path $trial "tests/$Parent.rs"
    $name = $Child.Split('/')[-1]
    $lines = @('', ('#[path = "{0}.rs"]' -f $relative), "mod $name;", '')
    [IO.File]::AppendAllText($path, ($lines -join [char]10))
}

foreach ($folder in 'src','tests','tests/delivery','tests/pages','tests/record','tests/save','tests/save/upload') {
    $null = New-Item -ItemType Directory -Path (Join-Path $trial $folder)
}
[IO.File]::WriteAllText((Join-Path $trial Cargo.toml), (Get-ExampleBlock authorisation-trial toml))
[IO.File]::WriteAllText((Join-Path $trial Cargo.lock), (Get-ExampleBlock authorisation-trial toml 1))
Copy-Item -LiteralPath (Join-Path $wire 'src/authorisation.rs') -Destination (Join-Path $trial 'src/lib.rs')
foreach ($module in 'delivery','pages','receipt','record','save') {
    New-ExampleModule "$module-trial" $module
}
New-ExampleModule transport-comparison transport
New-ExampleModule lot-comparison lot
New-ExampleModule quantity-comparison quantities
Add-ExampleModule delivery history history-comparison
Add-ExampleModule pages notes note-comparison
Add-ExampleModule pages recovery page-recovery
Add-ExampleModule pages query query-comparison
Add-ExampleModule record curve curve-comparison 1
Add-ExampleModule record description record-trial 1
Add-ExampleModule save links link-comparison
Add-ExampleModule save challenge challenge-trial
Add-ExampleModule save/challenge joint challenge-comparison
Add-ExampleModule save outcome outcome-comparison
Add-ExampleModule save/outcome queue queue-comparison
Add-ExampleModule save private private-comparison
Add-ExampleModule save/outcome restored restore-comparison
Add-ExampleModule save/private end_date restore-comparison 1
Add-ExampleModule save upload upload-comparison 1
Add-ExampleModule save/upload upload/interim interim-comparison 1
New-ExampleModule interim-comparison save/upload/rejections 2
```

## Check the service observations

Each digest covers just the ordered printable ASCII bytes after the named
prefix and one space, without a line ending. Require one passing test and
a known result even if the client makes the same mistake. Keep these
snapshots tied to the [individual cases](comparison-checks.md) and
[record checks](checks.md#record-retry-comparison). On a deliberate change
review the expected decisions independently before replacing any digest.
Never regenerate expectations from the implementation alone.

Only eleven cases supply the model with synthetic input files. The others
have direct comparisons or a separate reference. Create each input once
after checking the entire set.

```powershell
function Assert-ServiceResult($Name, $sample, $Expected) {
    if ($sample -cnotmatch '^[!-~]+\z') { throw "Non-ASCII or empty $Name" }
    $bytes = [Text.Encoding]::ASCII.GetBytes($sample)
    $hash = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
    if ($hash -cne $Expected) { throw "Unexpected Depot decisions for $Name" }
}

function Read-ServiceCase($Name, $Package, $Test, $Case, $Expected, $Kind = '--test') {
    $sample = Get-DepotTrace $depot $Test $Case "$Name-v1 " @('-p',"spwk-depot-$Package") -TargetKind $Kind
    Assert-ServiceResult $Name $sample $Expected
    $observed.Add($Name, $sample)
}

function Read-ServiceResults {
    Read-ServiceCase transport tls-check spwk-depot-tls-check 'scenarios::comparison::transport_cases' '806BC53FA73C92C28AC821511B40C4532B16A00DE3DB5AD4A221041E181B7DAF' '--bin'
    Read-ServiceCase replay inventory-policy replay 'committed_edit_matrix' '74A8999AE5BEE47F8349EBC5E80FCB5E571786B3D453AB4BCE3FFFCEBCAAB3D7'
    Read-ServiceCase pages inventory-policy checkpoint 'page_matrix' 'DF33954A374C8B1EE58AB65996857B4FA10B8C95F263E2BFF99F0849E9BC6B4C'
    Read-ServiceCase stopped-pages inventory-policy checkpoint 'recovery::stopped_pages' '442A0907462572657D65FE902B2D9FA9715A40CF9929ADBBED9D6FCCF28317CB'
    Read-ServiceCase page-queries inventory-policy checkpoint 'query::page_queries' 'E91B407E52EA5732CE79D0C09E1D969F582C65D301E905124035C9A28C350F70'
    Read-ServiceCase selected-records inventory-policy selected_records 'selected_records' '72011168E0D12113D371284D2FC9F01EE73C1E0173D5C681BF42A52C1BDA32A6'
    Read-ServiceCase article-readback inventory-policy selected_records 'article_readback' '463C964BAF98D832F518335834A76B8598E1B09CC7EDA0B016842571640E4D44'
    Read-ServiceCase queue inventory-policy outcome 'full_queue_outcomes' '4074C5B02C6D179245BC409629BFA79EDC133328A023DE0BDEAC2DD9D523EE7E'
    Read-ServiceCase quantities inventory-policy quantities 'lot_remainders' '7509BF20EFD73437433F4627E7ACFC5B349910FFFF7C3B05F2FAFF8542DC88E8'
    Read-ServiceCase description inventory-policy description_edit 'all_name_and_note_triples_preserve_remote_only_values_and_reject_partial_merges' '0B227F710A5307FDF7526F9CE3B7AD13031454218AC4D44CAC35E5929DB9CABD'
    Read-ServiceCase curve equipment opening 'curve_sections' '0CD80DA8A4073634DDA22EE3350A5BB142A44DF8D2300DD321D72BB27DBEA1D4'
    Read-ServiceCase receipt-targets inventory-policy outcome 'targets::receipt_targets' '558617F86B58238EA52221E37AEEF72280CAE149991735CF908E09F0B18D5FA7'
    Read-ServiceCase creation-retry inventory-policy replay 'requests::creation_retry_matrix' 'B4332DD44C69F526754A0A549486AF0EBCAA83C33B67A2B32C7960B82F8E707D'
    Read-ServiceCase record-retry inventory-policy replay 'requests::record_retry_matrix' 'BF6ACD0EB98749A06C321D8D5513EE49E4821131CE9B1322F1E85B94362E4071'
    Read-ServiceCase price-precision purchase exchange_price 'price_precision' '069FDCF95353279CB64FE61F14995389B3357A26213CF7E635A8252C908D9AC2'
    Read-ServiceCase stock-grants inventory-policy stock 'stock_grants' 'A2EF5F06C98A0AD3129B96FC7F33C0F062AC3B152689ABAD8B5B5F657321A96B'
    Read-ServiceCase custom-grants inventory-policy custom 'comparison::custom_grants' '669A1AC535C5249EED334A3B8841E485B63A8FE17948CCABEF6FB33FA789C981'
    Read-ServiceCase restricted-basic inventory-policy custom 'definition::record_and_field_permissions_must_intersect_before_lookup' 'ADC0D817072CA388E60AAC9841D5C19A42C25994F26CA543516F38D7FF84976A'
    Read-ServiceCase restricted-custom inventory-policy custom 'definition::custom_value_authority_cannot_substitute_for_access_to_its_host_record' '6A8E0902D3AA86986E35EBB42D6EE86BFAC8F4E7FB9149608152A2C7C47B6DFD'
    Read-ServiceCase restricted-writes inventory-policy custom 'definition::generic_writes_cannot_change_location_or_definition_values' 'FF63AF985364361A69BC8EC1268443BC5FEC67735FEAA9E843E4914099B54BB1'
    Read-ServiceCase basic-fields inventory-policy basic_fields 'basic_fields' '046F9300B361F598C43257B889DDE9E91512E96753C0DE6A1599A7EBF12902F2'
    Read-ServiceCase dimension-groups inventory-policy dimensions 'authorised_name_with_optional_dimensions' '29DDB9EB0275F78B49B86C251D297B36CDB651C46414C6BE286CBF4E98A9EEE3'
    Read-ServiceCase dimension-grants inventory-policy dimensions 'each_member_and_installation_subset_is_checked_independently' '4FD69E6ECED3CD2734F0C336C3EEED664EBD5993B1DFFDECE6CF2D5C635AB9D1'
    Read-ServiceCase technical-grants inventory-policy technical 'technical_grants' '8C439B1733F146D561AFF145A31110A88964B9EBFF0651176B8BDD45A05411AC'
    Read-ServiceCase warranty-grants inventory-policy warranty 'warranty_grants' 'DFFF7C496A3CC67129D77944F3DF142928F97DFFA9BEA45CFD21DC540FCC0D2B'
    Read-ServiceCase snapshot-notes inventory-policy fields 'snapshot_notes' '783FF3EDACE1FABAA957341BCC402F6A05CA11023A62C7542262E555164EF298'
    Read-ServiceCase proof-receipts inventory-policy replay 'challenges::proof_receipts' 'D784CEE6597AF3F81F02F6749025DE4FA861AFE918315B1A1317A452FF6F3943'
    Read-ServiceCase outcome inventory-policy outcome 'outcome_matrix' 'BA9B70EB5640EB91F692684D006FAECF7649D8A5D4229BD9E6B76A5439702BFE'
    Read-ServiceCase restored-warranty inventory-policy outcome 'restored::restored_warranty' '2870032FB6D46CC02C08B23EFE6F3E46D436375F27ED795020223FD357AA2030'
    Read-ServiceCase private-reads inventory-policy fields 'private_reads' '9951122285EA9AF0A6D1A78AE1B93197DB9C823F457B41FCFC1C53578ACD18D8'
    Read-ServiceCase mixed-history inventory-policy operation_visibility 'mixed_history' 'B007ABF96982B54683E4E6537CF7DDE27FA429C71680DF69B253B74A5784798F'
    Read-ServiceCase lot inventory-policy placements 'distributed_lot' '8A46A4119084586AC8666D9426BA73FCDE0FA3FA815AB6BBA8699F321A94F0F5'
    Read-ServiceCase upload-recovery media-study upload 'upload_recovery_matrix' 'C07A750DE657F2CC78E9D9EF39F0BED6FF3D562D712B9E2287C5E35DE2030CEA'
    Read-ServiceCase upload-interim media-study upload 'interim::an_interrupted_append_reports_only_the_accepted_prefix' 'B9149C76E760A4B6CE80B8C31C67CB46BE5097AB6564924DBA557B9880EED86D'
    Read-ServiceCase document media-study upload 'document::resume_after_ten_mebibytes_only_sends_the_missing_suffix' 'A854E86FAE726A1FFF8AA3DC8C04897731B92746266D773372233B5EFAF88732'
    Read-ServiceCase receipt media-study download 'receipt_responses' 'DD9B4A6F37D807A7640AD8D46FA0F5275296E9AF1E0931192368D3FB375E1724'
    Read-ServiceCase recovery media-study download 'recovery::interrupted_reads' 'EC4991AA582620C13A4D2FA0CDA65BCF758B0E11DDE5D8FA82E58FD7D7D4B68F'
    Read-ServiceCase calendar purchase calendar 'private_record_dates' '3A069F73F52539C26CB3487CED5312C504E4EA28A86F2FB9A58B58E829B02ECC'
    Read-ServiceCase binding inventory-policy sender 'binding::grant_decisions' '7D7CDF2F24738D33A003CA6366E94E2961494AB0AAEC00C3504836858342B402'
}

$observed = @{}
Read-ServiceResults
if ($observed.Count -ne 39) { throw 'Incomplete Depot cases' }
$inputs = @{
    transport = 'transport'
    notes = 'snapshot-notes'
    challenges = 'proof-receipts'
    outcomes = 'outcome'
    private = 'private-reads'
    restored = 'restored-warranty'
    history = 'mixed-history'
    lot = 'lot'
    upload = 'upload-recovery'
    interim = 'upload-interim'
    responses = 'receipt'
}
foreach ($key in $inputs.Keys) {
    $bytes = [Text.Encoding]::ASCII.GetBytes($observed[$inputs[$key]])
    $stream = [IO.File]::Open((Join-Path $trial "$key.bin"), 'CreateNew', 'Write')
    try { $stream.Write($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }
}
```

## Compare the clients

Corrected 2026-12-23. The count omitted the comparison of the selected
record. Require ten model traces and thirteen wire test traces, including
the [calendar results](wire-check/README.md#calendar-days), to agree byte
for byte with Depot. Check [search and cursor choices](query-comparison.md) before reading a page.
Compare [the record selected for a local link](link-comparison.md)
against each installation's own pairing after reading the results.
[Read the article name](link-comparison.md#article-readback) separately.
Compare [name and note proposals](record-trial.md#stale-name-and-note-edits)
after a stale revision. See the [basic field reference](checks.md#basic-field-comparison)
and [equipment decisions](checks.md#technical-permission-comparison).
Compare [protected records](#protected-records) independently of plain field access.
Check the client responses to the [note](note-comparison.md) and
[challenge](challenge-comparison.md) inputs separately. Compare the three
[recovered receipts](receipt-trial.md#whole-file-digests-after-interruption)
with the whole-file SHA-256 values from the separate two-read test. Compare [six lost-reply decisions and 48 warranty offers](restore-comparison.md)
after a restore. The other seven input files, including the [transport cases](transport-comparison.md),
are checked by the complete model tests below. The
[dimension](checks.md#dimension-permission-comparison),
[calendar](comparison-checks.md#purchase-precision-and-warranty-dates)
and [sender](#device-controls) comparisons use the checked Depot results
and independent PowerShell references in this run.

```powershell
function Compare-ClientCase($Name, $Project, $Test, $Case) {
    $directory = if ($Project -ceq 'wire') { $wire } else { $trial }
    $actual = Get-DepotTrace $directory $Test $Case "$Name-v1 " @() $Project
    if (!$actual.Equals($observed[$Name], [StringComparison]::Ordinal)) {
        throw "Different client decisions for $Name"
    }
}

Compare-ClientCase replay model delivery committed_edit_matrix
Compare-ClientCase pages model pages page_matrix
Compare-ClientCase stopped-pages model pages 'recovery::stopped_pages'
Compare-ClientCase page-queries model pages 'query::page_queries'
Compare-ClientCase selected-records model save 'links::selected_records'
Compare-ClientCase article-readback model save 'links::article_readback'
Compare-ClientCase queue model save 'outcome::queue::full_queue_outcomes'
Compare-ClientCase quantities model quantities lot_remainders
Compare-ClientCase description model record 'description::stale_descriptions'
Compare-ClientCase curve model record 'curve::curve_sections'
Compare-ClientCase receipt-targets wire receipt_targets receipt_targets
Compare-ClientCase creation-retry wire record_retry creation_retry_matrix
Compare-ClientCase record-retry wire record_retry record_retry_matrix
Compare-ClientCase price-precision wire record_values 'price_precision::price_precision'
Compare-ClientCase calendar wire record_values 'calendar::private_record_dates'
Compare-ClientCase stock-grants wire stock_grants stock_grants
Compare-ClientCase custom-grants wire record_values 'custom_grants::custom_grants'
Compare-ClientCase restricted-basic wire record_values 'custom_grants::restricted::basic'
Compare-ClientCase restricted-custom wire record_values 'custom_grants::restricted::custom'
Compare-ClientCase restricted-writes wire record_values 'custom_grants::restricted::writes'
Compare-ClientCase basic-fields wire basic_fields basic_fields
Compare-ClientCase technical-grants wire technical technical_grants
Compare-ClientCase warranty-grants wire warranty warranty_grants

function Get-ReceiptHash([string]$Body) {
    $bytes = [Text.Encoding]::ASCII.GetBytes($Body)
    [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData($bytes))
}

function Assert-ReceiptRecovery([string]$Sample, [string]$Recovered) {
    $current = Get-ReceiptHash 'abcdef'
    $same = Get-ReceiptHash 'ABCDEF'
    $longer = Get-ReceiptHash 'ABCDEFGH'
    $expected = @(
        "abcdef:${current}:def:${current}"
        "ABCDEF:${same}:abcdef:${current}"
        "ABCDEFGH:${longer}:abcdef:${current}"
    )
    if (!$Sample.Equals(($expected -join '|'), [StringComparison]::Ordinal)) {
        throw 'Unexpected receipt versions, bodies or representation digests'
    }
    $files = $Recovered.Split('|')
    if ($files.Count -ne 3) { throw 'Missing recovered receipts' }
    $records = $Sample.Split('|')
    for ($i = 0; $i -lt $files.Count; $i++) {
        $digest = $records[$i].Split(':')[-1]
        if ($files[$i] -cnotmatch '^[a-z]{6}\z' -or (Get-ReceiptHash $files[$i]) -cne $digest) {
            throw "Wrong recovered representation at index $i"
        }
    }
}

$recovered = Get-DepotTrace $trial receipt recover_depot_receipts 'recovered-v1 ' @()
Assert-ReceiptRecovery $observed.recovery $recovered
'Checked three recovered receipts against whole-file SHA-256.'

function Get-DocumentDeclaration([string]$Sample, [string]$Suffix) {
    if ($Sample -cnotmatch '^10485760:([0-9a-f]{100}):([0-9a-f]{64})\z') {
        throw 'Unexpected document offset or encoding'
    }
    $markers = $Matches[1]
    $declared = $Matches[2]
    $prefixDigits = 2 * 10
    if ($markers -cne [Convert]::ToHexStringLower([byte[]](0..49)) -or
        $Suffix -cne ($markers.Substring($prefixDigits) * 2)) {
        throw 'Unexpected document blocks or client suffixes'
    }
    $hash = [Security.Cryptography.IncrementalHash]::CreateHash('SHA256')
    try {
        $block = [byte[]]::new(1MB)
        foreach ($marker in [Convert]::FromHexString($markers)) {
            [array]::Fill[byte]($block, $marker)
            $hash.AppendData($block)
        }
        $digest = $hash.GetHashAndReset()
    } finally {
        $hash.Dispose()
    }
    if ([Convert]::ToHexStringLower($digest) -cne $declared -or
        [Convert]::ToBase64String($digest) -cne 'LrTOREvJANcvD9Z03lqIgHCam0CJ+tXcQZESdpZLrUA=') {
        throw 'Unexpected whole document digest'
    }
    @{
        context = @{ version = '0.1.0-draft.2'; instance = 'test-site'; inventory = 'sample-ho'; generation = 'g1' }
        operation = 'op-doc'
        fileId = 'document-0050'
        category = 'document'
        mediaType = 'application/pdf'
        size = 50MB
        sha256 = $declared
    } | ConvertTo-Json -Compress -Depth 6
}

$suffix = Get-DepotTrace $trial save 'upload::document_suffix' 'suffix-v1 ' @()
$maximumDocument = Get-DocumentDeclaration $observed.document $suffix
'Checked the 50 MiB document and both 40-piece suffixes.'

$reviews = Get-DepotTrace $trial pages 'notes::snapshot_notes' 'note-review-v1 ' @()
$current = 'CXKXKKKKSXXK' + ('K' * 36)
$reference = ($current + ('D' * 48) + ('G' * 48) + ('R' * 96)) * 2
if ($reviews -cne $reference) { throw 'Snapshot note decisions' }
$proofs = Get-DepotTrace $trial save 'challenge::joint::proof_receipts' 'challenges-v1 ' @()
$live = '12SS12SS1RSSRSSS' * 2
$closed = 'RSSS' * 8
if ($proofs -cne (($live + $closed + $live + ($closed * 3)) * 2)) { throw 'Challenge decisions' }
```

## Protected records

The [field matrix](fields.md) requires both parties to hold the additional
record grant. The [client checks](wire-check/tests/record_values/custom_grants/restricted.rs)
use the same rule for desktop and headless. Compare with the
[Depot decisions](https://github.com/Spurwerk-HQ/Spurwerk-Depot/blob/a8f3fbe58c090d7e3a52c3f8b87a195308e8f799dc5a7ee80b0e004966144cb6/docs/i0-trust.md#restricted-record-descriptions)
using these independent expectations. Read each row in location then
definition order. For reads vary member rights in the outer loop and
installation rights in the inner loop.

| Result | Cases in order | Expected decisions |
|---|---|---|
| `restricted-basic` | Name then cleared notes on each record. For each party select neither grant, record only, field only or both. | Fifteen denials then one allow, four times. |
| `restricted-custom` | Read a text value with its own definition. For each party start with all three grants, then omit only the host record, value definition or value grant. | One allow then fifteen denials, twice. |
| `restricted-writes` | Create, replace and clear the custom value with full field rights. Repeat on an authorised individual object after the two protected kinds. | Six denials then three allows. |

Encode an allow as `A` and a denial as `D`. Check the ordered results even
when counts agree. The codes describe synthetic access decisions for an
already scoped request. They never convey a record, a credential or a
grant to a running client.

## Check completeness

Expect 78 model and 96 wire tests. Check the counts for each test executable
in Cargo order, including the final empty doctest run. Review any change in
test discovery. Standalone comparisons rerun some cases and do not increase
these totals. Record both revisions only if both checkouts stay clean and
unchanged.

```powershell
function Assert-SuiteTotals($Project, $Log, $Expected) {
    $totals = foreach ($line in $Log) {
        if ($line -cnotmatch '^test result:') { continue }
        if ($line -cnotmatch '^test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;') {
            throw "Incomplete run in $Project"
        }
        [int]$Matches[1]
    }
    if (($totals -join ',') -cne $Expected) { throw "Unexpected test counts for $Project" }
    "$Project passed $($totals -join ',')"
}

function Test-LocalPackage($Directory, $Project, $Expected) {
    Push-Location -LiteralPath $Directory
    try {
        $target = Join-Path $outputRoot $Project
        cargo +1.101.0 fmt --check
        if ($LASTEXITCODE) { throw "Formatting $Project" }
        $log = cargo +1.101.0 test --locked --offline --target-dir $target -- --test-threads=1
        if ($LASTEXITCODE) { throw "Tests $Project" }
        Assert-SuiteTotals $Project $log $Expected
        cargo +1.101.0 clippy --locked --offline --target-dir $target --all-targets -- -D warnings
        if ($LASTEXITCODE) { throw "Clippy $Project" }
        cargo +1.101.0 doc --locked --offline --target-dir $target --no-deps
        if ($LASTEXITCODE) { throw "Rustdoc $Project" }
        if ($Project -ceq 'wire') {
            cargo +1.101.0 deny --locked --offline check
            if ($LASTEXITCODE) { throw 'Dependency policy' }
        }
    } finally { Pop-Location }
}
Test-LocalPackage $trial model '6,8,3,7,1,4,8,38,3,0'
Test-LocalPackage $wire wire '37,3,2,6,2,10,26,2,3,3,2,0'
Assert-DepotExamples $base -MaximumDocument $maximumDocument
Assert-DepotDimensions $base $observed['dimension-groups'] $observed['dimension-grants']
Assert-DepotProblems $base
$stockBodies = Get-DepotTrace $wire stock_grants stock_examples 'stock-examples-v1 ' @() wire
Assert-DepotStockActions $base $stockBodies
function Assert-DepotReport($Name, $Expected, $Actual) {
    if ($Actual.Count -ne $Expected.Count -or
        (Compare-Object $Expected $Actual -CaseSensitive)) { throw "Incomplete $Name checks" }
    $Actual
}
Assert-DepotReport matrix @('Checked 110 M2, 200 M6 and 310 M9 synthetic rows in both orders.') @(Test-DepotMatrices)
$recordReport = @(Test-DepotRecords $observed.calendar)
$expectedRecords = @(
    'Passed eleven positive and thirty-six negative semantic cases.'
    'Checked 103 typed custom messages including 32 values on the final record.'
    'Checked 24 record messages including the final item on a full page.'
    'Checked 26 lot messages including the final item on a full page.'
    'Checked 152 purchase messages including all 32 service costs.'
    'Both traces passed 16 ordered characters for warranty.'
    'Checked 51 complete messages for custom values and definition metadata.'
)
Assert-DepotReport record $expectedRecords $recordReport
$deviceReport = @(Test-DepotDevices $observed.binding)
$expectedReport = @(
    'Checked 95 device samples and 855 schema combinations with 56 matches.'
    'Peak 100, pending 11900, expired 100.'
    'Admission responses passed'
    'Both traces passed 480 ordered characters for sender binding.'
    foreach ($client in 'spurwerk-desktop', 'spurwerk-headless') {
        "$client polling passed"
        "$client grant checks passed"
        "$client sender binding decision cases passed"
        "$client admission passed"
    }
)
Assert-DepotReport device $expectedReport $deviceReport
if ((Get-ReviewedHead $spurwerk) -cne $clientRevision -or
    (Get-ReviewedHead $depot) -cne $serviceRevision) { throw 'Checkout changed' }
if (@(Get-VerifiedPaths $depot $serviceRevision).Count -ne $serviceCount) {
    throw 'Depot input count changed'
}
$inputsAfter = @(Get-ContractDigests $base $clientRevision)
if (!([string]::Equals(($inputsBefore -join [char]10), ($inputsAfter -join [char]10),
                       [StringComparison]::Ordinal))) { throw 'Contract inputs changed' }
"Checked $serviceCount tracked Depot files before and after the run."
$inputsAfter
"Spurwerk $clientRevision and Depot $serviceRevision passed the isolated comparison."
```

## Version pair controls

Require the [three milestone matrices](delivery-checks.md#offline-completeness-check)
in both orders. Drop each platform and each build separately. Also drop
one result, add a duplicate and replace the last result with a duplicate
without changing the row count. Check that the two console cases require
headless results and that earlier evidence never qualifies for M9.
Keep these synthetic rows separate from actual platform observations.

On 22 December 2026 on Windows x86-64 an independent sample listed
the cases first and then varied build, operating system and CPU. Include
the two console cases only on headless, omit macOS on x86-64 and combine
both earlier sets under M9. All three complete sets passed. Removing each
row separately led to 620 refusals, one for each required observation.

## Record controls

Corrected 2026-12-22. The 304 role checks passed with five altered
examples. In a disposable copy increase the wagon section width by
0.001 mm and use those dimensions in an object creation, an edit and
a page after an archived item. Remove the initial quantity when changing
the lot creation to an object. In the private read set the warranty end
before the start. Each change must now fail independently. Restore the
examples and check the nine applicable bodies again.

Require the [inventory selection and identity checks](wire-check/README.md#inventory-selection-and-record-identity)
for context-bearing messages and the complete read page before interpreting
the results of the [576 creation cases](checks.md#creation-retry-comparison)
and the [288 edit and stock retry cases](checks.md#record-retry-comparison).
Require all 47 boundary cases, [24 date and section messages, 26 lot
messages and 152 purchase messages](record-checks.md#complete-messages).
Run the [dimension checks](checks.md#dimension-permission-comparison)
on the same schema with both Depot results.
Compare six purchase projections and all 16 warranty periods with Depot.
Require the 51 [custom field cases](custom-checks.md#full-message-check)
and all 103 [typed messages](record-checks.md#typed-custom-values).
Check the [9,216 permission decisions](custom-checks.md#permission-comparison)
separately. The examples do not merge partial edits with stored data.

## Device controls

Check [each device form](authorisation-checks.md#forms-and-endpoints) after
the raw reply tests. In a separate temporary directory, change each of
the six top-level references to another valid target. Remove each of the
19 mandatory properties from its required list in turn. Allow extra
properties on each of the seven leaf definitions. Duplicate the renewal
branch in place of polling and allow an unknown error. All 34 altered
schemas must fail the device check. Run the unchanged copy again.

Require the response headers, all 600 delay values and both clients'
admission, polling, rotation and sender results. Check that the run
reaches 100 active attempts, 11,900 pending responses and 100 expiries.
Compare all 480 positions across two pairings with the Depot result
already checked in this run. Require the same empty revocation response
for a valid proof even on a miss. Reuse fails before lookup. An incomplete
report fails the comparison.
The cases use synthetic identifiers after simulated proof verification.

## Exchange controls

Corrected 2026-12-22. A local copy of `3e7d962` passed the joint run
with `create.json` and `problem.json` exchanged. Both bodies were valid
JSON. Only the separate role check detected the swap. The joint run
requires the same 38 exchange verdicts and 304 role checks after the
raw body tests and before reporting a successful pair. Also require
three matches across the 48 problem combinations and rejection of all
eight altered upload digests under both the exchange and upload rules.
Require 44 matches in the 140 [record and page field checks](checks.md#offline-validator).
An item cannot carry or clear another kind's placement or definition fields.

Repeat the swap in a disposable copy. The role check must fail. Also
check that replacing a negative fixture with a valid creation, breaking
its JSON syntax or adding an extra example each stops the check.
All four controls failed as expected in PowerShell 7.7.1. Keep the
[OpenAPI schema check](checks.md#offline-validator) separate because
it requires a local copy of the external schema.

## Digest controls

Corrected 2026-12-22. The status check accepted a clean
[Depot checkout](https://github.com/Spurwerk-HQ/Spurwerk-Depot/tree/2e2468ba8e9a5ce83ef17775157a539c189fe0a448ab249df7f29b1852c6234e)
with one CRLF line ending in each of `crates/fitment/src/lib.rs`,
`crates/label-check/Cargo.toml` and `crates/label-check/src/print.css`.
All three matched after normalisation. The byte check rejected this copy.
In a fresh detached checkout all 489 tracked files matched. A previous
successful run alone cannot establish byte identity for the service.

Repeat with a disposable copy of the tracked Depot files. Give
`Get-VerifiedPaths` the copy's absolute directory, the reviewed revision
and the original checkout as its third argument. Alter only one line
ending and require refusal, then repeat with an omitted file. Confirm
that passing a subdirectory as the checkout root also stops the run.

On 22 December 2026 the input check matched all 94 file digests against
a separate byte-array calculation on Windows x86-64. Copies under a
different parent produced the same ordered rows. Appending a space to
each file in turn stopped the check in all 94 cases. Converting
`openapi.json` to CRLF, swapping `create.json` with `problem.json`
and omitting `openapi.json` also stopped it. Repeat in a temporary
copy by passing its absolute path as `$Directory` and the original draft
directory as the third argument to `Get-ContractDigests`.

## Evidence

On 22 December 2026 Windows x86-64 passed the joint run with Spurwerk
`86b8d4a` and [Depot `b85c4fd`](https://github.com/Spurwerk-HQ/Spurwerk-Depot/tree/b85c4fd2d1c6541ec3226c188f63edfed473bb45ea15c3cb04a70e11800007fa).
The model and body suites passed separately, including formatting,
Clippy and rustdoc. The locked wire package also passed dependency checks.
The [offline validator](checks.md#offline-validator) checked 38 messages
and 304 message and role combinations. The individual reference checks
included 47 semantic cases and 480 sender decisions.

The initial controls changed each of the 16,347 observed positions individually.
For each of the 21 results they also removed one character, appended one
character and appended a non-ASCII character. All 16,410 alterations failed. The runner also rejected
a client mismatch, a nonexistent test, a reused directory and five incorrect
test summaries covering absence, duplication, failure, ignored and filtered
tests. Repeat these controls when the comparison changes.

## Transport controls on 22 December 2026

The [transport comparison](transport-comparison.md) adds one service
result, covering all twelve cases in 84 bytes. With
[Depot d1562fb](https://github.com/Spurwerk-HQ/Spurwerk-Depot/tree/d1562fb51dca151751dfe74b74b936b10c8ee0bc11abe0f5b799d8768dcf6150),
the 22 results covered 16,431 positions. On Windows x86-64 all 16,497
single changes, truncations and extensions failed as expected. The
runner also refused a mismatched client result, an absent binary test,
a reused directory and the five invalid summaries. The three new model
tests require no operating-system trust or network access.

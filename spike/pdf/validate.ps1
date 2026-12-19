<#
.SYNOPSIS
Checks every PDF in out/ with veraPDF against its PDF/A-4 profile, PDF/UA-2 and both WTPDF 1.0
levels.

.DESCRIPTION
Runs the pinned image verapdf/cli:v1.30.4 once per file and profile, keeps veraPDF's XML report in
results/<file>/<flavour>.xml and writes results/summary.txt with each verdict and the failed rules.
The PDF/A flavour comes from the file name: a name ending in -a4f or -a4e takes 4f or 4e, any
other 4.
#>
param(
    [string[]]$Accessibility = @('ua2', 'wt1a', 'wt1r'),
    [string]$Image = 'verapdf/cli:v1.30.4'
)

$ErrorActionPreference = 'Stop'
$out = Join-Path $PSScriptRoot 'out'
$results = Join-Path $PSScriptRoot 'results'
$summary = [System.Collections.Generic.List[string]]::new()
$summary.Add("veraPDF image: $Image")

foreach ($pdf in Get-ChildItem $out -Filter '*.pdf' | Sort-Object Name) {
    $dir = Join-Path $results $pdf.BaseName
    New-Item -ItemType Directory -Force $dir | Out-Null
    $summary.Add('')
    $summary.Add("$($pdf.Name) ($($pdf.Length) bytes)")
    $archival = switch -Regex ($pdf.BaseName) { '-a4f$' { '4f' } '-a4e$' { '4e' } default { '4' } }
    foreach ($flavour in @($archival) + $Accessibility) {
        $report = Join-Path $dir "$flavour.xml"
        docker run --rm -v "${out}:/data:ro" $Image --flavour $flavour --format xml "/data/$($pdf.Name)" |
            Set-Content -Encoding utf8 $report
        [xml]$xml = Get-Content -Raw $report
        $job = $xml.report.jobs.job
        $result = $job.validationReport
        if ($null -eq $result) {
            $summary.Add("  ${flavour}: no validation report ($($job.taskException.exceptionMessage))")
            continue
        }
        $verdict = if ($result.isCompliant -eq 'true') { 'PASS' } else { 'FAIL' }
        $details = $result.details
        $summary.Add("  ${flavour}: $verdict ($($result.profileName); rules passed $($details.passedRules), failed $($details.failedRules); checks passed $($details.passedChecks), failed $($details.failedChecks))")
        foreach ($rule in @($result.details.rule)) {
            if ($null -eq $rule) { continue }
            $summary.Add("    $($rule.specification) $($rule.clause)-$($rule.testNumber) ($($rule.failedChecks)x): $($rule.description)")
        }
    }
}

$summary | Set-Content -Encoding utf8 (Join-Path $results 'summary.txt')
$summary

# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Creates the power scheme of the reference profile: a copy of High performance with processor boost off.

.DESCRIPTION
Duplicates the High performance scheme (alias SCHEME_MIN), names the copy and sets the processor
performance boost mode (PERFBOOSTMODE) to 0, Disabled, on mains and on battery. The scheme is
created once and activated only while a measurement runs (run-reference.ps1). Does nothing if a
scheme of that name exists.

.PARAMETER Name
Name of the new power scheme.
#>
param(
    [string] $Name = 'Spurwerk reference profile'
)

$ErrorActionPreference = 'Stop'
$guidPattern = '[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}'

$existing = powercfg /list | Where-Object { $_ -match "($guidPattern)\s+\($([regex]::Escape($Name))\)" }
if ($existing) {
    "Power scheme '$Name' exists: $($Matches[1])"
    return
}

$copy = powercfg /duplicatescheme SCHEME_MIN
if ($copy -notmatch "($guidPattern)") {
    throw "powercfg /duplicatescheme returned no GUID: $copy"
}
$guid = $Matches[1]
powercfg /changename $guid $Name 'High performance without processor boost, for measurements in the Spurwerk reference profile'
powercfg /setacvalueindex $guid SUB_PROCESSOR PERFBOOSTMODE 0
powercfg /setdcvalueindex $guid SUB_PROCESSOR PERFBOOSTMODE 0
"Created power scheme '$Name': $guid"
powercfg /qh $guid SUB_PROCESSOR PERFBOOSTMODE | Select-String 'PERFBOOSTMODE|0x'

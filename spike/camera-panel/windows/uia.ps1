# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Logs what a window of the camera-panel prototype exposes through UI Automation.

.PARAMETER Title
Title of the window to watch.

.PARAMETER Out
Path prefix of the output files.

.PARAMETER Seconds
How long to watch the window.

.PARAMETER DumpAt
Seconds after the start at which the tree is dumped.
#>
param(
    [string]$Title = 'Spurwerk prototype: camera panel',
    [string]$Out = 'uia',
    [int]$Seconds = 20,
    [double[]]$DumpAt = @(4)
)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$refs = @('UIAutomationClient', 'UIAutomationTypes', 'WindowsBase') | ForEach-Object {
    [System.Reflection.Assembly]::Load($_).Location
}
Add-Type -TypeDefinition (Get-Content -Raw -Path (Join-Path $PSScriptRoot 'UiaSpike.cs')) -ReferencedAssemblies $refs
[UiaSpike]::Watch($Title, $Seconds, "$Out-events.txt", $DumpAt, $Out)

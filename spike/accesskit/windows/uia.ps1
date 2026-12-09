# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Logs what the AccessKit spike window exposes through UI Automation.

.DESCRIPTION
Waits for the window "Spurwerk spike: AccessKit", logs its focus, live-region and notification
events to <Out>-events.txt and writes a tree dump to <Out>-tree-<n>.txt at each time in DumpAt.

.PARAMETER Out
Path prefix of the output files.

.PARAMETER Seconds
How long to watch the window.

.PARAMETER DumpAt
Seconds after the start at which the tree is dumped.
#>
param(
    [string]$Out = 'uia',
    [int]$Seconds = 60,
    [double[]]$DumpAt = @(3)
)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$refs = @('UIAutomationClient', 'UIAutomationTypes', 'WindowsBase') | ForEach-Object {
    [System.Reflection.Assembly]::Load($_).Location
}
Add-Type -TypeDefinition (Get-Content -Raw -Path (Join-Path $PSScriptRoot 'UiaSpike.cs')) -ReferencedAssemblies $refs
[UiaSpike]::Watch('Spurwerk spike: AccessKit', $Seconds, "$Out-events.txt", $DumpAt, $Out)

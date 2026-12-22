# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Checks what floating windows of the docking spike expose through UI Automation, without keys.

.DESCRIPTION
Starts the spike with two floats, follows how each window is shown, dumps the tree of every
window, moves the focus into each window and presses its "Announce" button through UI Automation,
logging focus and live-region events. The spike is closed at the end.

.PARAMETER Exe
The spike's executable.

.PARAMETER Out
Folder of the output files.
#>
param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$Out
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$refs = @('UIAutomationClient', 'UIAutomationTypes', 'WindowsBase') | ForEach-Object {
    [System.Reflection.Assembly]::Load($_).Location
}
Add-Type -TypeDefinition (Get-Content -Raw (Join-Path $PSScriptRoot 'UiaSpike.cs')) -ReferencedAssemblies $refs
Add-Type -TypeDefinition (Get-Content -Raw (Join-Path $PSScriptRoot 'FloatCheck.cs'))
New-Item -ItemType Directory -Force $Out | Out-Null
$Out = (Resolve-Path $Out).Path
Remove-Item "$Out\*" -Include *.txt, *.log, *.json -ErrorAction Ignore

$spike = Start-Process $Exe -PassThru -WorkingDirectory $Out -ArgumentList @(
    '--crate', 'tiles', '--fresh', '--layout', 'layout.json', '--log', 'events.log',
    '--float', 'Inspector,Throttle')
try {
    [FloatCheck]::Watch($spike.Id, 6) | Set-Content "$Out\windows.txt"

    $automation = [System.Windows.Automation.AutomationElement]
    $byPid = [System.Windows.Automation.PropertyCondition]::new($automation::ProcessIdProperty, $spike.Id)
    $windows = @($automation::RootElement.FindAll('Children', $byPid) |
            Where-Object { $_.Current.Name -match 'ocking spike' })
    $events = [UiaSpike]::Record($spike.Id, $windows)
    $button = [System.Windows.Automation.PropertyCondition]::new($automation::NameProperty, 'Announce')
    $index = 0
    foreach ($window in $windows) {
        $name = $window.Current.Name
        "== $name" | Add-Content "$Out\tree.txt"
        [UiaSpike]::Dump($window) | Add-Content "$Out\tree.txt"
        $target = $window.FindFirst('Descendants', $button)
        if (-not $target) {
            $events.Add("step: no Announce button in `"$name`"")
            continue
        }
        $index++
        $events.Add("step: focus and invoke Announce in `"$name`"")
        $target.SetFocus()
        Start-Sleep -Milliseconds 700
        $target.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
        Start-Sleep -Milliseconds 900
    }
    "windows $($windows.Count), with Announce button $index" | Set-Content "$Out\summary.txt"
    $events.Lines | Set-Content "$Out\uia-events.txt"
    [System.Windows.Automation.Automation]::RemoveAllEventHandlers()
}
finally {
    if (-not $spike.HasExited) { $spike.CloseMainWindow() | Out-Null; if (-not $spike.WaitForExit(4000)) { $spike.Kill() } }
}
Get-Content "$Out\summary.txt", "$Out\windows.txt", "$Out\uia-events.txt"

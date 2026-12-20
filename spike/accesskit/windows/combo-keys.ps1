# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Opens, moves through and closes the inspector's drop-down list by keyboard and prints the spike log.

.DESCRIPTION
Starts the spike with the focus on the inspector's drop-down list, then sends with SendKeys, 1.2 s
apart and only to the spike window: F2 (a key the spike ignores, so that the window has the
keyboard), Space, Down, Down, Up, Escape, Alt+Down, Down, Enter, Enter, Escape. No screen reader
runs; the spike log shows where the focus went and what was chosen.

.PARAMETER Exe
The built spike.

.PARAMETER Out
Folder for the spike log.

.PARAMETER SpikeArgs
Further spike options, such as --combo-list ui-kit --combo-open-focus choice.
#>
param(
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $Out,
    [string[]] $SpikeArgs = @()
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
$title = 'Spurwerk spike: AccessKit'
New-Item -ItemType Directory -Force $Out | Out-Null
$log = Join-Path $Out 'spike-log.txt'
$all = @('--step-ms', '3000', '--focus', 'insp.article', '--log', $log) + $SpikeArgs
$p = Start-Process $Exe -PassThru -WorkingDirectory $Out -ArgumentList $all
Start-Sleep -Seconds 5
$shell = New-Object -ComObject WScript.Shell
[void]$shell.AppActivate($title)
Start-Sleep -Milliseconds 2000
$keys = @('{F2}', ' ', '{DOWN}', '{DOWN}', '{UP}', '{ESC}', '%{DOWN}', '{DOWN}', '{ENTER}', '{ENTER}', '{ESC}')
foreach ($k in $keys) {
    [void]$shell.AppActivate($title)
    [System.Windows.Forms.SendKeys]::SendWait($k)
    Start-Sleep -Milliseconds 1200
}
Start-Sleep -Seconds 1
Stop-Process -Id $p.Id
Get-Content $log

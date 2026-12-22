# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Starts the spike with two floating windows for a check with a screen reader.

.PARAMETER Reader
Name of the screen reader, used for the results folder.

.PARAMETER StopLive
Which windows announce the emergency stop: all or focused.
#>
param(
    [Parameter(Mandatory)][ValidateSet('nvda', 'narrator')][string]$Reader,
    [ValidateSet('all', 'focused')][string]$StopLive = 'all'
)
$root = 'D:\Coding\Agents\Temp\claude\egui-8810'
$out = "$root\reader-$Reader-$StopLive"
New-Item -ItemType Directory -Force $out | Out-Null
Start-Process "$root\target-pr\release\spwk-spike-docking.exe" -WorkingDirectory $out -ArgumentList @(
    '--crate', 'tiles', '--fresh', '--layout', 'layout.json', '--log', 'events.log',
    '--float', 'Inspector,Throttle', '--stop-live', $StopLive)

# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Runs the spike's Shift+Escape probe with NVDA logging speech and sends each scenario's keys.

.DESCRIPTION
Restarts NVDA with its input/output log, starts the spike with --probe, waits for each
"probe ready" line in the spike log and sends that scenario's keys with SendKeys, but only while
the spike window is in the foreground. Restarts NVDA normally at the end.

.PARAMETER Out
Folder for the spike log, the NVDA log and the list of keys sent.

.PARAMETER Exe
The built spike.

.PARAMETER Nvda
nvda.exe of an NVDA installation or portable copy.
#>
param(
    [Parameter(Mandatory)] [string] $Out,
    [Parameter(Mandatory)] [string] $Exe,
    [Parameter(Mandatory)] [string] $Nvda,
    [int] $TimeoutSeconds = 150
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms
Add-Type -Namespace Probe -Name Win -MemberDefinition @'
[DllImport("user32.dll")] public static extern System.IntPtr GetForegroundWindow();
[DllImport("user32.dll", CharSet = CharSet.Unicode)]
public static extern int GetWindowText(System.IntPtr hWnd, System.Text.StringBuilder text, int count);
'@

$title = 'Spurwerk spike: AccessKit'
New-Item -ItemType Directory -Force $Out | Out-Null
$log = Join-Path $Out 'spike-log.txt'
$sent = Join-Path $Out 'keys-sent.txt'

function Get-ForegroundTitle {
    $sb = [System.Text.StringBuilder]::new(256)
    [void][Probe.Win]::GetWindowText([Probe.Win]::GetForegroundWindow(), $sb, 256)
    $sb.ToString()
}

Start-Process $Nvda -ArgumentList '-r', '-l', '12', '-f', (Join-Path $Out 'nvda.log')
Start-Sleep -Seconds 6
$spike = Start-Process $Exe -PassThru -WorkingDirectory $Out -ArgumentList '--probe', '--step-ms', '4000', '--stable-live-ids', '--log', $log
Start-Sleep -Seconds 2
$shell = New-Object -ComObject WScript.Shell
[void]$shell.AppActivate($title)

$done = @{}
$deadline = (Get-Date).AddSeconds($TimeoutSeconds)
while ((Get-Date) -lt $deadline) {
    Start-Sleep -Milliseconds 200
    if (-not (Test-Path $log)) { continue }
    $lines = Get-Content $log
    if ($lines -match 'probe finished') { break }
    foreach ($l in $lines) {
        if ($l -notmatch 'probe ready (\d+): ([^;]+); keys ([^;]+);') { continue }
        $n = $Matches[1]; $name = $Matches[2]; $keys = $Matches[3]
        if ($done.ContainsKey($n)) { continue }
        $done[$n] = $true
        if ((Get-ForegroundTitle) -ne $title) {
            [void]$shell.AppActivate($title)
            Start-Sleep -Milliseconds 400
        }
        $fg = Get-ForegroundTitle
        if ($fg -ne $title) {
            Add-Content $sent "$n ${name}: skipped, foreground is another window"
            continue
        }
        [System.Windows.Forms.SendKeys]::SendWait($keys)
        Add-Content $sent "$n ${name}: sent $keys at $(Get-Date -Format HH:mm:ss.fff)"
    }
}

Start-Sleep -Seconds 2
Stop-Process -Id $spike.Id -ErrorAction SilentlyContinue
Start-Process $Nvda -ArgumentList '-r'

# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Helpers that split the machine's processor load into the spike's own and foreign load.

.DESCRIPTION
Dot-source this file. Own load is the spike (the measured view and its MJPEG server), Docker's
WSL VM with MediaMTX and the FFmpeg publishers, Docker Desktop, the WMI provider that answers the
harness's counter queries, the desktop window manager that composes the spike's window, and the
harness's own PowerShell process. Everything else is foreign.
The WSL VM's threads are not limited to the mask, so own load is counted per process, not per
logical processor.
#>

$script:OwnNames = @(
    'spwk-spike-camera', 'vmmem', 'vmmemWSL', 'VmmemWSL', 'wslhost', 'wslservice', 'wsl', 'wslrelay',
    'com.docker.backend', 'com.docker.build', 'com.docker.sailor', 'com.docker.dev-envs', 'docker',
    'Docker Desktop', 'WmiPrvSE', 'dwm', 'Idle'
)

<# .SYNOPSIS Returns a table of process id to name and processor seconds. #>
function Get-ProcessTimes {
    $t = @{}
    foreach ($p in Get-Process) {
        try { $t[$p.Id] = @($p.ProcessName, $p.TotalProcessorTime.TotalSeconds) } catch { $t[$p.Id] = $null }
    }
    $t
}

<#
.SYNOPSIS Splits the processor time between two snapshots into own and foreign logical processors.
.PARAMETER HarnessPid
The harness's PowerShell process, counted as own.
#>
function Measure-Split($first, $second, [double] $seconds, [int] $HarnessPid) {
    $own = 0.0; $foreign = 0.0
    $top = @{}
    foreach ($id in $second.Keys) {
        $b = $second[$id]; $a = $first[$id]
        if ($null -eq $a -or $null -eq $b) { continue }
        $lp = ($b[1] - $a[1]) / $seconds
        if ($lp -le 0) { continue }
        if ($script:OwnNames -contains $b[0] -or $id -eq $HarnessPid) {
            $own += $lp
        } else {
            $foreign += $lp
            $top["$($b[0]) ($id)"] = $lp
        }
    }
    $names = $top.GetEnumerator() | Sort-Object Value -Descending | Select-Object -First 3 |
        ForEach-Object { '{0} {1:N2}' -f $_.Key, $_.Value }
    [pscustomobject]@{ own = $own; foreign = $foreign; top = ($names -join ', '); largest = [double]($top.Values | Measure-Object -Maximum).Maximum }
}

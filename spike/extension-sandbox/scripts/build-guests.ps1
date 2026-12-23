# SPDX-License-Identifier: GPL-3.0-or-later
# SPDX-FileCopyrightText: The Spurwerk contributors

<#
.SYNOPSIS
Builds the spike's components into components\.

.PARAMETER ComponentizePy
Path of componentize-py 0.26.0; without it the CPython components are left out.
#>
param([string] $ComponentizePy)

$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Join-Path $PSScriptRoot '..')
New-Item -ItemType Directory -Force components | Out-Null
$out = 'target\wasm32-unknown-unknown\guest'
cargo build --locked --release -p componentise
foreach ($version in '1_0', '1_1') {
    $features = if ($version -eq '1_1') { @('--features', 'v1_1') } else { @() }
    cargo build --locked --profile guest -p rust-ext --target wasm32-unknown-unknown @features
    .\target\release\componentise.exe "$out\rust_ext.wasm" "components\ext-$version.wasm"
}
$env:RUSTFLAGS = '-C link-arg=--import-memory -C link-arg=--no-entry -C link-arg=-zstack-size=0'
cargo build --locked --profile guest -p wasi-stub --target wasm32-unknown-unknown --target-dir target\wasi-stub
$env:RUSTFLAGS = $null
$stub = 'target\wasi-stub\wasm32-unknown-unknown\guest\wasi_stub.wasm'
cargo build --locked --profile guest -p monty-script --target wasm32-wasip1
.\target\release\componentise.exe target\wasm32-wasip1\guest\monty_script.wasm components\monty.wasm $stub
if ($ComponentizePy) {
    & $ComponentizePy -d wit\script -w script componentize --stub-wasi -p guests\cpython-script -o components\cpython.wasm runner
    & $ComponentizePy -d wit\script -w script componentize -p guests\cpython-script -o components\cpython-wasi.wasm runner
}
Get-ChildItem components | ForEach-Object { '{0,-20} {1,12:N0} bytes' -f $_.Name, $_.Length }

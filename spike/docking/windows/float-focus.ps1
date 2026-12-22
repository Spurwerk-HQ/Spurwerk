param($exe,$out)
Add-Type -TypeDefinition (Get-Content -Raw (Join-Path $PSScriptRoot 'FloatCheck.cs'))
New-Item -ItemType Directory -Force $out | Out-Null
$s=Start-Process $exe -PassThru -WorkingDirectory $out -ArgumentList '--crate','tiles','--fresh','--layout','layout.json','--log','events.log','--float','Inspector,Throttle'
try { [FloatCheck]::Watch($s.Id,4) | Where-Object { $_ -match 'foreground|hidden' -or ($_ -match 'visible' -and $_ -match 'Inspector|Throttle') } } finally { if(-not $s.HasExited){ $s.Kill() } }

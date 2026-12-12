$ErrorActionPreference = 'Stop'
$src = 'A:\Project\openfo3-re\tools\diff-harness-p10c'
$dst = 'A:\Project\openfo3-re\tools\diff-harness-p12anim'
if (Test-Path $dst) { Write-Host "EXISTS: $dst"; exit 2 }
Copy-Item -Recurse $src $dst
if (Test-Path "$dst\target") { Remove-Item -Recurse -Force "$dst\target" }
if (Test-Path "$dst\Cargo.lock") { Remove-Item -Force "$dst\Cargo.lock" }
$toml = Get-Content "$dst\Cargo.toml" -Raw
$toml = $toml.Replace('openfo3-p10c', 'openfo3-p12-anim')
Set-Content "$dst\Cargo.toml" $toml -Encoding ASCII
Write-Host 'HARNESS-READY'
Get-Content "$dst\Cargo.toml"
(Get-Content "$dst\src\main.rs" | Measure-Object -Line).Lines

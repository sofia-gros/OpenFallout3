$ErrorActionPreference = 'Continue'
$repo = 'A:\Project\openfo3-snap-20261206'
$log = 'A:\tmp\snap-build.log'
$utf8 = New-Object System.Text.UTF8Encoding($false)
$ct = Join-Path $repo 'Cargo.toml'
[System.IO.File]::AppendAllText($ct, "`r`n[profile.release.package.fo3_gamebryo_core]`r`nopt-level = 2`r`n", $utf8)
Set-Location $repo
& git add -A
& git commit -q -m 'SNAP build config: fo3_gamebryo_core opt-level 2 in release (rustc AV at opt-level 3 on consolidated crate) (draft-state, unverified)'
$cargo = 'C:\Users\metal\.cargo\bin\cargo.exe'
$env:CARGO_TARGET_DIR = 'A:\Project\openfo3-snap-20261206\target'
Remove-Item Env:CARGO_PROFILE_RELEASE_CODEGEN_UNITS -ErrorAction SilentlyContinue
function Log($m) { Add-Content -Path $log -Value $m -Encoding ASCII }
& $cargo build --release -p fo3_viewer 2>&1 | Out-File -FilePath 'A:\tmp\snap-build-release5.log' -Encoding utf8
Log ('release build opt2 exit=' + $LASTEXITCODE)
Log ('A free bytes=' + (Get-PSDrive A).Free)

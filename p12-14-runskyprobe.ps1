$ErrorActionPreference = 'Continue'
Set-Location 'A:\Project\openfo3-p12-surface'
$log = 'A:\Project\openfo3-re\staging\p12-14-skyprobe.log'
& 'C:\Users\metal\.cargo\bin\cargo.exe' test -p fo3_viewer --bin fo3_viewer probe_sky_nif -- --nocapture 2>&1 | Tee-Object -FilePath $log | Select-Object -Last 6
Write-Output "cargo-exit=$LASTEXITCODE"
Write-Output 'RUN-DONE'

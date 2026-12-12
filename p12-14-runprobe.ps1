$ErrorActionPreference = 'Continue'
Set-Location 'A:\Project\openfo3-p12-surface'
$log = 'A:\Project\openfo3-re\staging\p12-14-probe.log'
& 'C:\Users\metal\.cargo\bin\cargo.exe' test -p fo3_esm --test p12_probe_test -- --nocapture 2>&1 | Tee-Object -FilePath $log | Select-Object -Last 5
Write-Output "cargo-exit=$LASTEXITCODE"
Write-Output 'RUN-DONE'

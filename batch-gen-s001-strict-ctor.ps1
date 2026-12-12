$ErrorActionPreference = "Continue"
$lock = "A:\tmp\s2snap-w27.batch-gen-s001-strict-ctor.lock"
$snap = "A:\tmp\s2snap-w27"
$tar = "A:\tmp\s2snap-gen-s001-strict-ctor.tar"
Set-Content -Path $lock -Value "batch-gen-s001-strict-ctor" -Encoding Ascii
$env:CARGO_BUILD_JOBS = "2"
$env:CARGO_TARGET_DIR = "A:\tmp\s2t-snap-w27"
"TELEMETRY-START" | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Encoding Ascii
Get-CimInstance Win32_OperatingSystem | Select-Object FreePhysicalMemory,TotalVisibleMemorySize | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
[math]::Round((Get-PSDrive A).Free/1GB,1) | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
[math]::Round((Get-PSDrive C).Free/1GB,1) | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
nvidia-smi --query-gpu=temperature.gpu --format=csv,noheader | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
if (Test-Path $snap) { Remove-Item -Recurse -Force $snap }
New-Item -ItemType Directory -Path $snap | Out-Null
git -C "A:\Project\openfo3-s2-w27" archive d4b9d74bc7a62b799da742ecbf34515bf8fdfc62 --format=tar -o $tar
"ARCHIVE_EXIT=$LASTEXITCODE" | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
tar -xf $tar -C $snap
"EXTRACT_EXIT=$LASTEXITCODE" | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
$now = Get-Date
Get-ChildItem -Path $snap -Recurse -Force | ForEach-Object { $_.LastWriteTime = $now }
Get-ChildItem -Path $snap -Force | ForEach-Object { $_.LastWriteTime = $now }
"TELEMETRY-MID" | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
[math]::Round((Get-PSDrive A).Free/1GB,1) | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
Set-Location $snap
cargo check -p fo3_gamebryo_core > "A:\tmp\batch-gen-s001-check.log" 2>&1
"CHECK_EXIT=$LASTEXITCODE" | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
cargo test -p fo3_gamebryo_core > "A:\tmp\batch-gen-s001-test.log" 2>&1
"TEST_EXIT=$LASTEXITCODE" | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii
Remove-Item -Force $lock -ErrorAction SilentlyContinue
"DONE" | Out-File -FilePath "A:\tmp\batch-gen-s001-telemetry.log" -Append -Encoding Ascii

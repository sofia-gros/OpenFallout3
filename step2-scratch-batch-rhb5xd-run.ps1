$ErrorActionPreference = "Continue"
$commit = "2dd77e6a070cf041de74f89da0e50ab5210eedd3"
$repo = "A:\Project\openfo3-s2-w54"
$snap = "A:\tmp\s2snap-w54"
$target = "A:\tmp\s2t-snap-w54"
$lock = "A:\tmp\s2snap-w54.lock-rhb5xd"
$log = "A:\tmp\s2t-snap-w54-test.log"
function Tele($tag) {
  $os = Get-CimInstance Win32_OperatingSystem
  $freeMB = [math]::Round($os.FreePhysicalMemory/1024)
  $a = Get-PSDrive A; $c = Get-PSDrive C
  $aGB = [math]::Round($a.Free/1GB,1); $cGB = [math]::Round($c.Free/1GB,1)
  Write-Output "TELE $tag RAMfreeMB=$freeMB A_freeGB=$aGB C_freeGB=$cGB"
  $smi = & nvidia-smi --query-gpu=temperature.gpu,utilization.gpu,memory.used --format=csv,noheader 2>$null
  Write-Output "TELE $tag GPU $smi"
}
Tele "pre"
if (Test-Path $lock) { Write-Output "LOCK EXISTS - ABORT"; exit 3 }
Set-Content -Path $lock -Value "S2-BATCH-REHOME-BESPOKE-5-XD" -Encoding Ascii
try {
  Set-Location $repo
  $head = (& git rev-parse HEAD).Trim()
  Write-Output "HEAD=$head"
  if ($head -ne $commit) { Write-Output "HEAD MISMATCH - ABORT"; exit 4 }
  $porc = & git status --porcelain
  Write-Output "PORCELAIN lines=$(@($porc).Count)"
  if (Test-Path $snap) { Remove-Item $snap -Recurse -Force }
  if (Test-Path "A:\tmp\s2snap-w54.tar") { Remove-Item "A:\tmp\s2snap-w54.tar" -Force }
  & git -c core.autocrlf=false archive -o "A:\tmp\s2snap-w54.tar" $commit
  Write-Output "ARCHIVE exit=$LASTEXITCODE size=$((Get-Item 'A:\tmp\s2snap-w54.tar').Length)"
  New-Item -ItemType Directory -Path $snap -Force | Out-Null
  & tar -xf "A:\tmp\s2snap-w54.tar" -C $snap
  Write-Output "EXTRACT exit=$LASTEXITCODE files=$((Get-ChildItem $snap -Recurse -File).Count)"
  $now = Get-Date
  Get-ChildItem $snap -Recurse | ForEach-Object { $_.LastWriteTime = $now }
  Get-ChildItem $snap | ForEach-Object { $_.LastWriteTime = $now }
  Write-Output "MTIMES reset done"
  Tele "mid"
  $env:CARGO_BUILD_JOBS = "2"
  $env:CARGO_TARGET_DIR = $target
  Set-Location $snap
  & "C:\Users\metal\.cargo\bin\cargo.exe" test -p fo3_gamebryo_core 2>&1 | Tee-Object -FilePath $log | Select-Object -Last 40
  Write-Output "CARGO exit=$LASTEXITCODE"
  Write-Output "--- grep test name ---"
  Select-String -Path $log -Pattern "field_for_type_113_defaults_to_zero" | ForEach-Object { $_.Line }
  Write-Output "--- summary lines ---"
  Select-String -Path $log -Pattern "test result:" | ForEach-Object { $_.Line }
  Tele "post"
  Set-Location $repo
  $head2 = (& git rev-parse HEAD).Trim()
  Write-Output "HEAD_AFTER=$head2"
} finally {
  Remove-Item $lock -Force -ErrorAction SilentlyContinue
  Write-Output "LOCK removed"
}

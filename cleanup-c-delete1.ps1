$ProgressPreference="SilentlyContinue"
$now=Get-Date
Write-Output ("NOW=" + $now.ToString("yyyy-MM-dd_HH:mm:ss"))
Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match "setup|install|BackgroundDownload|VSIX|winsdk|devenv" } | ForEach-Object { Write-Output ("PROC: " + $_.ProcessName + " pid=" + $_.Id) }
$stats=@{}
function DelOld($label,$root,$cutoff,$excludeDirs){
  $okB=0; $okN=0; $skipN=0
  if (Test-Path $root) {
    $files=Get-ChildItem -LiteralPath $root -Recurse -File -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -lt $cutoff }
    foreach ($f in $files) {
      $skip=$false
      foreach ($ex in $excludeDirs) { if ($f.FullName -like ("*\" + $ex + "\*")) { $skip=$true } }
      if ($skip) { continue }
      try { $len=$f.Length; Remove-Item -LiteralPath $f.FullName -Force -ErrorAction Stop; $okB+=$len; $okN++ }
      catch { $skipN++ }
    }
    # remove now-empty dirs (deepest first), never the root itself
    Get-ChildItem -LiteralPath $root -Recurse -Directory -ErrorAction SilentlyContinue | Sort-Object { $_.FullName.Length } -Descending | ForEach-Object {
      $skip=$false
      foreach ($ex in $excludeDirs) { if ($_.FullName -like ("*\" + $ex)) { $skip=$true }; if ($_.FullName -like ("*\" + $ex + "\*")) { $skip=$true } }
      if (-not $skip) { try { Remove-Item -LiteralPath $_.FullName -ErrorAction Stop } catch {} }
    }
  }
  Write-Output ($label + ": deleted=" + $okN + " files, " + [math]::Round($okB/1MB,1) + " MB; skipped_locked_or_error=" + $skipN)
}
$temp="C:\Users\metal\AppData\Local\Temp"
DelOld "LD5XQJT1_OLDER_60MIN" ($temp + "\ld5xqjt1") ($now.AddMinutes(-60)) @()
DelOld "TEMP_LOOSE_AND_SUBDIRS_OLDER_6H_EXCL_LD_AND_CLAUDE" $temp ($now.AddHours(-6)) @("ld5xqjt1","claude")
DelOld "WINDOWS_TEMP_OLDER_24H" "C:\Windows\Temp" ($now.AddHours(-24)) @()
DelOld "CRASHDUMPS_OLDER_24H" "C:\Users\metal\AppData\Local\CrashDumps" ($now.AddHours(-24)) @()
$d=Get-PSDrive C
Write-Output ("CFREE_GB_AFTER=" + [math]::Round($d.Free/1GB,2))

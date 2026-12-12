$ProgressPreference="SilentlyContinue"
Write-Output ("NOW=" + (Get-Date).ToString("yyyy-MM-dd_HH:mm:ss"))
Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match "setup|install|Background|VSIX|winsdk|devenv" } | ForEach-Object { Write-Output ("PROC: " + $_.ProcessName + " pid=" + $_.Id) }
function S($p){ if(Test-Path $p){ $s=(Get-ChildItem -LiteralPath $p -Recurse -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum; Write-Output ($p + " = " + [math]::Round($s/1MB,1) + " MB") } else { Write-Output ($p + " = MISSING") } }
S "C:\`$Recycle.Bin"
S "C:\Users\metal\AppData\Local\CrashDumps"
S "C:\ProgramData\Microsoft\Windows\WER"
S "C:\Windows\Minidump"
S "C:\Windows\LiveKernelReports"
S "C:\Windows\Logs\CBS"
S "C:\ProgramData\Microsoft\VisualStudio\Packages"
S "C:\Users\metal\AppData\Local\Microsoft\VisualStudio"
$base="C:\Users\metal\AppData\Local\Temp"
$loose=Get-ChildItem -LiteralPath $base -File -ErrorAction SilentlyContinue
$now=Get-Date
foreach ($hrs in 1,6,24,72) {
  $cut=$now.AddHours(-$hrs)
  $old=$loose | Where-Object { $_.LastWriteTime -lt $cut }
  $os=($old | Measure-Object Length -Sum).Sum
  Write-Output ("LOOSE_OLDER_THAN_" + $hrs + "H: count=" + $old.Count + " MB=" + [math]::Round($os/1MB,1))
}
$loose | Sort-Object Length -Descending | Select-Object -First 10 | ForEach-Object { Write-Output ("LOOSE: " + [math]::Round($_.Length/1MB,1) + " MB | " + $_.LastWriteTime.ToString("yyyy-MM-dd_HH:mm") + " | " + $_.Name) }
$p="C:\Users\metal\AppData\Local\Temp\ld5xqjt1"
$newest=Get-ChildItem -LiteralPath $p -Recurse -File -ErrorAction SilentlyContinue | Sort-Object LastWriteTime -Descending | Select-Object -First 1
Write-Output ("LD_NEWEST_NOW: " + $newest.LastWriteTime.ToString("yyyy-MM-dd_HH:mm:ss") + " | " + $newest.Name)

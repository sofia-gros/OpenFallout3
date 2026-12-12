$base="C:\Users\metal\AppData\Local\Temp"
Get-ChildItem -LiteralPath $base -Directory -ErrorAction SilentlyContinue | ForEach-Object {
  $s=(Get-ChildItem -LiteralPath $_.FullName -Recurse -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
  [PSCustomObject]@{MB=[math]::Round($s/1MB,1); Last=$_.LastWriteTime.ToString("yyyy-MM-dd_HH:mm"); Name=$_.Name}
} | Sort-Object MB -Descending | Select-Object -First 25 | ForEach-Object { Write-Output ($_.MB.ToString() + " MB | " + $_.Last + " | " + $_.Name) }
$lf=(Get-ChildItem -LiteralPath $base -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
Write-Output ("LOOSE_FILES_MB=" + [math]::Round($lf/1MB,1))
Write-Output ("NOW=" + (Get-Date).ToString("yyyy-MM-dd_HH:mm:ss"))
Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match "BackgroundDownload|setup|VS|devenv|ServiceHub" } | ForEach-Object { Write-Output ("PROC: " + $_.ProcessName + " pid=" + $_.Id) }

$ProgressPreference="SilentlyContinue"
$p="C:\Users\metal\AppData\Local\Temp\ld5xqjt1"
Get-ChildItem -LiteralPath $p -ErrorAction SilentlyContinue | ForEach-Object {
  if ($_.PSIsContainer) {
    $s=(Get-ChildItem -LiteralPath $_.FullName -Recurse -File -ErrorAction SilentlyContinue | Measure-Object Length -Sum).Sum
    Write-Output ("DIR  " + [math]::Round($s/1MB,1).ToString() + " MB | " + $_.LastWriteTime.ToString("yyyy-MM-dd_HH:mm") + " | " + $_.Name)
  } else {
    Write-Output ("FILE " + [math]::Round($_.Length/1MB,1).ToString() + " MB | " + $_.LastWriteTime.ToString("yyyy-MM-dd_HH:mm") + " | " + $_.Name)
  }
}
$files=Get-ChildItem -LiteralPath $p -Recurse -File -ErrorAction SilentlyContinue
Write-Output ("TOTAL_FILES=" + $files.Count)
$now=Get-Date
foreach ($mins in 5,30,60,360,1440) {
  $cut=$now.AddMinutes(-$mins)
  $recent=$files | Where-Object { $_.LastWriteTime -gt $cut }
  $rs=($recent | Measure-Object Length -Sum).Sum
  Write-Output ("NEWER_THAN_" + $mins + "MIN: count=" + $recent.Count + " MB=" + [math]::Round($rs/1MB,1))
}
$newest=$files | Sort-Object LastWriteTime -Descending | Select-Object -First 5
foreach ($f in $newest) { Write-Output ("NEWEST: " + $f.LastWriteTime.ToString("yyyy-MM-dd_HH:mm:ss") + " | " + [math]::Round($f.Length/1MB,2) + " MB | " + $f.FullName.Substring($p.Length)) }
$oldest=$files | Sort-Object LastWriteTime | Select-Object -First 3
foreach ($f in $oldest) { Write-Output ("OLDEST: " + $f.LastWriteTime.ToString("yyyy-MM-dd_HH:mm:ss") + " | " + $f.FullName.Substring($p.Length)) }

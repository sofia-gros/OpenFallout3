Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -match 'ghidra|java' } | ForEach-Object {
  $cl = $_.CommandLine
  if ($cl.Length -gt 140) { $cl = $cl.Substring(0, 140) }
  Write-Output "$($_.ProcessId) $($_.Name) $cl"
}
Write-Output '---GHIDRA DIR---'
Get-ChildItem -Force 'A:\Project\openfo3-re\ghidra' | ForEach-Object { Write-Output $_.Name }
Write-Output '---PROJECT DIR---'
Get-ChildItem -Force 'A:\Project\openfo3-re\ghidra\fallout3' -ErrorAction SilentlyContinue | ForEach-Object { Write-Output $_.Name }

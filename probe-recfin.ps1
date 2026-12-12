param([string]$Tag)
$log = "A:\tmp\s2batch-recfin-$Tag-test.log"
$out = "A:\tmp\s2batch-recfin-$Tag-counts.txt"
$lines = Select-String -Path $log -Pattern 'test result' | ForEach-Object { $_.Line }
Set-Content -Path $out -Value $lines
Write-Output 'PROBE_OK'

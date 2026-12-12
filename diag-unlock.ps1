Stop-Process -Id 22800, 6892, 26632 -Force -ErrorAction SilentlyContinue
Start-Sleep -Seconds 2
Write-Output '---REP CONTENTS---'
Get-ChildItem -Force -Recurse -Depth 1 'A:\Project\openfo3-re\ghidra\fallout3.rep' -ErrorAction SilentlyContinue | ForEach-Object { Write-Output $_.FullName }
Write-Output '---LOCK FILES---'
Get-ChildItem -Force -Recurse 'A:\Project\openfo3-re\ghidra' -Filter '*lock*' -ErrorAction SilentlyContinue | ForEach-Object { Write-Output $_.FullName }

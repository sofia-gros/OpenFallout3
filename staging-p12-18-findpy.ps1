$cands = @()
$cands += Get-ChildItem 'C:\Users\metal\AppData\Local\mise\installs\python' -Directory -ErrorAction SilentlyContinue | ForEach-Object { "$($_.FullName)\python.exe" }
$cands += 'C:\Python312\python.exe','C:\Python311\python.exe','C:\Python310\python.exe'
$cands += "$env:LOCALAPPDATA\Programs\Python\Python312\python.exe","$env:LOCALAPPDATA\Programs\Python\Python311\python.exe"
foreach ($c in $cands) { if (Test-Path $c) { Write-Output $c } }

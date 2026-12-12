$env:PATH = "C:\Users\metal\.cargo\bin;$env:PATH"
cd A:\Project\openfo3-p12-anim
& C:\Users\metal\.cargo\bin\cargo.exe check -p fo3_render -p fo3_viewer 2>&1 | Select-Object -Last 30
Write-Host "CHECK_DONE"

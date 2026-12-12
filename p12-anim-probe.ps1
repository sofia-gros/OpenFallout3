$exe = 'A:\Project\openfo3-re\tools\diff-harness-p12anim\target\release\diff-harness.exe'
$data = 'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data'
& $exe animprobe $data > 'A:\Project\openfo3-re\staging\p12anim-probe.log' 2>&1
Write-Host "EXIT=$LASTEXITCODE"

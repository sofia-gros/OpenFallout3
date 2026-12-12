$exe = 'A:\Project\openfo3-re\tools\diff-harness-p12anim\target\release\diff-harness.exe'
$data = 'A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data'
$log = 'A:\Project\openfo3-re\staging\p12anim-nif.log'
& $exe nif $data > $log 2>&1
Write-Host "EXIT=$LASTEXITCODE"
Get-Content $log -Tail 5

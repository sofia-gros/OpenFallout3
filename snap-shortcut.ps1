$ErrorActionPreference = 'Stop'
$sh = New-Object -ComObject WScript.Shell
$lnk = $sh.CreateShortcut('C:\Users\metal\Desktop\OpenFallout3 Snapshot.lnk')
$lnk.TargetPath = 'A:\Project\openfo3-snap-20261206\target\release\fo3_viewer.exe'
$lnk.WorkingDirectory = 'A:\Project\openfo3-snap-20261206\target\release'
$lnk.Arguments = 'world "A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data" MegatonWorld'
$lnk.Description = 'OpenFallout3 step-2 DRAFT snapshot 2026-12-06 (unverified)'
$lnk.Save()
$v = $sh.CreateShortcut('C:\Users\metal\Desktop\OpenFallout3 Snapshot.lnk')
$v.TargetPath + ' | wd=' + $v.WorkingDirectory + ' | args=' + $v.Arguments

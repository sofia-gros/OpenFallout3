$ws = New-Object -ComObject WScript.Shell
$desk = [Environment]::GetFolderPath('Desktop')
foreach ($name in @('OpenFallout3 Downtown DC.lnk','OpenFallout3 Megaton.lnk')) {
  $p = Join-Path $desk $name
  $sc = $ws.CreateShortcut($p)
  $sc.TargetPath = 'A:\Project\openfo3-crashfix\target\release\fo3_viewer.exe'
  $sc.WorkingDirectory = 'A:\Project\openfo3-crashfix\target\release'
  $sc.Save()
  $chk = $ws.CreateShortcut($p)
  Write-Output ($name + ' | ' + $chk.TargetPath + ' | ' + $chk.Arguments)
}

$h = Get-FileHash -Algorithm SHA256 -Path 'A:\Project\openfo3-p12-hud\crates\fo3_viewer\src\app\hud_render.rs'
Write-Output $h.Hash.ToLower()

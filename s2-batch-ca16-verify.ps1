$ErrorActionPreference = 'Stop'
foreach ($f in 'setting_collection.rs','lib.rs') {
  $p = "A:\tmp\s2snap-w05\crates\fo3_ui\src\$f"
  $bytes = [IO.File]::ReadAllBytes($p)
  $text = [Text.Encoding]::UTF8.GetString($bytes) -replace "`r`n","`n"
  $sha = [Security.Cryptography.SHA256]::Create()
  $h = ($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($text)) | ForEach-Object { $_.ToString('x2') }) -join ''
  Write-Output "$f normalized-sha256: $h"
}
$sc = Get-Content -Raw 'A:\tmp\s2snap-w05\crates\fo3_ui\src\setting_collection.rs'
Write-Output ("SIXTEENTH refs: " + ([regex]::Matches($sc,'SIXTEENTH_BLOCK_SETTINGS')).Count)
Write-Output ("SEVENTEENTH refs: " + ([regex]::Matches($sc,'SEVENTEENTH_BLOCK_SETTINGS')).Count)

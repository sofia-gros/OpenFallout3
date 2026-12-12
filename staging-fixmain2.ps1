$ErrorActionPreference = 'Stop'
$path = 'A:\Project\openfo3-flicker2\crates\fo3_viewer\src\main.rs'
$text = [System.IO.File]::ReadAllText($path, [System.Text.Encoding]::UTF8)
$anchor = 'mod streaming_tests;'
if (-not $text.Contains($anchor)) { throw 'anchor not found' }
if ($text.Contains('mod flicker2_probe;')) { 'already present'; exit 0 }
$nl = "`n"
if ($text.Contains("`r`n")) { $nl = "`r`n" }
$ins = $anchor + $nl + '#[cfg(test)]' + $nl + 'mod flicker2_probe;'
$text = $text.Replace($anchor, $ins)
$enc = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($path, $text, $enc)
'edit written'

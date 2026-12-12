$ErrorActionPreference = 'Stop'
$path = 'A:\Project\openfo3-flicker2\crates\fo3_viewer\src\main.rs'
$text = [System.IO.File]::ReadAllText($path)
$bad = 'mod streaming_tests;n#[cfg(test)]nmod flicker2_probe;'
$good = "mod streaming_tests;`r`n#[cfg(test)]`r`nmod flicker2_probe;"
if ($text.Contains($bad)) {
  $text = $text.Replace($bad, $good)
  [System.IO.File]::WriteAllText($path, $text)
  'fixed mangled mod decl'
} elseif ($text.Contains('mod flicker2_probe;')) {
  'already ok'
} else {
  'PATTERN NOT FOUND'
}
Select-String -Path $path -Pattern 'flicker2|streaming_tests' | ForEach-Object { "$($_.LineNumber): $($_.Line)" }

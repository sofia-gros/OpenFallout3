# INT-30-FIN prescribed resolution for extra_data.rs (ASCII only)
# Sequential concatenation at EOF: add_link_position_tests, then
# bespoke_get_or_create_tests, then bespoke7_get_or_create_tests.
# Construction: prefix (lines 1..12193) + H_block + B_block, where each block is
# '#[cfg(test)]' + that side's conflict lines + shared suffix ('    }', '}').
$ErrorActionPreference = 'Stop'
$path = 'A:\Project\openfo3-int6\crates\fo3_gamebryo_core\src\extra_data.rs'
$raw = [System.IO.File]::ReadAllText($path)
$hasCrLf = $raw.Contains("`r`n")
$nl = if ($hasCrLf) { "`r`n" } else { "`n" }
Write-Output ("CRLF=" + $hasCrLf)
$body = $raw
$trailingNl = $false
if ($hasCrLf -and $body.EndsWith("`r`n")) { $trailingNl = $true; $body = $body.Substring(0, $body.Length - 2) }
elseif ($body.EndsWith("`n")) { $trailingNl = $true; $body = $body.Substring(0, $body.Length - 1) }
if ($hasCrLf) { $lines = $body -split "`r`n" } else { $lines = $body -split "`n" }
Write-Output ("total_lines=" + $lines.Count)
# Assertions on the conflict shape (1-based lines -> 0-based indices)
function Assert-Line([int]$n, [string]$expected) {
  if ($lines[$n-1] -ne $expected) { throw "line $n mismatch: got '$($lines[$n-1])' expected '$expected'" }
}
if (-not $lines[12194].StartsWith('<<<<<<<')) { throw 'open marker not at line 12195' }
if ($lines[12313] -ne '=======') { throw 'separator not at line 12314' }
if (-not $lines[13143].StartsWith('>>>>>>>')) { throw 'close marker not at line 13144' }
Assert-Line 12194 '#[cfg(test)]'
Assert-Line 12196 'mod add_link_position_tests {'
Assert-Line 12315 'mod bespoke_get_or_create_tests {'
Assert-Line 12660 'mod bespoke7_get_or_create_tests {'
Assert-Line 13145 '    }'
Assert-Line 13146 '}'
if ($lines.Count -ne 13146) { throw 'unexpected total line count' }
$prefix = $lines[0..12192]              # lines 1..12193 (through blank line)
$attr = $lines[12193]                   # line 12194 '#[cfg(test)]'
$headSide = $lines[12195..12312]        # lines 12196..12313 (118)
$bespokeSide = $lines[12314..13142]     # lines 12315..13143 (829)
$suffix = $lines[13144..13145]          # lines 13145..13146
Write-Output ("headSide=" + $headSide.Count + " bespokeSide=" + $bespokeSide.Count)
$resolved = @()
$resolved += $prefix
$resolved += $attr
$resolved += $headSide
$resolved += $suffix
$resolved += $attr
$resolved += $bespokeSide
$resolved += $suffix
Write-Output ("resolved_lines=" + $resolved.Count)
$out = [string]::Join($nl, $resolved)
if ($trailingNl) { $out += $nl }
[System.IO.File]::WriteAllText($path, $out)
Write-Output 'RESOLVED_WRITTEN'

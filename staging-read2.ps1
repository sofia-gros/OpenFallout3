$ErrorActionPreference = 'SilentlyContinue'
function Show-Range($path, $from, $to) {
  "===== $path [$from..$to] ====="
  $lines = Get-Content -Path $path
  for ($i = $from; $i -le $to -and $i -le $lines.Count; $i++) { "{0}: {1}" -f $i, $lines[$i-1] }
}
'---MODDECL---'
Get-ChildItem -Path 'A:\Project\openfo3-flicker2\crates\fo3_viewer\src' -Recurse -Include *.rs | Select-String -Pattern 'streaming_tests' | ForEach-Object { "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
Show-Range 'A:\Project\openfo3-flicker2\crates\fo3_viewer\src\loader\mod.rs' 1 120

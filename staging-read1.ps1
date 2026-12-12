$ErrorActionPreference = 'SilentlyContinue'
function Show-Range($path, $from, $to) {
  "===== $path [$from..$to] ====="
  $lines = Get-Content -Path $path
  for ($i = $from; $i -le $to -and $i -le $lines.Count; $i++) { "{0}: {1}" -f $i, $lines[$i-1] }
}
Show-Range 'A:\Project\openfo3-flicker2\crates\fo3_viewer\src\loader\cell.rs' 370 430
Show-Range 'A:\Project\openfo3-flicker2\crates\fo3_viewer\src\loader\finder.rs' 80 140

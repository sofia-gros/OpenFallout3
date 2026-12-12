$ErrorActionPreference = 'SilentlyContinue'
function Show-Range($path, $from, $to) {
  "===== $path [$from..$to] ====="
  $lines = [System.IO.File]::ReadAllLines($path, [System.Text.Encoding]::UTF8)
  for ($i = $from; $i -le $to -and $i -le $lines.Count; $i++) { "{0}: {1}" -f $i, $lines[$i-1] }
}
Show-Range 'A:\Project\openfo3-flicker2\crates\fo3_render\src\scene\mod.rs' 433 660

$roots = @('A:\Project\openfo3-p12-anim\crates\fo3_nif\src', 'A:\Project\openfo3-p12-anim\crates\fo3_render\src')
foreach ($r in $roots) {
  Get-ChildItem -Recurse $r -Filter *.rs | ForEach-Object {
    '{0} {1}' -f $_.Length, $_.FullName.Replace('A:\Project\openfo3-p12-anim\crates\','')
  }
}

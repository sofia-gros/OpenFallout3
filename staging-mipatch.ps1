$ErrorActionPreference = 'Stop'
foreach ($f in @('shader.wgsl', 'skinned_shader.wgsl')) {
  $path = "A:\Project\openfo3-flicker2\crates\fo3_render\src\$f"
  $text = [System.IO.File]::ReadAllText($path, [System.Text.Encoding]::UTF8)
  $orig = $text
  $text = $text.Replace('textureSample(t_diffuse, s_diffuse, in.uv)', 'textureSampleLevel(t_diffuse, s_diffuse, in.uv, 0.0)')
  $text = $text.Replace('textureSample(t_normal, s_diffuse, in.uv)', 'textureSampleLevel(t_normal, s_diffuse, in.uv, 0.0)')
  $text = $text.Replace('textureSample(t_glow, s_diffuse, in.uv)', 'textureSampleLevel(t_glow, s_diffuse, in.uv, 0.0)')
  if ($text -ne $orig) {
    $enc = New-Object System.Text.UTF8Encoding($false)
    [System.IO.File]::WriteAllText($path, $text, $enc)
    "patched $f"
  } else {
    "NO CHANGE in $f"
  }
}
Select-String -Path 'A:\Project\openfo3-flicker2\crates\fo3_render\src\skinned_shader.wgsl' -Pattern 'textureSample' | ForEach-Object { $_.Line.Trim() }

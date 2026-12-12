$ErrorActionPreference = 'SilentlyContinue'
$root = 'A:\Project\openfo3-flicker2\crates\fo3_render\src'
'---pipeline shader modules---'
Select-String -Path "$root\pipeline.rs" -Pattern 'shader|ShaderSource|include_str' | ForEach-Object { "$($_.LineNumber): $($_.Line.Trim())" }
'---texture.rs index---'
Select-String -Path "$root\texture.rs" -Pattern 'fn |mip|sampler|SamplerDescriptor|anisotrop|filter' | ForEach-Object { "$($_.LineNumber): $($_.Line.Trim())" }

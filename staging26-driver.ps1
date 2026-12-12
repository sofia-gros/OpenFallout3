$ErrorActionPreference = 'Continue'
$repo = 'A:\Project\openfo3-staging26'
$log = 'A:\tmp\staging26-driver.log'
$base = 'da77641'
Set-Location $repo
function Log($m) { Add-Content -Path $log -Value $m -Encoding ASCII }
Set-Content -Path $log -Value 'staging26 driver start' -Encoding ASCII
$order = @('b008','B009','B011','b013r','b014','b015','b016r','b017r','b018','b019','b020','b021','b022','b023','b024','b025','b026','b027','b028','b029','b030','b031','b032','b033','b034','b035','b036','b037','b038','b039','b040','b041','b042','b043','b044','b045','b046','b047','b048','b049','b050','b051','b052','b053','b054','b055','b056','b057','b058','b059','b060','b061','b062','b063','b064','b065','b066','b067','b068','b069','b070','b071','b072','b073','b074','b075','b076','b077','b078','b079','b080','b081','b082','b083','b084','b085','b086','b087','b088','b089','b090','b091','b092','b093','b094','b095','b096','b097','b098','b099','b100','b101','b102','b103','b104','b105','b106','b107','b108','b109','b110','b111','b112','b113','b114','b115','b116','b117','b118','b119','b120','b121','b122','b123','b124','b125','b126','b127','b128','b129','b130','b131','b132','b133','b134','b135','b136','b137','b138','b139','b140','b142','bindata-unlock','deldtor-unlock','tracerepair-unlock','typefamily-gen','ident-g068-186','reatk-a1','reatk-a2','reatk-a3','reatk-a5','reatk-a6','reatk-d1','reatk-r1','reatk-r2','reatk-r3','reatk-r4','reatk-r5','reatk-b1-e0000','reatk-b1-e0000a','ident146-rel','ident146-unk','reatk-b1-420000','reatk-b1-420000a','reatk-b1-420000b','reatk-b1-420000c','reatk-b1-420000d','reatk-b1-460000','reatk-b1-460000a','reatk-b1-460000b','reatk-b1-460000c','reatk-b1-460000d','reatk-b1-460000e','reatk-b1-4c0000','reatk-b1-4c0000a','reatk-b1-4c0000b','reatk-b1-4c0000c','reatk-b1-4c0000d','reatk-b1-4c0000d2','reatk-b1-4c0000e','reatk-b1-580000','reatk-b1-580000a','reatk-b1-580000b','reatk-b1-580000c','reatk-b1-580000d','reatk-b1-5c0000','reatk-b1-5c0000a','reatk-b1-5c0000b','reatk-b1-5c0000c','reatk-b1-5c0000d','reatk-b1-680000','reatk-b1-680000a','reatk-b1-680000b','reatk-b1-680000c','reatk-b1-680000d','reatk-b1-680000d2','reatk-b1-6a0000','reatk-b1-6a0000a','reatk-b1-6a0000b','reatk-b1-6a0000c','reatk-b1-6a0000d','reatk-b1-6a0000d2','reatk-b1-6a0000e','reatk-b1-6a0000e2','reatk-b1-6a0000e3','reatk-b1-6e0000','reatk-b1-6e0000a','reatk-b1-6e0000b','reatk-b1-6e0000c','reatk-b1-6e0000c2','reatk-b1-6e0000d','reatk-b1-6e0000d2','reatk-b1-6e0000d3','reatk-b1-6e0000d4','reatk-b1-7e0000','reatk-b1-7e0000b','reatk-b1-aa0000','reatk-b1-aa0000a','reatk-b1-aa0000b','reatk-b1-aa0000c','reatk-b1-aa0000d','reatk-b1-e0000b','reatk-b1-e0000c','reatk-b1-e0000d','reatk-b1-e0000e','reatk-b1-e0000f','reatk-b141')
$regQueue = @{}
foreach ($name in $order) {
  $tip = 'refs/bundles/' + $name
  $partial = @()
  $regDeferred = 0
  $diffLines = & git diff --name-status $base $tip
  foreach ($line in $diffLines) {
    if (-not $line) { continue }
    $parts = $line -split "`t"
    $st = $parts[0]
    if ($st -like 'R*' -or $st -like 'C*') { $partial += ('RENAME-SKIP ' + $line); continue }
    $path = $parts[1]
    $leaf = Split-Path $path -Leaf
    if ($st -eq 'A') {
      & git cat-file -e ('HEAD:' + $path) 2>$null
      if ($LASTEXITCODE -eq 0) {
        $hb = & git rev-parse ('HEAD:' + $path)
        $tb = & git rev-parse ($tip + ':' + $path)
        if ($hb -ne $tb) { $partial += ('ADD-EXISTS-DIFF ' + $path) }
      } else {
        & git checkout $tip -- $path 2>$null
        if ($LASTEXITCODE -ne 0) { $partial += ('ADD-FAIL ' + $path) }
      }
    } elseif ($st -eq 'M') {
      if ($leaf -eq 'lib.rs' -or $leaf -eq 'mod.rs') {
        $d = & git diff --unified=0 $base $tip -- $path
        foreach ($dl in $d) {
          if ($dl.StartsWith('+') -and -not $dl.StartsWith('+++')) {
            $t = $dl.Substring(1).Trim()
            if ($t -match '^(pub\s+)?(mod|use)\s' -and $t.EndsWith(';')) {
              if (-not $regQueue.ContainsKey($path)) { $regQueue[$path] = New-Object System.Collections.ArrayList }
              [void]$regQueue[$path].Add($t)
            } elseif ($t.Length -gt 0) {
              $partial += ('REG-LINE-REVIEW ' + $path + ' :: ' + $t)
            }
          }
        }
        $regDeferred++
      } else {
        $hb = & git rev-parse ('HEAD:' + $path) 2>$null
        $bb = & git rev-parse ($base + ':' + $path) 2>$null
        if ($hb -eq $bb) {
          & git checkout $tip -- $path 2>$null
          if ($LASTEXITCODE -ne 0) { $partial += ('MOD-FAIL ' + $path) }
        } else { $partial += ('SEMANTIC-SKIP ' + $path) }
      }
    } elseif ($st -eq 'D') {
      $hb = & git rev-parse ('HEAD:' + $path) 2>$null
      $bb = & git rev-parse ($base + ':' + $path) 2>$null
      if ($hb -eq $bb) { & git rm -q $path 2>$null } else { $partial += ('DEL-SKIP ' + $path) }
    }
  }
  & git add -A
  & git diff --cached --quiet
  $changed = ($LASTEXITCODE -ne 0)
  if ($changed) { & git commit -q -m ('STAGING26 transplant ' + $name + ' (draft-state, unverified)') }
  $stat = if ($partial.Count -eq 0) { 'CLEAN' } else { 'PARTIAL' }
  Log ($name + ' ' + $stat + ' changed=' + $changed + ' reg=' + $regDeferred + ' notes=' + ($partial -join ' | '))
}
$utf8 = New-Object System.Text.UTF8Encoding($false)
foreach ($file in $regQueue.Keys) {
  $full = Join-Path $repo ($file -replace '/', '\')
  $content = [System.IO.File]::ReadAllText($full, [System.Text.Encoding]::UTF8)
  $added = @()
  foreach ($l in $regQueue[$file]) {
    if (-not $content.Contains($l)) { if ($added -notcontains $l) { $added += $l } }
  }
  if ($added.Count -gt 0) {
    $txt = "`r`n" + ($added -join "`r`n") + "`r`n"
    [System.IO.File]::AppendAllText($full, $txt, $utf8)
    Log ('REG ' + $file + ' +' + $added.Count)
  }
}
& git add -A
& git diff --cached --quiet
if ($LASTEXITCODE -ne 0) { & git commit -q -m 'STAGING26 registrations (draft-state, unverified)' }
Log 'staging26 driver done'

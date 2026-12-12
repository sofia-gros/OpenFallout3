param([string]$Exe, [string]$Err, [string]$Rest)
$p = Start-Process -FilePath $Exe -ArgumentList $Rest -NoNewWindow -PassThru -RedirectStandardError $Err
if (-not $p.WaitForExit(120000)) { $p.Kill(); exit 3 }
exit $p.ExitCode

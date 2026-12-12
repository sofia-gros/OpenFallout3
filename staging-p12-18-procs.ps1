Get-Process | Where-Object { $_.ProcessName -match 'cargo|rustc|fo3_|golden|real_' } | ForEach-Object { "$($_.ProcessName) $($_.Id) CPU=$([math]::Round($_.CPU,1))" }
Write-Output '--- done ---'

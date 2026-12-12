# S2-DISK-GUARD-C — Status

- Lane: S2-DISK-GUARD-C (OpenFallout3 step 2, PC disk guard)
- Date: 2026-12-05 ~09:44–10:00 JST
- Method: windowless PowerShell via ~/workspace/horizon-pc-setup/ssh-pc.sh, ASCII output only. All measurements scoped to ONE named absolute directory at a time — no recursive searches from drive/profile roots.

## Before / After free space

| Drive | Before | After | Change |
|---|---|---|---|
| C: | 29.89 GB free (below 30 GB floor) | **32.57 GB free** | +2.68 GB |
| A: | 110.46 GB free | 110.45 GB free | -0.01 GB (unchanged, healthy) |

Result: C: restored above the 30 GB floor and above the 31 GB target, with margin.

## Identified consumers (scoped measurements, before cleanup)

| Location | Size |
|---|---|
| C:\Users\metal\AppData\Local\Temp | 2.891 GB total — 2.823 GB older than 24 h (11,946 files), only 0.068 GB newer than 24 h (99 files) |
| C:\Users\metal\AppData\Local\Temp\ld5xqjt1 | **2.34 GB — single largest consumer.** Visual Studio installer extraction temp (subfolders Microsoft.Build.*, Microsoft.CodeAnalysis.*, Microsoft.DiagnosticsHub.*, etc.), timestamps 2026-12-04 07:10–07:17 JST, 465 files. This alone accounts for most of the drop from 32.4 GB earlier today to 29.89 GB. |
| C:\Windows\Temp | 0.004 GB total — 0.001 GB older than 24 h (43 files) |
| C:\Users\metal\.cargo | 0.521 GB (not touched — registry/cache, excluded by task rules) |
| C:\Users\metal\AppData\Local\cargo-target | NOT_FOUND (does not exist) |
| C:\Windows\SoftwareDistribution\Download | 0.035 GB (not touched) |
| pagefile (Win32_PageFileUsage AllocatedBaseSize) | 1 GB allocated (not touched) |

Note: an earlier combined measurement command exited non-zero after printing the directory sizes because the direct `Get-Item C:\pagefile.sys / hiberfil.sys` lookup failed (protected system files); pagefile size was obtained afterwards via Win32_PageFileUsage instead. No data was affected.

## What was deleted

Only files older than 24 hours inside the two Temp directories, per task rules:

- `C:\Users\metal\AppData\Local\Temp` — 11,946 files deleted, 2.823 GB freed (includes the 2.34 GB `ld5xqjt1` Visual Studio installer extraction temp from 2026-12-04)
- `C:\Windows\Temp` — 43 files deleted, 0.001 GB freed
- **Total: 11,989 files, 2.824 GB freed**

Remaining in Temp after cleanup: Local Temp 0.068 GB, Windows Temp 0.003 GB (all <24 h old, left untouched).

Nothing else was deleted. NOT deleted: pagefile, cargo registry/caches (C:\Users\metal\.cargo), SoftwareDistribution downloads, any project worktree (A:\Project\* untouched), user documents, or anything unidentified.

## Notes

- Freed amount (2.824 GB) vs free-space gain (+2.68 GB) differ slightly due to concurrent system activity during the ~1 min cleanup; final verified C: free = 32.57 GB.
- No pushes, no GitHub writes, no deletions outside the two Temp directories.

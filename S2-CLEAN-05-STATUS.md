# S2-CLEAN-05 STATUS — PC C: drive cache cleanup (owner pre-authorized disk-floor maintenance)

Started: 2026-12-07 19:03 JST
Goal: C: free from ~28.39 GB (below 30 GB floor, per CLEAN-04) to >= 31 GB, deleting ONLY regenerable caches, in the brief's class order, measuring after each class and stopping at >=31 GB.
Never delete: user data (Documents/Downloads/Desktop), game saves, anything on A:, keep-list project trees, installed programs' working files, key/credential material (never read/copy/glob).

## Free space
BEFORE: C: 28.39 GB free (measured by this lane 2026-12-07 ~19:05 JST via Get-PSDrive; matches CLEAN-04's 28.39 GB). A: 124.29 GB free (healthy, not touched).
Target: >= 31 GB free on C: (need >= +2.61 GB).
AFTER EACH CLASS: class 1: 28.38 GB | class 2: 28.40 GB | class 3: 28.40 GB | class 4: 28.40 GB | class 5: 28.87 GB | class 6a (VS): 28.95 GB | class 6b (cargo): 29.46 GB FINAL (floor NOT reached — see FINAL RESULT + Doubtful).

## Per-class results (measured on PC, 2026-12-07)
Sizes measured per named directory only (scoped, no broad recursive scans).

- Class 1 (Temp older than today): Local Temp total 98,710,447 B but only 5 files / 8,592,759 B are older than today (2026-12-06), and ALL 5 are LOCKED by a running process (Remove-Item error: file in use) — deleted 0 B. Windows Temp total 55,665 B, 0 items older than today — deleted 0 B. The other ~90 MB in Local Temp is dated TODAY (active) — not touched per brief. C: free after class 1: 28.38 GB.
- Class 2 (crash dumps / WER): CrashDumps 17,729,714 B deleted in full (after=0). WER was already empty (0 B). C: free after class 2: 28.40 GB.
- Class 3 (shader caches): NVIDIA DXCache 1,724,416 -> 544,768 (deleted 1,179,648 B; remainder locked/in use), GLCache 286,499 B all locked (deleted 0), D3DSCache empty (0). Class total deleted 1,179,648 B. C: free after class 3: 28.40 GB.
- Class 4 (Windows Update download cache): SoftwareDistribution\Download 8,147,856 B deleted in full (after=0). C: free after class 4: 28.40 GB.
- Class 5 (Overwolf caches): deleted in full — CefBrowserCache 331,746,114 B, PackagesCache 167,185,338 B, BrowserIconCache 5,173 B, DockIconsCache 570,848 B, temp 283,602 B, Crashes 3,193 B, AppShortcutIcons 126,723 B; MarketplaceCache / temp_cache / CrashDumps already empty. Class total deleted 499,920,991 B. NOT deleted (not caches): Overwolf Extensions, User Data, Settings, Store, Curse, Uninstall, bak, Log (36,867,126 B — logs, listed as doubtful below). C: free after class 5: 28.87 GB.
- Class 6a (VS package cache): C:\ProgramData\Microsoft\VisualStudio\Packages — deleted the 23 versioned package payload dirs (VS2017 15.x + VS2022 17.8 payloads: .NET targeting packs, VisualCpp redist/CRT MSIs, VS Community/Devenv/MinShell/FileHandler MSIs, Win10SDK 10.0.16299, Unity MSI) = 80,768,912 B. KEPT _bootstrapper / _Channels / _Instances (18,045,960 B remain) — installer state VS Installer needs to detect installations, kept deliberately so manual updates keep working; payloads re-download on demand. C: free after class 6a: 28.95 GB.
- Class 6b (cargo registry): C:\Users\metal\.cargo\registry (cache+index+src) deleted in full = 531,017,854 B. NOTE: next PC cargo build re-downloads crates. C: free after class 6b: 29.46 GB.

## FINAL RESULT
- C: free BEFORE: 28.39 GB. C: free FINAL: 29.46 GB (31,635,603,456 bytes, measured after class 6b). Gain +1.07 GB.
- TOTAL DELETED (all classes): 1,138,764,975 bytes (~1.06 GiB) — class 1: 0 (locked), class 2: 17,729,714, class 3: 1,179,648, class 4: 8,147,856, class 5: 499,920,991, class 6a: 80,768,912, class 6b: 531,017,854.
- **FLOOR NOT REACHED**: 29.46 GB is still below the 30 GB floor (gap 0.54 GB) and below the 31 GB target (gap 1.54 GB). ALL allowed classes are now exhausted — the allowed caches on this PC were simply much smaller than the regrowth (Temp is mostly today's active files; WU cache 8 MB; VS payload cache 81 MB). A: untouched (124.29 GB at start).
- No background/scan processes left running by this lane (every PC command completed and returned).

## Doubtful (left, NOT deleted — for the coordinator/owner)
Regenerable but OUTSIDE this brief's allowed classes (measured, scoped per directory):
1. C:\Users\metal\AppData\Local\npm-cache — 413,846,291 B (regenerable npm cache). Deleting it + #2 would bring C: to ~29.92 GB — still marginally below the 30 GB floor.
2. C:\Users\metal\AppData\Local\pip\Cache — 79,346,571 B (regenerable pip cache).
3. C:\Users\metal\AppData\Local\Overwolf\Log — 36,867,126 B (Overwolf logs; not a named cache folder, left).
4. VS installer state kept on purpose: C:\ProgramData\Microsoft\VisualStudio\Packages\_bootstrapper/_Channels/_Instances — 18,045,960 B (needed for VS Installer detection/updates).
5. Locked/in-use remainders (need reboot or process close, then re-clean): Local Temp old .tmp files 8,592,759 B (5 files, 2026-12-06, locked by a running process); NVIDIA DXCache remainder 544,768 B + GLCache 286,499 B (locked).
6. Checked and negligible/absent: C:\$Recycle.Bin = 129 B (empty); C:\ProgramData\Package Cache = not present; C:\Users\metal\.nuget\packages = not present; INetCache 32,552 B; Chrome Default Cache 2,040 B; Edge Default Cache empty.
RECOMMENDATION for coordinator: the remaining ~0.54 GB to the floor cannot come from the allowed cache classes. Next options needing an owner/coordinator decision (NOT done here): approve npm+pip caches above (~0.46 GiB, gets to ~29.92 GB — still just short), and/or a scoped per-folder size audit of C:\Users\metal\AppData\Local and C:\ root system files (hiberfil.sys / pagefile / WinSxS DISM component cleanup) to find the real consumer — C: shrank 30.73 -> 28.39 GB today for a reason not in the cache classes.
